#ifndef SIGRELAY_ABI_V1_H
#define SIGRELAY_ABI_V1_H
#include <stddef.h>
#include <stdint.h>
/* JNI_EXPORT: Java_dev_sigrelay_sigrelay_1memory_MainActivity_nativeInit
 * Android-only safe EnvUnowned entry; Context supplies CE noBackupFilesDir/VM.
 * Not callable from Dart; no JVM pointer is accepted by the C provisioning call.
 */
#ifdef __cplusplus
extern "C" {
#endif
/* Rust bootstrap: construct a provisioned native Host and call host::register.
 * No private-key import or enrollment authority is exposed to C.
 * Serialize calls on a worker isolate; concurrent calls return BUSY. Calls may
 * block for transport I/O (each socket read has a 60 s timeout, not each call).
 * Cancel is between calls, closes stream/session, and cannot retract admission.
 * Successful Close invalidates id; SR_BUSY leaves it valid while a call executes.
 * Never call back into this ABI from Host. No callbacks or Rust allocations cross C.
 *
 * For every call below: caller owns readable input and writable output/written.
 * Nonempty ranges must be valid, nonoverlapping; written is aligned size_t.
 * NULL permitted only for zero-length byte ranges; written must be nonnull.
 * OutputTooSmall writes 16448 to written and does no I/O, RNG, clock or mutation.
 * Range/alias/alignment errors touch nothing; later errors write zero.
 * Sizing is conservative, not semantic validation. All calls need full capacity.
 * No input pointer survives the call. Caller clears plaintext output after use.
 * Handles are nonzero, never reused; maximum 64 live hosts. Bare library loading
 * creates no identity: Rust/U8 supplies trusted TLS, credentials and key policy.
 */
enum sigrelay_status {
 SR_OK=0, SR_INVALID_ARGUMENT=1, SR_INVALID_CANONICAL_INPUT=2,
 SR_OUTPUT_TOO_SMALL=3, SR_INTERNAL_FAILURE=4, SR_INVALID_HANDLE=5,
 SR_BUSY=6, SR_UNAVAILABLE=7, SR_REJECTED=8, SR_DISCONNECTED=9,
 SR_STREAM_ENDED=10, SR_UNSUPPORTED=11, SR_KEY_MISSING=12,
 SR_STORAGE_FULL=13, SR_INDETERMINATE=15, SR_KEY_RECOVERY=16,
 SR_FORMAT_RESET_REQUIRED=18
};
#define SR_EVENT_CAPACITY 16448
/* Byte record, NOT a C struct: little endian, no native padding.
 * offsets: version:u16@0 (=2), kind:u16@2, outcome:u32@4, id:32@8,
 * seq:u64@40, ordinal:u64@48, text_len:u32@56, flags:u32@60, text@64.
 * SR_MESSAGE and pending-list rows carry exact UTF-8 text, no terminator.
 * Pending-list rows use SR_SEND, outcome Pending or Expired, and seq=index+1.
 * flags: bit0 authenticated, bit1 subscribed, bit3 compiled development network
 * profile (presentation only, not authentication), bit5 unconfirmed local send
 * (Pending with an id for Retry).
 * Pending with bit5 can require confirming the original save before emission
 * or completing local cleanup of an observed admission without another submit.
 * Bit6 means settled (no account durability or cleanup check outstanding).
 * Receive bit4 marks an envelope held back without being recorded because
 * local quarantine is full. Public id is logical id for Send, payload
 * id for Message; zero otherwise. Message seq is history index+1 and ordinal
 * is total rows. Receive keeps admission coordinates. Gap ordinal is missed count.
 * In the proto-network-app build, failed Login may return SR_OK with a
 * SR_LOGIN_DIAGNOSTIC record. Outcome is SR_OUTCOME_REJECTED, seq is the
 * login stage, ordinal is the underlying sigrelay_status, and flags is 8.
 * The record has a zero id and zero text length.
 */
enum sigrelay_event_kind { SR_STATE=1, SR_SEND=2, SR_MESSAGE=3,
 SR_RECEIVE=4, SR_IDLE=5, SR_INVITATION=6, SR_GAP=7, SR_LOGIN_DIAGNOSTIC=8 };
enum sigrelay_outcome { SR_NONE=0, SR_PENDING=1, SR_ADMITTED=2,
 SR_STALE_REFRESH=3, SR_TRY_LATER=4, SR_OUTCOME_REJECTED=5, SR_PROCESSED=6,
 SR_DUPLICATE=7, SR_CONFLICT=8, SR_EXPIRED=9, SR_INVITATION_VALID=10,
 SR_INVITATION_MISS=11, SR_INTEGRITY=12, SR_NOT_PENDING=17 };
/* send: exact UTF-8 (1..16384).
 * retry/refresh/acknowledge_expired: exact logical id (32 bytes).
 * An expired Retry or Refresh reports Send/Expired with that id. A row is
 * retained until acknowledged or retired to make room in a full list.
 * acknowledge_expired is local and returns Idle on success, including repeated
 * acknowledgement of a session-known expired id. Active/unknown ids are rejected.
 * invitation: env[32],fetch_id[32],digest[48],request_id[32],response SRBE tail.
 * history/pending: zero-based index (u64 LE); other operations take empty input.
 * History, pending and their end-of-list Idle events carry ordinal=total rows.
 * StorageFull refused the commit. Indeterminate requires the next operation
 * to verify durable local state. KeyRecovery requires explicit local recovery.
 * Invitation is local verification only; the U4 relay does not implement
 * invitation request/bootstrap operations. Fetch/next decrypt
 * using installed key/admission policy and commit before exposing text/cursor.
 * Local send/admission is never a delivery/read receipt.
 */
#define SR_OPERATION(name) uint32_t sigrelay_v2dev_abi_v1_##name( \
 uint64_t handle, const uint8_t *input, size_t input_len, \
 uint8_t *output, size_t capacity, size_t *written)
SR_OPERATION(login);
SR_OPERATION(send);
SR_OPERATION(retry);
SR_OPERATION(refresh);
SR_OPERATION(acknowledge_expired);
SR_OPERATION(fetch);
SR_OPERATION(subscribe);
SR_OPERATION(next);
SR_OPERATION(high_water);
SR_OPERATION(status);
SR_OPERATION(cancel);
SR_OPERATION(reconnect);

/* Invitation event (kind 6): outcome 10 = valid, 11 = unusable.
 * All unusable-link causes use outcome 11. Only a locally verified capability
 * expired beyond the client tolerance sets flags bit 2 (clock hint).
 * Bits 0 and 1 keep their authentication/stream meaning. V2-REQ-002 / V2-RELAY-036.
 */

SR_OPERATION(invitation);
SR_OPERATION(history);
SR_OPERATION(pending);
#undef SR_OPERATION
uint32_t sigrelay_v2dev_abi_v1_close(uint64_t handle);
/* Native PROTO factory installed by the Android Context initializer only.
 * action 0=open existing, 1=explicit create, 2=explicit reset (close first).
 * input empty, capacity >=8, returns 8-byte LE handle (zero for reset).
 * OutputTooSmall writes 8 and causes no mutation. No implicit create/repair.
 * Builds without the proto-app factory return Unsupported. Missing platform key returns KeyMissing.
 */
uint32_t sigrelay_v2dev_abi_v1_provision(uint64_t action, const uint8_t *input,
 size_t input_len, uint8_t *output, size_t capacity, size_t *written);
#ifdef __cplusplus
}
#endif
#endif
