part of 'session.dart';

extension _SessionReceive on Session {
  void _receiveEvent(NativeEvent event) {
    if (event.kind == 3) {
      if (!_history.accept(event)) _historyNeedsRecovery = true;
      if (_history.end > HistoryWindow.limit) {
        gap = 'Showing the latest 256 received messages.';
      }
    }
    if (event.kind == 4 && (event.outcome == 5 || event.outcome == 8)) {
      blocked = event.receiveHeldBack
          ? 'Receiving is blocked because local quarantine is full. '
                'This envelope could not be recorded and later messages may be delayed.'
          : 'Receiving in this conversation is blocked. A delivery could '
                'not be checked and later messages may be delayed.';
    }
    if (event.kind == 7) {
      gap =
          'Native host reports ${event.ordinal} missed messages; history may be incomplete.';
    }
  }

  Future<void> _drainReceive(int generation) async {
    for (var i = 0; i < 256; i++) {
      final reply = await bridge.call('next');
      if (!_isCurrent(generation)) return;
      if (reply.status != 0) {
        _reportFailure('fetch', reply);
        _historyNeedsRecovery = true;
        return;
      }
      final event = reply.event;
      if (event == null || event.kind == 5) return;
      _receiveEvent(event);
    }
    _authenticated = false;
    connection = network
        ? 'Development network account / polling paused'
        : _unauthenticated;
    gap = 'Receive presentation limit reached. Open history again.';
  }

  Future<void> _reportReceiveFailure(NativeReply reply, int generation) async {
    if (reply.status == 7) {
      // TRY_LATER permits another fetch on a live native session. An outer
      // REJECTED can invalidate the relay session with the connection still open.
      final status = await bridge.call('status');
      if (!_isCurrent(generation)) return;
      final event = status.event;
      if (status.status == 0 && event?.kind == 1) {
        _updateConnection(event!);
      } else if (status.status == 5) {
        _authenticated = false;
        connection = _unauthenticated;
      }
      if (_authenticated) {
        failure =
            'Receive check temporarily unavailable. sigRelay will try again.';
        final previous = _fetchBackoff;
        final delay = previous == null
            ? const Duration(seconds: 1)
            : previous * 2;
        const cap = Duration(seconds: 30);
        _fetchBackoff = delay > cap ? cap : delay;
        return;
      }
    }
    _reportFailure('fetch', reply);
  }
}
