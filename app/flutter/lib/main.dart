import 'package:flutter/material.dart';
import 'bridge.dart';
import 'session.dart';

void main() => runApp(MemoryApp(session: Session(NativeBridge())));

class MemoryApp extends StatelessWidget {
  const MemoryApp({super.key, required this.session});
  final Session session;
  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'sigRelay development',
    theme: ThemeData(colorSchemeSeed: Colors.indigo, useMaterial3: true),
    home: MemoryScreen(session: session),
  );
}

class MemoryScreen extends StatefulWidget {
  const MemoryScreen({super.key, required this.session});
  final Session session;
  @override
  State<MemoryScreen> createState() => _MemoryScreenState();
}

class _MemoryScreenState extends State<MemoryScreen>
    with WidgetsBindingObserver {
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) widget.session.resume();
    if (state == AppLifecycleState.inactive) widget.session.pausePolling();
    if (state == AppLifecycleState.paused ||
        state == AppLifecycleState.detached ||
        state == AppLifecycleState.hidden) {
      compose.clear();
      widget.session.suspend();
    }
  }

  final compose = TextEditingController(text: 'Synthetic development message');
  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    compose.clear();
    compose.dispose();
    widget.session.dispose();
    super.dispose();
  }

  Future<bool?> _confirmReset(BuildContext context) => showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      title: const Text('Reset local development account?'),
      content: const Text(
        'Deletes encrypted history, pending messages and platform key. This cannot be undone.',
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context, false),
          child: const Text('Cancel'),
        ),
        TextButton(
          onPressed: () => Navigator.pop(context, true),
          child: const Text('Reset'),
        ),
      ],
    ),
  );

  String _pendingCaption(Session session, PendingSend send) {
    if (session.retryInFlight(send.id)) return 'Sending…';
    if (send.expired) {
      return 'Delivery unconfirmed. Retries stopped. Your message may still '
          'arrive. Sending again may create a duplicate.';
    }
    if (send.needsRefresh)
      return 'Stale attempt. A newer key release is needed.';
    if (!session.authenticated) {
      return session.network
          ? 'Admission unknown. Sign in to retry.'
          : 'Admission unknown. Reopen the account to retry.';
    }
    if (send.unconfirmed) return 'Local send result unconfirmed.';
    return switch (send.outcome) {
      4 => 'Relay asked to try again later.',
      5 => 'Relay acceptance unconfirmed.',
      _ => 'Admission unknown.',
    };
  }

  Widget _pendingTile(Session session, PendingSend send) => ListTile(
    key: ValueKey(send.id),
    title: Text(send.text),
    subtitle: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(_pendingCaption(session, send)),
        if (send.expired) ...[
          Wrap(
            spacing: 8,
            children: [
              OutlinedButton(
                onPressed: session.busy || !session.canSendAgain(send.id)
                    ? null
                    : () => session.sendAgain(send.id),
                child: const Text('Send again'),
              ),
              TextButton(
                onPressed: session.busy
                    ? null
                    : () => session.dismissExpired(send.id),
                child: const Text('Dismiss'),
              ),
            ],
          ),
        ] else if (!send.needsRefresh)
          OutlinedButton(
            onPressed: session.canRetryPending(send)
                ? () => session.retrySend(send.id)
                : null,
            child: const Text('Retry same attempt'),
          ),
      ],
    ),
  );

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('sigRelay development')),
    body: SafeArea(
      child: ListenableBuilder(
        listenable: widget.session,
        builder: (context, _) {
          final s = widget.session;
          return ListView(
            padding: const EdgeInsets.all(16),
            children: [
              Text(
                s.network
                    ? 'Development network account. Synthetic registration only; no real enrollment, Genesis, generation-1 binding, grants, background or subscription measurement. TLS and protected storage need device validation. Open after pause, then explicitly Login.'
                    : 'Synthetic reference account only; no security claim. '
                          'Encrypted storage under an Android Keystore key (not yet verified on device). '
                          'Reference relay rows and UI text are memory-only. No TLS login '
                          'or real peer delivery. Open existing state after pause/restart.',
              ),
              const SizedBox(height: 16),
              Text(s.connection),
              if (s.failure.isNotEmpty) Text(s.failure),
              Wrap(
                spacing: 8,
                children: [
                  for (final op in [
                    'open',
                    'create',
                    if (s.network) 'login',
                    if (s.network) 'close',
                    'fetch',
                    'cancel',
                    'reconnect',
                  ])
                    OutlinedButton(
                      onPressed: s.busy && !s.busyFeedbackEnabled
                          ? null
                          : () => s.run(op),
                      child: Text(op == 'login' ? 'Login' : op),
                    ),
                ],
              ),
              TextField(
                controller: compose,
                maxLines: 4,
                decoration: const InputDecoration(labelText: 'Synthetic text'),
              ),
              if (s.manualSendStatus.isNotEmpty) Text(s.manualSendStatus),
              FilledButton(
                onPressed:
                    s.unconfirmedSend || (s.busy && !s.busyFeedbackEnabled)
                    ? null
                    : () async {
                        final text = compose.text;
                        await s.run('send', text);
                      },
                child: const Text('Send synthetic text'),
              ),
              for (final send in s.pendingSends) _pendingTile(s, send),
              TextButton(
                onPressed: s.busy && !s.busyFeedbackEnabled
                    ? null
                    : () async {
                        if (s.busy) {
                          s.reportBusy();
                          return;
                        }
                        final confirmed = await _confirmReset(context);
                        if (confirmed == true) {
                          compose.clear();
                          await s.run('reset');
                        }
                      },
                child: const Text('Reset local account'),
              ),
              if (s.busy) const LinearProgressIndicator(),
              Text(s.admission),
              if (s.gap.isNotEmpty) Text(s.gap),
              if (s.blocked.isNotEmpty) Text(s.blocked),
              const Divider(),
              const Text('Messages'),
              if (s.historyHasMissing)
                TextButton(
                  onPressed: s.busy ? null : () => s.run('resync'),
                  child: const Text('Retry history'),
                ),
              if (s.messages.isEmpty) const Text('No received messages.'),
              for (final text in s.messages) ListTile(title: Text(text)),
            ],
          );
        },
      ),
    ),
  );
}
