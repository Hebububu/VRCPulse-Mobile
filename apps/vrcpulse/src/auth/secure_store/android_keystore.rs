//! Android implementation of `vrc_engine::SecureStore` (design: friend-info-and-persistent-login,
//! Part 1). Each value is encrypted with an AES-256-GCM key held in Android Keystore and
//! written to `<filesDir>/secure/<key>.bin`. The key never leaves Keystore, so a copied
//! or backed-up file is useless on another device. Root on this device is out of scope.
//!
//! Failure policy (eng review C4, D3):
//! - Missing file: `Ok(None)` (normal first run).
//! - Unrecoverable (bad tag, invalidated or unrecoverable key, missing alias, corrupt
//!   file): delete the file (and the alias where it is broken), return `Ok(None)`, so
//!   the user simply signs in again.
//! - Transient (API 33+, `android.security.KeyStoreException.isTransientFailure()`):
//!   `StoreError::Unavailable`, file kept.
//! - Anything else: `StoreError::Failed`, file kept.
//!
//! Logs name exception classes only, never values.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Mutex;

use jni::objects::{JByteArray, JObject, JString, JThrowable, JValue};
use jni::{JNIEnv, JavaVM};
use vrc_engine::{SecureStore, StoreError};

use super::blob;

const ALIAS: &str = "vrcpulse.session";
const PROVIDER: &str = "AndroidKeyStore";
const TRANSFORMATION: &str = "AES/GCM/NoPadding";
const GCM_TAG_BITS: i32 = 128;
const ENCRYPT_MODE: i32 = 1;
const DECRYPT_MODE: i32 = 2;
/// `KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT`.
const PURPOSES: i32 = 1 | 2;
/// `android.security.KeyStoreException` and `isTransientFailure()` exist from API 33.
const TRANSIENT_API: i32 = 33;

/// Exceptions that mean the stored value can never be decrypted again.
const UNRECOVERABLE: [&str; 3] = [
    "javax/crypto/AEADBadTagException",
    "android/security/keystore/KeyPermanentlyInvalidatedException",
    "java/security/UnrecoverableKeyException",
];

/// Classified failure of one store operation.
#[derive(Debug)]
enum Fault {
    /// The value is gone for good; drop it and sign in again.
    Unrecoverable(String),
    /// Keystore is temporarily unavailable; keep the file and retry later.
    Transient(String),
    /// Anything else; keep the file.
    Failed(String),
}

impl Fault {
    fn into_store_error(self) -> StoreError {
        match self {
            Fault::Transient(m) => StoreError::Unavailable(m),
            Fault::Unrecoverable(m) | Fault::Failed(m) => StoreError::Failed(m),
        }
    }
}

#[derive(Default)]
pub struct AndroidKeystoreStore {
    /// Serializes file and Keystore access: load/save/delete never interleave.
    lock: Mutex<()>,
}

impl SecureStore for AndroidKeystoreStore {
    fn load(&self, key: &str) -> Result<Option<String>, StoreError> {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        let path = file_path(key)?;
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(failed("read", e.kind())),
        };
        match decrypt(&bytes) {
            Ok(value) => Ok(Some(value)),
            Err(Fault::Unrecoverable(why)) => {
                warn(&format!("stored session unreadable ({why}); signing in again"));
                remove_file(&path)?;
                Ok(None)
            }
            Err(f) => {
                warn(&format!("load failed: {f:?}"));
                Err(f.into_store_error())
            }
        }
    }

    fn save(&self, key: &str, value: &str) -> Result<(), StoreError> {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        let path = file_path(key)?;
        let sealed = match encrypt(value.as_bytes()) {
            Ok(b) => b,
            Err(f) => {
                warn(&format!("save failed: {f:?}"));
                return Err(f.into_store_error());
            }
        };
        write_atomic(&path, &sealed)
    }

    fn delete(&self, key: &str) -> Result<(), StoreError> {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        remove_file(&file_path(key)?)
    }
}

fn warn(msg: &str) {
    dioxus::logger::tracing::warn!("secure store: {msg}");
}

fn failed(op: &str, kind: ErrorKind) -> StoreError {
    warn(&format!("{op} failed: {kind:?}"));
    StoreError::Failed(format!("{op}: {kind:?}"))
}

fn remove_file(path: &PathBuf) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(failed("delete", e.kind())),
    }
}

fn write_atomic(path: &PathBuf, bytes: &[u8]) -> Result<(), StoreError> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| failed("write", e.kind()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        failed("rename", e.kind())
    })
}

/// `<filesDir>/secure/<key>.bin`, creating the directory if needed.
fn file_path(key: &str) -> Result<PathBuf, StoreError> {
    let dir = files_dir()?.join("secure");
    fs::create_dir_all(&dir).map_err(|e| failed("mkdir", e.kind()))?;
    Ok(dir.join(format!("{key}.bin")))
}

pub(crate) fn files_dir() -> Result<PathBuf, StoreError> {
    let dir = with_env(|env, ctx| {
        jcall(env, |env| {
            let files = env.call_method(ctx, "getFilesDir", "()Ljava/io/File;", &[])?.l()?;
            let path = env.call_method(&files, "getAbsolutePath", "()Ljava/lang/String;", &[])?.l()?;
            let path: String = env.get_string(&JString::from(path))?.into();
            Ok(path)
        })
    })
    .map_err(|f| {
        warn(&format!("files dir lookup failed: {f:?}"));
        f.into_store_error()
    })?;
    Ok(PathBuf::from(dir))
}

fn encrypt(plain: &[u8]) -> Result<Vec<u8>, Fault> {
    let first = with_env(|env, _| seal(env, plain, false));
    match first {
        // A broken key: drop it and try once more with a fresh one.
        Err(Fault::Unrecoverable(why)) => {
            warn(&format!("key unusable ({why}); creating a new one"));
            with_env(|env, _| seal(env, plain, true)).map_err(|f| match f {
                Fault::Unrecoverable(m) => Fault::Failed(m),
                other => other,
            })
        }
        other => other,
    }
}

fn decrypt(bytes: &[u8]) -> Result<String, Fault> {
    let Some((iv, cipher_text)) = blob::decode(bytes) else {
        return Err(Fault::Unrecoverable("corrupt file".into()));
    };
    with_env(|env, _| {
        let Some(key) = get_key(env)? else {
            return Err(Fault::Unrecoverable("key alias missing".into()));
        };
        let plain = jcall(env, |env| {
            let cipher = cipher(env)?;
            let iv = env.byte_array_from_slice(iv)?;
            let spec = env.new_object("javax/crypto/spec/GCMParameterSpec", "(I[B)V", &[JValue::Int(GCM_TAG_BITS), (&iv).into()])?;
            env.call_method(
                &cipher,
                "init",
                "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V",
                &[JValue::Int(DECRYPT_MODE), (&key).into(), (&spec).into()],
            )?;
            let input = env.byte_array_from_slice(cipher_text)?;
            let out = env.call_method(&cipher, "doFinal", "([B)[B", &[(&input).into()])?.l()?;
            env.convert_byte_array(JByteArray::from(out))
        });
        let plain = match plain {
            Err(Fault::Unrecoverable(why)) => {
                delete_key(env);
                return Err(Fault::Unrecoverable(why));
            }
            other => other?,
        };
        String::from_utf8(plain).map_err(|_| Fault::Unrecoverable("not UTF-8".into()))
    })
}

/// Encrypts with the Keystore key, creating it if missing (or replacing it when
/// `fresh_key` is set).
fn seal(env: &mut JNIEnv, plain: &[u8], fresh_key: bool) -> Result<Vec<u8>, Fault> {
    if fresh_key {
        delete_key(env);
    }
    let key = match get_key(env)? {
        Some(k) => k,
        None => generate_key(env)?,
    };
    let (iv, cipher_text) = jcall(env, |env| {
        let cipher = cipher(env)?;
        env.call_method(&cipher, "init", "(ILjava/security/Key;)V", &[JValue::Int(ENCRYPT_MODE), (&key).into()])?;
        let iv = env.call_method(&cipher, "getIV", "()[B", &[])?.l()?;
        let iv = env.convert_byte_array(JByteArray::from(iv))?;
        let input = env.byte_array_from_slice(plain)?;
        let out = env.call_method(&cipher, "doFinal", "([B)[B", &[(&input).into()])?.l()?;
        Ok((iv, env.convert_byte_array(JByteArray::from(out))?))
    })?;
    blob::encode(&iv, &cipher_text).ok_or_else(|| Fault::Failed("IV longer than 255 bytes".into()))
}

fn cipher<'local>(env: &mut JNIEnv<'local>) -> jni::errors::Result<JObject<'local>> {
    let name = env.new_string(TRANSFORMATION)?;
    env.call_static_method("javax/crypto/Cipher", "getInstance", "(Ljava/lang/String;)Ljavax/crypto/Cipher;", &[(&name).into()])?
        .l()
}

fn keystore<'local>(env: &mut JNIEnv<'local>) -> jni::errors::Result<JObject<'local>> {
    let provider = env.new_string(PROVIDER)?;
    let ks = env
        .call_static_method("java/security/KeyStore", "getInstance", "(Ljava/lang/String;)Ljava/security/KeyStore;", &[(&provider).into()])?
        .l()?;
    env.call_method(&ks, "load", "(Ljava/security/KeyStore$LoadStoreParameter;)V", &[JValue::Object(&JObject::null())])?;
    Ok(ks)
}

/// The session key, or `None` when the alias doesn't exist.
fn get_key<'local>(env: &mut JNIEnv<'local>) -> Result<Option<JObject<'local>>, Fault> {
    jcall(env, |env| {
        let ks = keystore(env)?;
        let alias = env.new_string(ALIAS)?;
        let key = env
            .call_method(&ks, "getKey", "(Ljava/lang/String;[C)Ljava/security/Key;", &[(&alias).into(), JValue::Object(&JObject::null())])?
            .l()?;
        Ok(if key.as_raw().is_null() { None } else { Some(key) })
    })
}

fn generate_key<'local>(env: &mut JNIEnv<'local>) -> Result<JObject<'local>, Fault> {
    jcall(env, |env| {
        let builder_class = "android/security/keystore/KeyGenParameterSpec$Builder";
        let builder_ret = "Landroid/security/keystore/KeyGenParameterSpec$Builder;";
        let alias = env.new_string(ALIAS)?;
        let builder = env.new_object(builder_class, "(Ljava/lang/String;I)V", &[(&alias).into(), JValue::Int(PURPOSES)])?;
        let gcm = env.new_string("GCM")?;
        let modes = env.new_object_array(1, "java/lang/String", &gcm)?;
        env.call_method(&builder, "setBlockModes", format!("([Ljava/lang/String;){builder_ret}"), &[(&modes).into()])?;
        let none = env.new_string("NoPadding")?;
        let paddings = env.new_object_array(1, "java/lang/String", &none)?;
        env.call_method(&builder, "setEncryptionPaddings", format!("([Ljava/lang/String;){builder_ret}"), &[(&paddings).into()])?;
        env.call_method(&builder, "setKeySize", format!("(I){builder_ret}"), &[JValue::Int(256)])?;
        let spec = env.call_method(&builder, "build", "()Landroid/security/keystore/KeyGenParameterSpec;", &[])?.l()?;

        let aes = env.new_string("AES")?;
        let provider = env.new_string(PROVIDER)?;
        let generator = env
            .call_static_method(
                "javax/crypto/KeyGenerator",
                "getInstance",
                "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;",
                &[(&aes).into(), (&provider).into()],
            )?
            .l()?;
        env.call_method(&generator, "init", "(Ljava/security/spec/AlgorithmParameterSpec;)V", &[(&spec).into()])?;
        env.call_method(&generator, "generateKey", "()Ljavax/crypto/SecretKey;", &[])?.l()
    })
}

/// Best-effort removal of the key alias; errors are logged and ignored.
fn delete_key(env: &mut JNIEnv) {
    let result = jcall(env, |env| {
        let ks = keystore(env)?;
        let alias = env.new_string(ALIAS)?;
        env.call_method(&ks, "deleteEntry", "(Ljava/lang/String;)V", &[(&alias).into()])?;
        Ok(())
    });
    if let Err(f) = result {
        warn(&format!("couldn't delete key alias: {f:?}"));
    }
}

/// Attaches the current thread to the app's JVM and runs `f` with the app `Context`.
fn with_env<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> Result<T, Fault>) -> Result<T, Fault> {
    let ctx = ndk_context::android_context();
    // SAFETY: ndk_context is initialized by tao at startup (tao 0.34.8,
    // platform_impl/android/ndk_glue.rs) with the app's JavaVM and a global ref to
    // the Activity; both stay valid for the life of the process.
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| Fault::Failed(format!("JavaVM: {e}")))?;
    let mut env = vm.attach_current_thread().map_err(|e| Fault::Failed(format!("attach: {e}")))?;
    // SAFETY: a global reference owned by ndk_context; JObject never deletes it.
    let context = unsafe { JObject::from_raw(ctx.context().cast()) };
    f(&mut env, &context)
}

/// Runs JNI calls and turns a thrown Java exception into a classified `Fault`.
fn jcall<'local, T>(
    env: &mut JNIEnv<'local>,
    f: impl FnOnce(&mut JNIEnv<'local>) -> jni::errors::Result<T>,
) -> Result<T, Fault> {
    match f(env) {
        Ok(v) => Ok(v),
        Err(jni::errors::Error::JavaException) => Err(take_exception(env)),
        Err(e) => Err(Fault::Failed(format!("jni: {e}"))),
    }
}

fn take_exception(env: &mut JNIEnv) -> Fault {
    let Ok(thrown) = env.exception_occurred() else {
        let _ = env.exception_clear();
        return Fault::Failed("unknown Java exception".into());
    };
    let _ = env.exception_clear();
    classify(env, thrown)
}

/// Walks the exception and its causes (at most 8 deep) to decide what kind of failure
/// this is. Every probe clears any exception it raises.
fn classify(env: &mut JNIEnv, thrown: JThrowable) -> Fault {
    let sdk = quiet(env, |env| env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?.i()).unwrap_or(0);
    let top = class_name(env, &thrown);
    let mut current: JObject = thrown.into();
    for _ in 0..8 {
        if current.as_raw().is_null() {
            break;
        }
        let name = class_name(env, &current);
        for class in UNRECOVERABLE {
            if quiet(env, |env| env.is_instance_of(&current, class)).unwrap_or(false) {
                return Fault::Unrecoverable(name);
            }
        }
        if sdk >= TRANSIENT_API
            && quiet(env, |env| env.is_instance_of(&current, "android/security/KeyStoreException")).unwrap_or(false)
            && quiet(env, |env| env.call_method(&current, "isTransientFailure", "()Z", &[])?.z()).unwrap_or(false)
        {
            return Fault::Transient(name);
        }
        match quiet(env, |env| env.call_method(&current, "getCause", "()Ljava/lang/Throwable;", &[])?.l()) {
            Some(cause) => current = cause,
            None => break,
        }
    }
    Fault::Failed(top)
}

fn class_name(env: &mut JNIEnv, obj: &JObject) -> String {
    quiet(env, |env| {
        let class = env.call_method(obj, "getClass", "()Ljava/lang/Class;", &[])?.l()?;
        let name = env.call_method(&class, "getName", "()Ljava/lang/String;", &[])?.l()?;
        Ok(env.get_string(&JString::from(name))?.into())
    })
    .unwrap_or_else(|| "unknown".into())
}

/// Runs a probe; on any error, clears a pending exception and returns `None`.
fn quiet<'local, T>(env: &mut JNIEnv<'local>, f: impl FnOnce(&mut JNIEnv<'local>) -> jni::errors::Result<T>) -> Option<T> {
    match f(env) {
        Ok(v) => Some(v),
        Err(_) => {
            let _ = env.exception_clear();
            None
        }
    }
}
