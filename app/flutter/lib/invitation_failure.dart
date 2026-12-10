import 'package:flutter/material.dart';
import 'bridge.dart';

// The invitation send flow is not wired yet. Consume only the native verdict;
// Dart never evaluates capability bytes or clock tolerance (V2-REQ-002).
class InvitationFailure extends StatelessWidget {
  const InvitationFailure({super.key, required this.event});
  final NativeEvent event;
  @override
  Widget build(BuildContext context) {
    if (!event.invitationUnusable) return const SizedBox.shrink();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const Text(
          'Invitation not found. It may have expired. Ask the person who shared it to send you a new one.',
        ),
        if (event.invitationClockHint)
          const Text(
            "If your phone's date and time are wrong, correct them and try again.",
          ),
      ],
    );
  }
}
