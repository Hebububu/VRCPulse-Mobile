# VRCPulse 日本語. Machine-drafted; no native review yet. Keys must match en.ftl exactly (checked by tests).

## common
common-on = オン
common-off = オフ

## theme
theme-system = システム設定
theme-light = ライト
theme-dark = ダーク

## settings
settings-back = マイページ
settings-title = 設定
settings-appearance = 表示モード
settings-language = 言語
settings-alerts = 通知
settings-alert-rules = 通知ルール
settings-alert-rules-sub = 誰の何を通知するか
settings-data-privacy = データとプライバシー
settings-record-activity = フレンドのアクティビティを記録
settings-record-activity-hint = フィードとアクティビティタブに使われます。この端末にのみ保存されます。
settings-keep-memos = メモをこの端末に保存
settings-clear-history = ローカル履歴を消去
settings-avatar-provider = アバター検索プロバイダー
settings-avatar-provider-hint = VRChatにはアバター検索がありません。アバターを検索するにはプロバイダーのURLを追加してください。
settings-account = アカウント
settings-signed-in-as = ログイン中のアカウント
settings-two-factor = 二段階認証
settings-about = このアプリについて
settings-version = バージョン
settings-clear-title = ローカル履歴を消去しますか？
settings-clear-message = この端末に保存されたフィード履歴、アクティビティ、メモが削除されます。元に戻せません。
settings-clear-confirm = 消去
settings-cleared-toast = 消去しました（未接続）

## sign out
sign-out = ログアウト
sign-out-busy = ログアウト中…
sign-out-title = ログアウトしますか？
sign-out-message-two-factor = 再度ログインするにはパスワードと二段階認証コードが必要です。ログインするまで通知は届きません。
sign-out-message = 再度ログインするにはパスワードが必要です。ログインするまで通知は届きません。

## errors
error-invalid-credentials = ユーザー名またはパスワードが違います。
error-code-rejected = コードが正しくありません。確認してもう一度お試しください。
error-unsupported-two-factor = このアカウントには、VRCPulseがまだ対応していないログイン方法しかありません。VRChatで認証アプリかメールコードを有効にしてください。
error-session-expired = ログインの有効期限が切れました。パスワードをもう一度入力してください。
error-store-locked = セキュアストレージがロックされています。端末のロックを解除してもう一度お試しください。
error-store-failed = この端末のセキュアストレージが動作していません。
error-network = VRChatに接続できません。接続を確認してもう一度お試しください。
error-rate-limited = VRChatがリクエストを制限しています。しばらく待ってからもう一度お試しください。
error-server = VRChatのエラー: { $message }
error-server-text = { $text }
error-unexpected = VRChatからの応答を読み取れませんでした。もう一度お試しください。
error-no-session = VRChatがセッションを開始しませんでした。もう一度ログインしてください。
error-client-start = VRChatクライアントを起動できませんでした。
error-internal = 問題が発生しました。もう一度お試しください。

## notices
notice-not-saved = ログインしましたが、この端末にセッションを保存できませんでした。次回はもう一度ログインが必要です。
notice-memory-only = アプリを閉じるまでログイン状態が続きます。次回はもう一度ログインが必要です。
notice-session-expired = セッションの有効期限が切れました。もう一度ログインしてください。
notice-sign-out-failed = ログアウトを完了できませんでした:

## login
login-tagline = VRChatのフレンドを、ポケットに。
login-signing-you-in = ログイン中…
login-try-again = 再試行
login-username = ユーザー名またはメールアドレス
login-password = パスワード
login-signing-in = ログイン中…
login-sign-in = ログイン
login-password-hint = パスワードはログインにのみ使われます。VRCPulseが保存するのはセッションだけで、パスワードは保存しません。
login-missing-credentials = VRChatのユーザー名とパスワードを入力してください。
login-verifying = 確認中…
login-verify = 確認
login-back = 戻る
two-factor-prompt-totp = { $name } の認証アプリに表示されたコードを入力してください
two-factor-prompt-email = VRChatがアカウントのメールアドレスに送ったコードを入力してください
two-factor-prompt-recovery = { $name } の保存済みリカバリーコードを1つ入力してください
two-factor-field-code = 認証コード
two-factor-field-recovery = リカバリーコード
two-factor-switch-totp = 認証アプリを使う
two-factor-switch-email = メールのコードを使う
two-factor-switch-recovery = リカバリーコードを使う
two-factor-invalid-totp = 認証アプリの6桁のコードを入力してください。
two-factor-invalid-email = メールに記載された6桁のコードを入力してください。
two-factor-invalid-recovery = 8文字のリカバリーコードを入力してください。

## friends
friends-load-failed = フレンドを読み込めませんでした。
friends-retry = 再試行
