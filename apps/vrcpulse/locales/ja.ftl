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
error-retry-after = VRChatがリクエストを制限しています。{ $n }秒後にもう一度お試しください。
error-session-changed = ログインセッションが変更されたため、リクエストをキャンセルしました。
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
friends-title = フレンド
friends-online-count = { $n }人オンライン
friends-refresh = フレンドを更新
friends-refreshing = 更新中
friends-search = フレンドを検索
friends-search-vrchat = VRChatを検索
friends-loading = フレンドを読み込み中
friends-truncated = フレンド一覧の一部のみ取得できました。{ $n }人を表示しています。
friends-together = { $n }人一緒
friends-section-elsewhere = プライベートまたは移動中
friends-section-website = ウェブサイトで閲覧中
friends-section-offline = オフライン
friends-empty = 表示できるフレンドがいません。
friends-no-match = “{ $query }”に一致するフレンドはいません。
friends-last-seen = 最終オンライン { $when }
friends-favorite = お気に入り

## places
place-private = プライベートインスタンス
place-traveling = 移動中…
place-website = ウェブサイトで閲覧中
place-offline = オフライン
access-public = Public
access-friends-plus = Friends+
access-friends = Friends
access-invite-plus = Invite+
access-invite = Invite
access-group-public = Group Public
access-group-plus = Group+
access-group = Group

## status and trust
status-join-me = Join Me
status-online = オンライン
status-ask-me = Ask Me
status-busy = 取り込み中
status-offline = オフライン
trust-visitor = Visitor
trust-new = New User
trust-user = User
trust-known = Known User
trust-trusted = Trusted User

## time
time-just-now = たった今
time-minutes-ago = { $n }分前
time-hours-ago = { $n }時間前
time-days-ago = { $n }日前
time-date = { $date }

## profile
profile-back = 戻る
profile-loading = プロフィールを読み込み中
profile-not-found = ユーザーが見つかりませんでした。
profile-load-failed = プロフィールを読み込めませんでした。
profile-details-failed = プロフィールの詳細を読み込めませんでした。
profile-section-profile = プロフィール
profile-section-bio = 自己紹介
profile-trust = 信頼ランク
profile-platform = プラットフォーム
profile-location = 場所
profile-last-login = 最終ログイン
profile-last-activity = 最終アクティビティ
profile-joined = 登録日
profile-badges = バッジ
tab-info = 情報
friends-offline-count = オフライン ({ $n })
friends-show-more = もっと見る
friends-last-login = 最終ログイン: { $when }
friends-last-activity = 最終アクティビティ: { $when }
friends-offline-load-failed = オフラインのフレンドを更新できませんでした。
tab-groups = グループ
tab-worlds = ワールド
tab-avatars = アバター
tab-activity = アクティビティ
tab-days = { $n }日
tab-all = すべて
tab-instances = インスタンス
tab-visits = 訪問履歴
tab-users = ユーザー
tab-icon = アイコン
tab-banner = バナー
tab-background = 背景
tab-blocked = ブロック
tab-muted = ミュート
tab-avatar = アバター
tab-friends = フレンド
tab-public = 公開
tab-private = 非公開
tab-gallery = ギャラリー
tab-overview = 概要
tab-posts = 投稿
tab-events = イベント
tab-members = メンバー
tab-photos = 写真
edit-profile-saved-local = この端末に保存しました。VRChatとの同期はまだ利用できません。
toast-demo-action = { $action }（未接続）
toast-demo-preview = プレビューではこの機能を利用できません。
toast-avatar-switched = アバターを変更しました。
toast-upload-unavailable = 画像をアップロードできません。
toast-blocked = { $name }をブロックしました。
toast-unblocked = { $name }のブロックを解除しました。
toast-added-to = { $name }に追加しました。
toast-removed = { $name }を削除しました。
toast-moved-to = { $name }に移動しました。
toast-moderation-undone = { $name }のモデレーション設定を元に戻しました。
toast-home-set = ホームに設定しました。
toast-home-reset = ホームをリセットしました。
toast-created = { $name }を作成しました。
toast-invites-sent = 招待を送信しました。
toast-visibility-changed = 公開範囲を変更しました。
toast-saved = 保存しました。
toast-tags-saved = タグを保存しました。
toast-joined = { $name }に参加しました。
toast-declined = 辞退しました。
toast-request-canceled = リクエストを取り消しました。
toast-request-sent = 参加リクエストを送信しました。
toast-group-shown = プロフィールにグループを表示しました。
toast-group-hidden = プロフィールでグループを非表示にしました。
toast-group-left = { $name }から脱退しました。
toast-group-invites = { $name }に{ $n }人を招待しました。
toast-posted = 投稿しました。
toast-event-created = イベントを作成しました。
toast-accepted-from = { $name }からのリクエストを承認しました。
toast-joining = { $name }に参加しています。
toast-invited = { $name }に招待を送信しました。
toast-dismissed = 通知を閉じました。
toast-replied = 返信：「{ $message }」
toast-favorite-added = { $name }をお気に入りに追加しました。
toast-favorite-removed = { $name }をお気に入りから削除しました。
toast-booped = { $name }にBoopを送りました。
toast-avatar-hidden = アバターを非表示にしました。
toast-avatar-shown = アバターを表示しました。
toast-interaction-disabled = アバターインタラクションを無効にしました。
toast-interaction-enabled = アバターインタラクションを有効にしました。
toast-chatbox-hidden = チャットボックスを非表示にしました。
toast-chatbox-shown = チャットボックスを表示しました。
toast-muted = { $name }をミュートしました。
toast-unmuted = { $name }のミュートを解除しました。
toast-now-friends = { $name }とフレンドになりました。
toast-friend-request-sent = { $name }にフレンドリクエストを送信しました。
toast-invited-to-group = { $name }を{ $group }に招待しました。
toast-invite-requested = { $name }に招待をリクエストしました。
toast-with-message = { $action } メッセージ：「{ $message }」
toast-unfriended = { $name }をフレンドから削除しました。
toast-background-saved = この端末に背景を保存しました。
profile-demo-avatar-yours = あなたが作成したアバターです。
profile-demo-memo-saved = メモを保存しました。ノートの同期はまだ利用できません。
