// Imported only by the explicit PROTO-network entry point.
import 'bridge.dart';
import 'session.dart';

class NetworkSession extends Session {
  NetworkSession(Bridge bridge) : super(bridge, network: true);

  @override
  String operationFailure(String operation, NativeReply? reply) {
    if (operation != 'login') return super.operationFailure(operation, reply);
    final stage = reply?.loginStage;
    if (stage == null) {
      final code = reply == null || reply.ffiFailure
          ? 'ffi_decode'
          : switch (reply.status) {
              5 => 'no_native_host',
              6 => 'account_busy',
              12 => 'key_missing',
              4 => 'native_panic_or_internal',
              _ => 'wrapper_error',
            };
      return 'Login failed: $code';
    }
    const stages = [
      'ffi_decode',
      'connect_tls',
      'challenge_exchange',
      'exporter',
      'challenge_validation',
      'proof_preparation',
      'proof_submission',
      'local_storage',
      'account_busy',
      'budget_clock',
      'budget_expired',
      'wrapper_error',
    ];
    if (stage < 1 || stage > 11) return 'Login failed: ffi_decode';
    return 'Login failed: ${stages[stage]}';
  }

  int admittedManualSends = 0;
  String _feedback = '';
  @override
  String get manualSendStatus =>
      'Sent: $admittedManualSends (manual, this app session). $_feedback';
  @override
  bool get busyFeedbackEnabled => true;

  @override
  bool get sendPreemptsPolling => true;

  @override
  void sendQueued() {
    _feedback = 'Sending after the current check...';
  }

  @override
  void sendDropped() {
    _feedback =
        'Pending send dropped; nothing sent. Tap Send again when ready.';
  }

  @override
  void reportAlreadySending() {
    _feedback = 'Already sending; nothing more queued';
    notifyListeners();
  }

  @override
  void closeQueued() {
    _feedback =
        'Closing after the current check; any pending send was dropped.';
  }

  @override
  void closeCompleted(bool succeeded) {
    _feedback = succeeded
        ? 'Closed; polling stopped.'
        : 'Close unavailable; polling stopped. Check connection state.';
  }

  @override
  void reportUnavailable() {
    _feedback = 'App paused or closing. Nothing queued by this tap.';
    notifyListeners();
  }

  @override
  void reportBusy() {
    if (hasPendingClose) {
      closeQueued();
    } else if (hasPendingSend) {
      sendQueued();
    } else {
      _feedback = 'Busy, try again. Nothing queued.';
    }
    notifyListeners();
  }

  @override
  void sendStarted() {
    _feedback = 'Sending; awaiting admission.';
  }

  @override
  void sendCompleted(NativeReply? reply) {
    final event = reply?.event;
    if (reply?.status == 0 && event?.kind == 2 && event?.outcome == 2) {
      admittedManualSends++;
      _feedback = 'Admitted by relay; peer delivery unknown.';
    } else if (event?.unconfirmedSend == true) {
      _feedback = 'Local send result unconfirmed. Count unchanged.';
    } else if (reply?.status == 0 && event?.kind == 2 && event?.outcome == 5) {
      _feedback =
          'Relay acceptance unconfirmed. Message still pending. Count unchanged.';
    } else {
      _feedback = 'Send admission unknown or unavailable; count unchanged.';
    }
  }
}
