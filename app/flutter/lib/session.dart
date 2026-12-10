import 'dart:async';
import 'package:flutter/foundation.dart';
import 'bridge.dart';
import 'history_window.dart';

part 'session_receive.dart';

enum _RecoveryStop {
  ready,
  unsettled,
  probeError;

  bool canWake(NativeReply? reply, bool outerRetry) => switch (this) {
    ready => true,
    unsettled => reply?.status == 0 && reply?.event?.settled == true,
    probeError => outerRetry,
  };
}

class PendingSend {
  const PendingSend(
    this.id,
    this.text,
    this.outcome, {
    this.unconfirmed = false,
    this.initialSaveUnconfirmed = false,
  });

  final String id, text;
  final int outcome;
  final bool unconfirmed, initialSaveUnconfirmed;
  bool get expired => outcome == 9;
  bool get needsRefresh => outcome == 3;
}

class Session extends ChangeNotifier {
  Session(this.bridge, {this.network = false}) {
    if (network) connection = 'Development network account / not authenticated';
  }
  final Bridge bridge;
  final _history = HistoryWindow();
  List<String> get messages => _history.messages;
  bool get historyHasMissing => _history.hasMissing;
  String connection = 'Authentication unknown';
  String gap = '';
  String failure = '';
  String admission = '';
  String blocked = '';
  bool _historyNeedsRecovery = false;
  _RecoveryStop _historyStop = _RecoveryStop.ready;
  bool _resyncRunning = false;
  bool _resyncAgain = false;
  bool _resumeRequested = false;
  bool _storageBackoff = false;
  Duration? _fetchBackoff;
  bool _probeBlockedReceive = false;
  bool _accountOpen = false;
  final _sending = <String, PendingSend>{};
  final _sentAgain = <String>{};
  final _reconcileIds = <String>[];
  bool _pendingNeedsRestore = false;
  _RecoveryStop _pendingStop = _RecoveryStop.ready;
  String? _autoRetryId;
  bool get canRetrySend => _sending.values.any((row) => !row.expired);
  bool get unconfirmedSend => _sending.values.any((row) => row.unconfirmed);
  bool get authenticated => _authenticated;
  bool canRetryPending(PendingSend row) =>
      _authenticated && !busy && !row.expired && !row.needsRefresh;

  bool retryInFlight(String id) =>
      _activeOperation == 'retry' && _activeRetryId == id;
  Iterable<PendingSend> get pendingSends => _sending.values;
  static const _storageRetryInterval = Duration(seconds: 30);
  static const _historyTotalIndex = 1 << 62;

  Future<void> retrySend([String? id]) async {
    final retry = id ?? _autoRetryId;
    final row = _sending[retry];
    if (retry != null && row != null && canRetryPending(row)) {
      await run('retry', retry);
    }
  }

  bool canSendAgain(String id) =>
      _authenticated && !unconfirmedSend && !_sentAgain.contains(id);

  Future<void> sendAgain(String id) async {
    final row = _sending[id];
    if (row == null || !row.expired || !canSendAgain(id) || busy) return;
    await _run('send', row.text, replacingExpired: id);
  }

  Future<void> dismissExpired(String id) async {
    if (_sending[id]?.expired == true) await run('acknowledge_expired', id);
  }

  // Network entry point supplies optional presentation without importing its UI.
  String get manualSendStatus => '';
  bool get busyFeedbackEnabled => false;
  void reportBusy() {}
  bool get sendPreemptsPolling => false;
  void sendQueued() {}
  void closeQueued() {}
  void closeCompleted(bool succeeded) {}
  void reportUnavailable() {}
  bool get hasPendingSend => _pendingSend != null;
  bool get hasPendingClose => _pendingClose;
  void sendDropped() {}
  void reportAlreadySending() {}
  void sendStarted() {}
  void sendCompleted(NativeReply? reply) {}
  bool busy = false;
  bool _closed = false;
  bool _foreground = true;
  bool _suspending = false;
  bool network;
  bool _authenticated = false;
  Timer? _poll;
  String? _activeOperation;
  String? _activeRetryId;
  String? _pendingSend;
  bool _pendingClose = false;
  static const pollInterval = Duration(milliseconds: 100);
  void resume() {
    _foreground = true;
    if (_pendingClose && !busy) {
      _pendingClose = false;
      run('close');
    } else if (_storageBackoff &&
        _authenticated &&
        blocked.isEmpty &&
        !busy &&
        _autoRetryId == null) {
      _resumeRequested = _accountOpen;
      run('fetch');
    } else if (_accountOpen && !busy) {
      run('resume');
    } else if (busy && _accountOpen) {
      _resumeRequested = true;
      if (_resyncRunning) _resyncAgain = true;
    } else {
      _schedule();
    }
  }

  void pausePolling() {
    _foreground = false;
    _dropPendingSend();
    _stopPolling();
  }

  void _stopPolling() {
    _poll?.cancel();
    _poll = null;
  }

  void _schedule() {
    _stopPolling();
    if (_closed || !_foreground || !_authenticated || busy || _pendingClose)
      return;
    final delay = _storageBackoff ? _storageRetryInterval : pollInterval;
    if (_autoRetryId != null) {
      _poll = Timer(delay, retrySend);
    } else if (network && (blocked.isEmpty || _probeBlockedReceive)) {
      _poll = Timer(
        _storageBackoff ? delay : _fetchBackoff ?? delay,
        () => run('fetch'),
      );
    }
  }

  String get _unauthenticated => network
      ? 'Development network account / not authenticated'
      : 'Not authenticated';
  void _clearPresentation() {
    _history.clear();
    admission = '';
    gap = '';
    blocked = '';
    _historyNeedsRecovery = false;
    _historyStop = _RecoveryStop.ready;
    _resyncAgain = false;
    _resumeRequested = false;
    _storageBackoff = false;
    _fetchBackoff = null;
    _probeBlockedReceive = false;
    _accountOpen = false;
    _sending.clear();
    _sentAgain.clear();
    _reconcileIds.clear();
    _pendingNeedsRestore = false;
    _pendingStop = _RecoveryStop.ready;
    _autoRetryId = null;
  }

  bool _isCurrent(int generation) => !_closed && generation == _generation;

  Future<void> _recoverHistory(
    int generation, {
    NativeReply? wake,
    bool outerRetry = false,
  }) async {
    if (!_historyStop.canWake(wake, outerRetry)) return;
    _historyStop = _RecoveryStop.ready;
    if (_resyncRunning) {
      _resyncAgain = true;
      return;
    }
    _resyncRunning = true;
    try {
      do {
        _resyncAgain = false;
        if (!await _probeHistory(generation)) return;
      } while (_resyncAgain && _isCurrent(generation));
    } catch (_) {
      if (_isCurrent(generation)) {
        _historyStop = _RecoveryStop.probeError;
        if (failure.isEmpty) failure = 'Native history unavailable.';
      }
    } finally {
      _resyncRunning = false;
    }
  }

  Future<bool> _probeHistory(int generation) async {
    // An out-of-range History reply can report a provisional total. It cannot
    // resize the displayed window or trigger another read on its own.
    _historyNeedsRecovery = true;
    final end = await bridge.call('history', '$_historyTotalIndex');
    if (!_isCurrent(generation)) return false;
    final tail = end.event;
    if (end.status != 0 ||
        tail == null ||
        tail.kind != 5 ||
        !tail.settled ||
        tail.ordinal < _history.end) {
      _historyStop =
          end.status == 15 ||
              (end.status == 0 && tail?.kind == 5 && tail?.settled == false)
          ? _RecoveryStop.unsettled
          : _RecoveryStop.probeError;
      if (failure.isEmpty) failure = 'Native history unavailable.';
      return false;
    }
    final total = tail.ordinal;
    _history.requestLatest(total);
    for (final index in _history.missing) {
      final reply = await bridge.call('history', '$index');
      if (!_isCurrent(generation)) return false;
      final row = reply.event;
      if (reply.status == 0 &&
          row != null &&
          row.kind == 3 &&
          row.seq == index + 1 &&
          row.ordinal == total) {
        _history.accept(row);
      }
    }
    _historyNeedsRecovery = _history.hasMissing;
    if (total > HistoryWindow.limit) {
      gap = 'Showing the latest 256 received messages.';
    }
    return true;
  }

  Future<void> _restorePending(
    int generation, {
    NativeReply? wake,
    bool outerRetry = false,
  }) async {
    if (!_pendingStop.canWake(wake, outerRetry)) return;
    _pendingStop = _RecoveryStop.probeError;
    _reconcileIds.clear();
    _pendingNeedsRestore = true;
    final restored = <String, PendingSend>{};
    for (var index = 0; index <= 256; index++) {
      final reply = await bridge.call('pending', '$index');
      if (!_isCurrent(generation)) return;
      final row = reply.event;
      if (reply.status == 0 &&
          row != null &&
          row.kind == 5 &&
          row.settled &&
          row.ordinal == index) {
        // A settled listing can omit an id retired for capacity. An exact
        // Retry distinguishes expiry from an id the host no longer knows.
        for (final send in _sending.values) {
          if (!send.expired &&
              send.id != _autoRetryId &&
              !restored.containsKey(send.id)) {
            _reconcileIds.add(send.id);
          }
        }
        for (final send in restored.values) {
          final existing = _sending[send.id] ?? send;
          _sending[send.id] = send.expired ? send : existing;
          if (send.expired) {
            _clearExactRetry(send.id);
          } else if (!existing.expired &&
              !existing.needsRefresh &&
              send.id != _autoRetryId) {
            _reconcileIds.add(send.id);
          }
        }
        _pendingNeedsRestore = false;
        _pendingStop = _RecoveryStop.ready;
        return;
      }
      final id = row?.logicalId;
      if (reply.status != 0 ||
          row == null ||
          !row.settled ||
          row.kind != 2 ||
          (row.outcome != 1 && row.outcome != 9) ||
          id == null ||
          row.seq != index + 1 ||
          row.ordinal <= index ||
          restored.containsKey(id) ||
          index == 256) {
        if (reply.status == 15 ||
            (reply.status == 0 && row?.settled == false)) {
          _pendingStop = _RecoveryStop.unsettled;
        }
        if (failure.isEmpty) failure = 'Pending sends could not be loaded.';
        return;
      }
      restored[id] = PendingSend(id, row.text, row.outcome);
    }
  }

  Future<void> _reconcilePending(int generation) async {
    // The listing is complete before the first Retry can remove a row and
    // shift the indexes. Every subsequent operation is by logical id.
    if (_pendingNeedsRestore) return;
    while (_foreground &&
        _authenticated &&
        _reconcileIds.isNotEmpty &&
        _isCurrent(generation)) {
      final id = _reconcileIds.first;
      final reply = await bridge.call('retry', id);
      if (!_isCurrent(generation)) return;
      if (reply.status != 0) {
        _reportFailure('retry', reply);
        return;
      }
      final event = reply.event;
      if (event == null || event.kind != 2 || event.logicalId != id) return;
      _reconcileIds.removeAt(0);
      _authenticated = event.flags & 1 != 0;
      if (!_authenticated) connection = _unauthenticated;
      _acceptSend('retry', id, event);
      if (event.unconfirmedSend || event.outcome == 4) return;
    }
  }

  void _dropPendingSend() {
    if (_pendingSend == null) return;
    _pendingSend = null;
    sendDropped();
    if (!_closed) notifyListeners();
  }

  void _whileBusy(String operation, String text) {
    if (sendPreemptsPolling &&
        _activeOperation == 'fetch' &&
        operation == 'close') {
      _dropPendingSend();
      _pendingClose = true;
      _stopPolling();
      closeQueued();
      notifyListeners();
      return;
    }
    if (_pendingClose) {
      reportBusy();
      return;
    }
    if (sendPreemptsPolling && operation == 'send') {
      if (_pendingSend != null || _activeOperation == 'send') {
        reportAlreadySending();
        return;
      }
      if (_activeOperation == 'fetch' && network && _authenticated) {
        _pendingSend = text;
        sendQueued();
        notifyListeners();
        return;
      }
    }
    reportBusy();
  }

  Future<void> _finishOperation(int generation) async {
    busy = false;
    _activeOperation = null;
    _activeRetryId = null;
    if (generation != _generation) {
      _pendingSend = null;
      _pendingClose = false;
    } else {
      // Close remains valid even when the completed fetch lost authentication.
      final closing = _pendingClose;
      _pendingClose = closing && !_foreground;
      if (closing && _foreground && !_closed && !_suspending) {
        await run('close');
        return;
      }
      if (_resumeRequested && _foreground && !_closed && !_suspending) {
        _resumeRequested = false;
        await run('resume');
        return;
      }
      if (!_foreground || !_authenticated || failure.isNotEmpty) {
        _dropPendingSend();
      }
      final text = _pendingSend;
      _pendingSend = null;
      if (text != null) {
        await run('send', text);
      } else {
        _schedule();
      }
    }
    if (!_closed) notifyListeners();
  }

  int _generation = 0;
  Future<void> suspend() async {
    _suspending = true;
    _foreground = false;
    _authenticated = false;
    _stopPolling();
    _generation++;
    _pendingClose = false;
    _dropPendingSend();
    _clearPresentation();
    failure = '';
    connection = 'Closed';
    if (!_closed) notifyListeners();
    try {
      await bridge.call('close');
    } finally {
      _suspending = false;
    }
  }

  String operationFailure(String operation, NativeReply? reply) =>
      'Native operation unavailable.';

  void _reportFailure(
    String operation,
    NativeReply reply, {
    String? automaticRetry,
  }) {
    failure = switch (reply.status) {
      5 => 'No native host. Open or create a development account.',
      6 => 'Account busy in another operation or process.',
      9 || 10 => 'Disconnected.',
      7 when operation == 'fetch' => 'Receive check temporarily unavailable.',
      8 when operation == 'fetch' =>
        'Receive check refused. Log in again to resume polling.',
      13 when operation == 'retry' && automaticRetry != null =>
        'Could not retry: storage is full. Free up space. sigRelay will keep trying.',
      12 =>
        'Platform key missing. Local data was kept; explicit reset is required.',
      13 when operation == 'fetch' =>
        'Storage full. Free up space so new messages '
            'can be saved. Messages waiting on the relay expire. sigRelay will keep trying.',
      13 when operation == 'send' => 'Not sent. Free up space, then try again.',
      13 when operation == 'retry' =>
        'Could not retry: storage is full. The message is still pending. '
            'Free up space, then retry it.',
      13 => 'Local storage is full. Free up space and try again.',
      15 when operation == 'open' =>
        'Could not confirm local storage. Try opening the account again.',
      15 when operation == 'create' =>
        'Could not confirm local storage. Try opening the account.',
      15 =>
        'Could not confirm the last change was saved. sigRelay is checking before it continues.',
      16 =>
        'Platform key cannot open this account. Local data was kept; explicit reset is required.',
      _ => operationFailure(operation, reply),
    };
    if (network && operation == 'login' && reply.status < 13) {
      failure = operationFailure(operation, reply);
    }
    if (operation == 'fetch' && (reply.status == 13 || reply.status == 15)) {
      _storageBackoff = true;
      return;
    }
    if ((operation == 'send' || operation == 'retry') &&
        const [8, 13, 15].contains(reply.status)) {
      if (automaticRetry != null) {
        if (reply.status == 8) {
          admission =
              'Send result unconfirmed. Use Retry same attempt to check.';
        } else {
          _autoRetryId = automaticRetry;
          _storageBackoff = true;
        }
      }
      return;
    }
    _authenticated = false;
    connection = network ? _unauthenticated : 'Authentication unknown';
  }

  void _clearExactRetry(String id) {
    if (_autoRetryId == id) _autoRetryId = null;
  }

  Future<void> _acknowledgeExpired(String id, int generation) async {
    final reply = await bridge.call('acknowledge_expired', id);
    if (!_isCurrent(generation)) return;
    final event = reply.event;
    if (reply.status != 0 ||
        event == null ||
        event.kind != 5 ||
        !event.settled) {
      failure = 'Could not dismiss the expired message. Try again.';
      return;
    }
    _sending.remove(id);
    _sentAgain.remove(id);
  }

  void _acceptSend(String operation, String input, NativeEvent event) {
    final id = event.logicalId;
    final prior = _sending[id];
    if (id != null) {
      if (const [1, 3, 4, 5].contains(event.outcome)) {
        final text = operation == 'send' ? input : prior?.text ?? '';
        _sending[id] = PendingSend(
          id,
          text,
          event.outcome,
          unconfirmed: event.unconfirmedSend,
          initialSaveUnconfirmed:
              event.unconfirmedSend &&
              (operation == 'send' || prior?.initialSaveUnconfirmed == true),
        );
        if (event.unconfirmedSend) {
          _autoRetryId = id;
        } else {
          _clearExactRetry(id);
        }
      } else if (event.outcome == 9) {
        if (prior != null) _sending[id] = PendingSend(id, prior.text, 9);
        _reconcileIds.remove(id);
        _clearExactRetry(id);
      } else if (event.outcome == 2 || event.outcome == 17) {
        _sending.remove(id);
        _sentAgain.remove(id);
        _clearExactRetry(id);
      }
    }
    admission = switch (event.outcome) {
      1 when event.unconfirmedSend && _authenticated =>
        'Send result could not be confirmed locally. sigRelay will retry the same message.',
      1 => 'Admission unknown. Retry the same attempt when connected.',
      2 => 'Admitted by relay; peer delivery unknown.',
      3 => 'Send needs a newer key release before another attempt.',
      4 => 'Relay asked to try again later. Retry the same attempt.',
      5 =>
        'Relay acceptance could not be confirmed. The message is still pending and can be '
            'retried. Sending it again may duplicate it.',
      9 => 'Delivery was unconfirmed when the send deadline passed.',
      17 when prior?.initialSaveUnconfirmed == true =>
        'Not sent. The draft is still available.',
      17 => 'No longer pending.',
      _ => 'Send outcome unknown.',
    };
  }

  void _updateConnection(NativeEvent event) {
    network = event.flags & 8 != 0;
    _authenticated = event.flags & 1 != 0;
    connection = _authenticated
        ? (network
              ? 'Development network account / authenticated'
              : 'Authenticated')
        : _unauthenticated;
  }

  Future<void> _acceptReply(
    String operation,
    String input,
    NativeReply reply,
    int generation, {
    String? automaticRetry,
  }) async {
    if (operation == 'reset' || operation == 'close') {
      _clearPresentation();
      connection = 'Closed';
      _authenticated = false;
    }
    if (operation == 'open' || operation == 'create') {
      _clearPresentation();
      await _recoverHistory(generation);
      if (!_isCurrent(generation)) return;
      final status = await bridge.call('status');
      if (!_isCurrent(generation)) return;
      if (status.status != 0 || status.event == null) {
        failure = 'Native status unavailable.';
      } else {
        network = status.event!.flags & 8 != 0;
        _authenticated = !network && status.event!.flags & 1 != 0;
      }
      _accountOpen = true;
      if (_historyStop == _RecoveryStop.unsettled) {
        await _recoverHistory(generation, wake: status);
        if (!_isCurrent(generation)) return;
      }
      connection = network
          ? _unauthenticated
          : 'Synthetic reference account open';
      await _restorePending(generation);
      if (!_isCurrent(generation)) return;
      await _reconcilePending(generation);
      if (!_isCurrent(generation)) return;
    }
    final event = reply.event;
    if (event != null) {
      _updateConnection(event);
      if (operation == 'login' && _authenticated) {
        _probeBlockedReceive = blocked.isNotEmpty;
        _fetchBackoff = null;
      }
      if (operation == 'fetch') {
        // A successful relay check can replace a warning even on an empty
        // page. Draining this page can report a refusal again.
        _probeBlockedReceive = false;
        blocked = '';
        _fetchBackoff = null;
      }
      _receiveEvent(event);
      if (event.kind == 2) _acceptSend(operation, input, event);
    }
    final automaticRetrySettled =
        automaticRetry != null &&
        event?.logicalId == automaticRetry &&
        event?.unconfirmedSend == false;
    if (_accountOpen &&
        operation != 'open' &&
        operation != 'create' &&
        (operation == 'login' ||
            _pendingNeedsRestore ||
            automaticRetrySettled)) {
      if (_pendingNeedsRestore) {
        await _restorePending(
          generation,
          wake: reply,
          outerRetry: operation == 'fetch',
        );
      }
      if (_isCurrent(generation)) await _reconcilePending(generation);
    }
    if (operation == 'retry') _storageBackoff = false;
    if (operation == 'fetch') {
      _storageBackoff = false;
      if (event != null && event.kind != 5) await _drainReceive(generation);
    }
  }

  Future<void> run(String operation, [String text = '']) =>
      _run(operation, text);

  Future<void> _run(
    String operation,
    String text, {
    String? replacingExpired,
  }) async {
    if (_closed) return;
    if (_suspending || !_foreground) {
      reportUnavailable();
      return;
    }
    if (busy) {
      _whileBusy(operation, text);
      return;
    }
    if (operation == 'send' && unconfirmedSend) {
      failure = 'A pending send needs an exact retry before sending again.';
      notifyListeners();
      return;
    }
    _stopPolling();
    busy = true;
    _activeOperation = operation;
    _activeRetryId = operation == 'retry' ? text : null;
    final sending = operation == 'send' || operation == 'retry';
    final automaticRetry = operation == 'retry' && _autoRetryId == text
        ? _autoRetryId
        : null;
    if (automaticRetry != null) _autoRetryId = null;
    if (sending) sendStarted();
    failure = '';
    if (operation == 'reset') {
      _clearPresentation();
      connection = 'Closed';
      _authenticated = false;
    }
    final generation = _generation;
    notifyListeners();
    try {
      if (operation == 'resync' || operation == 'resume') {
        await _recoverHistory(generation, outerRetry: true);
        if (_isCurrent(generation) && operation == 'resume') {
          await _restorePending(generation, outerRetry: true);
          if (_isCurrent(generation)) await _reconcilePending(generation);
        }
        return;
      }
      if (operation == 'acknowledge_expired') {
        await _acknowledgeExpired(text, generation);
        return;
      }
      final reply = await bridge.call(operation, text);
      // A relay admission still counts if Close raced the send. Only the
      // presentation and account state below are generation-bound.
      if (!_closed && sending) sendCompleted(reply);
      if (!_isCurrent(generation)) return;
      if (reply.status != 0) {
        if (operation == 'fetch') {
          await _reportReceiveFailure(reply, generation);
          if (_isCurrent(generation)) _historyNeedsRecovery = true;
        } else {
          _reportFailure(operation, reply, automaticRetry: automaticRetry);
        }
      } else {
        await _acceptReply(
          operation,
          text,
          reply,
          generation,
          automaticRetry: automaticRetry,
        );
      }
      final event = reply.event;
      if (_isCurrent(generation) &&
          replacingExpired != null &&
          reply.status == 0 &&
          event != null &&
          event.logicalId != null &&
          event.logicalId != replacingExpired &&
          const [1, 2, 3, 4, 5].contains(event.outcome)) {
        _sentAgain.add(replacingExpired);
        if (!event.unconfirmedSend) {
          await _acknowledgeExpired(replacingExpired, generation);
        }
      }
      if (_isCurrent(generation) &&
          !_pendingClose &&
          operation != 'open' &&
          operation != 'create' &&
          (operation == 'cancel' ||
              operation == 'reconnect' ||
              ((_historyNeedsRecovery || _accountOpen) &&
                  (operation == 'fetch' || operation == 'login')) ||
              (_accountOpen && (reply.status != 0 || _historyNeedsRecovery)))) {
        await _recoverHistory(
          generation,
          wake: reply,
          outerRetry: operation == 'fetch',
        );
      }
    } catch (_) {
      if (_isCurrent(generation)) {
        if (sending) sendCompleted(null);
        if (operation == 'fetch') _historyNeedsRecovery = true;
        _authenticated = false;
        connection = network ? _unauthenticated : 'Authentication unknown';
        failure = operationFailure(operation, null);
      }
    } finally {
      if (_isCurrent(generation) && operation == 'close') {
        closeCompleted(failure.isEmpty);
      }
      await _finishOperation(generation);
    }
  }

  @override
  void dispose() {
    _closed = true;
    _pendingClose = false;
    _dropPendingSend();
    _stopPolling();
    _authenticated = false;
    _clearPresentation();
    _generation++;
    bridge.call('close');
    super.dispose();
  }
}
