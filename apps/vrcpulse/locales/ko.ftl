# VRCPulse 한국어. Keys must match en.ftl exactly (checked by tests).

## common
common-on = 켜짐
common-off = 꺼짐

## theme
theme-system = 시스템 설정
theme-light = 라이트
theme-dark = 다크

## settings
settings-back = 나
settings-title = 설정
settings-appearance = 화면 모드
settings-language = 언어
settings-alerts = 알림
settings-alert-rules = 알림 규칙
settings-alert-rules-sub = 누구의 어떤 활동을 알림으로 받을지
settings-data-privacy = 데이터 및 개인정보
settings-record-activity = 친구 활동 기록
settings-record-activity-hint = 피드와 활동 탭에 쓰입니다. 이 휴대폰에만 저장됩니다.
settings-keep-memos = 메모를 이 휴대폰에 보관
settings-clear-history = 로컬 기록 지우기
settings-avatar-provider = 아바타 검색 제공자
settings-avatar-provider-hint = VRChat에는 아바타 검색이 없습니다. 아바타를 검색하려면 제공자 URL을 추가하세요.
settings-account = 계정
settings-signed-in-as = 로그인 계정
settings-two-factor = 2단계 인증
settings-about = 정보
settings-version = 버전
settings-clear-title = 로컬 기록을 지울까요?
settings-clear-message = 이 휴대폰에 저장된 피드 기록, 활동, 메모가 삭제됩니다. 되돌릴 수 없습니다.
settings-clear-confirm = 지우기
settings-cleared-toast = 지웠습니다 (아직 연결되지 않음)

## sign out
sign-out = 로그아웃
sign-out-busy = 로그아웃 중…
sign-out-title = 로그아웃할까요?
sign-out-message-two-factor = 다시 로그인하려면 비밀번호와 2단계 인증 코드가 필요합니다. 로그인할 때까지 알림이 오지 않습니다.
sign-out-message = 다시 로그인하려면 비밀번호가 필요합니다. 로그인할 때까지 알림이 오지 않습니다.

## errors
error-invalid-credentials = 사용자 이름 또는 비밀번호가 올바르지 않습니다.
error-code-rejected = 코드가 맞지 않습니다. 확인 후 다시 시도하세요.
error-unsupported-two-factor = 이 계정은 VRCPulse가 아직 지원하지 않는 로그인 방식만 사용합니다. VRChat에서 인증 앱이나 이메일 코드를 켜세요.
error-session-expired = 로그인 시간이 초과되었습니다. 비밀번호를 다시 입력하세요.
error-store-locked = 보안 저장소가 잠겨 있습니다. 기기 잠금을 해제한 뒤 다시 시도하세요.
error-store-failed = 이 기기의 보안 저장소가 작동하지 않습니다.
error-network = VRChat에 연결할 수 없습니다. 연결 상태를 확인하고 다시 시도하세요.
error-rate-limited = VRChat이 요청을 제한하고 있습니다. 잠시 후 다시 시도하세요.
error-retry-after = VRChat이 요청을 제한하고 있습니다. { $n }초 후에 다시 시도하세요.
error-session-changed = 로그인 세션이 변경되어 요청이 취소되었습니다.
error-server = VRChat 오류: { $message }
error-server-text = { $text }
error-unexpected = VRChat의 응답을 읽을 수 없습니다. 다시 시도하세요.
error-no-session = VRChat이 세션을 시작하지 않았습니다. 다시 로그인해 보세요.
error-client-start = VRChat 클라이언트를 시작할 수 없습니다.
error-internal = 문제가 발생했습니다. 다시 시도하세요.

## notices
notice-not-saved = 로그인했지만 이 기기에 세션을 저장하지 못했습니다. 다음에 다시 로그인해야 합니다.
notice-memory-only = 앱을 닫을 때까지 로그인 상태가 유지됩니다. 다음에 다시 로그인해야 합니다.
notice-session-expired = 세션이 만료되었습니다. 다시 로그인하세요.
notice-sign-out-failed = 로그아웃을 완료하지 못했습니다:

## login
login-tagline = 내 손안의 VRChat 친구들.
login-signing-you-in = 로그인 중…
login-try-again = 다시 시도
login-username = 사용자 이름 또는 이메일
login-password = 비밀번호
login-signing-in = 로그인 중…
login-sign-in = 로그인
login-password-hint = 비밀번호는 로그인에만 쓰입니다. VRCPulse는 세션만 보관하고 비밀번호는 보관하지 않습니다.
login-missing-credentials = VRChat 사용자 이름과 비밀번호를 입력하세요.
login-verifying = 확인 중…
login-verify = 확인
login-back = 뒤로
two-factor-prompt-totp = { $name } 계정의 인증 앱 코드를 입력하세요
two-factor-prompt-email = VRChat이 계정 이메일로 보낸 코드를 입력하세요
two-factor-prompt-recovery = { $name } 계정의 저장해 둔 복구 코드 중 하나를 입력하세요
two-factor-field-code = 인증 코드
two-factor-field-recovery = 복구 코드
two-factor-switch-totp = 인증 앱 사용하기
two-factor-switch-email = 이메일 코드 사용하기
two-factor-switch-recovery = 복구 코드 사용하기
two-factor-invalid-totp = 인증 앱의 6자리 코드를 입력하세요.
two-factor-invalid-email = 이메일로 받은 6자리 코드를 입력하세요.
two-factor-invalid-recovery = 8자리 복구 코드를 입력하세요.

## friends
friends-load-failed = 친구 목록을 불러오지 못했습니다.
friends-retry = 다시 시도
friends-title = 친구
friends-online-count = { $n }명 온라인
friends-refresh = 친구 목록 새로고침
friends-refreshing = 새로고침 중
friends-search = 친구 검색
friends-search-vrchat = VRChat 검색
friends-loading = 친구 목록 불러오는 중
friends-truncated = 친구 목록이 아직 완전하지 않습니다. { $n }명을 표시합니다.
friends-together = { $n }명 함께
friends-section-elsewhere = 비공개 또는 이동 중
friends-section-website = 웹사이트 접속 중
friends-section-offline = 오프라인
friends-empty = 표시할 친구가 없습니다.
friends-no-match = “{ $query }”와 일치하는 친구가 없습니다.
friends-last-seen = 마지막 접속 { $when }
friends-favorite = 즐겨찾기

## places
place-private = 비공개 인스턴스
place-traveling = 이동 중…
place-website = 웹사이트 접속 중
place-offline = 오프라인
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
status-online = 온라인
status-ask-me = Ask Me
status-busy = 방해 금지
status-offline = 오프라인
trust-visitor = Visitor
trust-new = New User
trust-user = User
trust-known = Known User
trust-trusted = Trusted User

## time
time-just-now = 방금
time-minutes-ago = { $n }분 전
time-hours-ago = { $n }시간 전
time-days-ago = { $n }일 전
time-date = { $date }

## profile
profile-back = 뒤로
profile-loading = 프로필 불러오는 중
profile-not-found = 사용자를 찾을 수 없습니다.
profile-load-failed = 프로필을 불러오지 못했습니다.
profile-details-failed = 전체 프로필을 불러오지 못했습니다.
profile-section-profile = 프로필
profile-section-bio = 소개
profile-trust = 신뢰 등급
profile-platform = 플랫폼
profile-location = 위치
profile-last-login = 마지막 로그인
profile-last-activity = 마지막 활동
profile-joined = 가입일
profile-badges = 배지
tab-info = 정보
friends-offline-count = 오프라인 ({ $n })
friends-show-more = 더 보기
friends-last-login = 마지막 로그인: { $when }
friends-last-activity = 마지막 활동: { $when }
friends-offline-load-failed = 오프라인 친구 목록을 새로고침하지 못했습니다.
tab-groups = 그룹
tab-worlds = 월드
tab-avatars = 아바타
tab-activity = 활동
tab-days = { $n }일
tab-all = 전체
tab-instances = 인스턴스
tab-visits = 방문 기록
tab-users = 사용자
tab-icon = 아이콘
tab-banner = 배너
tab-background = 배경
tab-blocked = 차단
tab-muted = 음소거
tab-avatar = 아바타
tab-friends = 친구
tab-public = 공개
tab-private = 비공개
tab-gallery = 갤러리
tab-overview = 개요
tab-posts = 게시물
tab-events = 이벤트
tab-members = 멤버
tab-photos = 사진
edit-profile-saved-local = 이 기기에 저장했습니다. VRChat 동기화는 아직 연결되지 않았습니다.
toast-demo-action = { $action } (아직 연결되지 않음)
toast-demo-preview = 미리보기에서는 이 기능을 사용할 수 없습니다.
toast-avatar-switched = 아바타를 변경했습니다.
toast-upload-unavailable = 이미지를 업로드할 수 없습니다.
toast-blocked = { $name } 차단 완료.
toast-unblocked = { $name } 차단 해제 완료.
toast-added-to = { $name }에 추가했습니다.
toast-removed = { $name } 항목을 제거했습니다.
toast-moved-to = { $name }으로 이동했습니다.
toast-moderation-undone = { $name }에 대한 관리 설정을 되돌렸습니다.
toast-home-set = 홈으로 설정했습니다.
toast-home-reset = 홈을 초기화했습니다.
toast-created = { $name } 생성 완료.
toast-invites-sent = 초대를 보냈습니다.
toast-visibility-changed = 공개 범위를 변경했습니다.
toast-saved = 저장했습니다.
toast-tags-saved = 태그를 저장했습니다.
toast-joined = { $name }에 가입했습니다.
toast-declined = 거절했습니다.
toast-request-canceled = 요청을 취소했습니다.
toast-request-sent = 가입 요청을 보냈습니다.
toast-group-shown = 프로필에 그룹을 표시했습니다.
toast-group-hidden = 프로필에서 그룹을 숨겼습니다.
toast-group-left = { $name }에서 탈퇴했습니다.
toast-group-invites = { $name }에 { $n }명을 초대했습니다.
toast-posted = 게시했습니다.
toast-event-created = 이벤트를 만들었습니다.
toast-accepted-from = { $name }의 요청을 수락했습니다.
toast-joining = { $name }에 참가하는 중입니다.
toast-invited = { $name }에게 초대를 보냈습니다.
toast-dismissed = 알림을 닫았습니다.
toast-replied = 답장: “{ $message }”
toast-favorite-added = { $name }을(를) 즐겨찾기에 추가했습니다.
toast-favorite-removed = { $name }을(를) 즐겨찾기에서 제거했습니다.
toast-booped = { $name }에게 부프를 보냈습니다.
toast-avatar-hidden = 아바타를 숨겼습니다.
toast-avatar-shown = 아바타를 표시했습니다.
toast-interaction-disabled = 아바타 상호작용을 차단했습니다.
toast-interaction-enabled = 아바타 상호작용을 허용했습니다.
toast-chatbox-hidden = 채팅 상자를 숨겼습니다.
toast-chatbox-shown = 채팅 상자를 표시했습니다.
toast-muted = { $name } 음소거 완료.
toast-unmuted = { $name } 음소거 해제 완료.
toast-now-friends = { $name }님과 친구가 되었습니다.
toast-friend-request-sent = { $name }에게 친구 요청을 보냈습니다.
toast-invited-to-group = { $name }을(를) { $group }에 초대했습니다.
toast-invite-requested = { $name }에게 초대를 요청했습니다.
toast-with-message = { $action } 메시지: “{ $message }”
toast-unfriended = { $name }을(를) 친구 목록에서 제거했습니다.
toast-background-saved = 이 기기에 배경을 저장했습니다.
profile-demo-avatar-yours = 내가 만든 아바타입니다.
profile-demo-memo-saved = 메모를 저장했습니다. 노트 동기화는 아직 연결되지 않았습니다.
