import 'dart:math' as math;

import 'bridge.dart';

/// Requested history indexes and unresolved reads in the app's live window.
class HistoryWindow {
  static const limit = 256;
  static const placeholder = "Couldn't load this message. Tap Retry history.";
  final messages = <String>[];
  final _missing = <int>{};
  int _start = 0;

  int get end => _start + messages.length;
  bool get hasMissing => _missing.isNotEmpty;
  List<int> get missing => _missing.toList()..sort();

  void clear() {
    messages.clear();
    _missing.clear();
    _start = 0;
  }

  void requestLatest(int total) {
    final start = math.max(0, total - limit);
    if (start >= end) {
      clear();
      _start = start;
    } else if (start > _start) {
      messages.removeRange(0, start - _start);
      _missing.removeWhere((index) => index < start);
      _start = start;
    }
    for (var index = end; index < total; index++) {
      messages.add(placeholder);
      _missing.add(index);
    }
  }

  bool accept(NativeEvent row) {
    final index = row.seq - 1;
    if (index < 0 || row.seq > row.ordinal || index > end) return false;
    if (index < _start) return true;
    if (index == end) {
      // Results with a gap first need a requested extent from History.
      requestLatest(row.seq);
    }
    if (_missing.remove(index)) messages[index - _start] = row.text;
    return true;
  }
}
