"""Pure comparison over retained snapshots; no registered production run."""
from files import classify_file, file_sets, compare_control, parse_init, relmapper
from pages import BLOCK, masked, mask_live
from crash import classify, CrashState


def compare(a, b, inventory_a, inventory_b, states, *, pg_class_paths=(),
            live_heap_oids=frozenset(), retire_all=False, crash=CrashState(),
            images=(), ranges=(), page_types=None, init_abi=None,
            catalog_oids=frozenset(), canaries=(), gap=None):
    """a/b map every enumerated file to bytes. The C4b binding must capture
    consistent snapshots, full mapped-catalog inventory and raw-L/probe results.
    Equality and crash exceptions remain separate. No result here alone is a
    complete oracle pass (raw L and physical probes are independently binding).
    """
    differences, crash_pages = [], []
    sets_equal = file_sets(a, b, inventory_a, inventory_b, states)
    if not sets_equal:
        differences.append(('file_set_or_inventory',))
    for path in sorted(set(a) & set(b)):
        kind = classify_file(path, inventory_a, states)
        left, right = a[path], b[path]
        if kind == 'outside':
            continue
        if kind == 'pg_filenode.map':
            relmapper(left)
            relmapper(right)
            if left != right:
                differences.append((path, 'relmapper'))
        elif kind == 'pg_control':
            if not compare_control(left, right, None if retire_all else gap):
                differences.append((path, 'control'))
        elif kind == 'pg_internal.init':
            if parse_init(left, init_abi, catalog_oids, canaries) != parse_init(right, init_abi, catalog_oids, canaries):
                differences.append((path, 'init_catalog_fields'))
        elif kind in ('catalog', 'free_slot'):
            if len(left) != len(right) or len(left) % BLOCK:
                differences.append((path, 'length'))
                continue
            import re
            match = re.fullmatch(r'(.+?/\d+)(?:_(fsm|vm|init))?(?:\.(\d+))?', path)
            relation, fork, segment = match[1], match[2] or 'main', int(match[3] or 0)
            for offset in range(0, len(left), BLOCK):
                la, rb = left[offset:offset + BLOCK], right[offset:offset + BLOCK]
                if path in pg_class_paths and fork == 'main' and not retire_all:
                    ma, mb = mask_live(la, live_heap_oids), mask_live(rb, live_heap_oids)
                else:
                    ma, mb = masked(la), masked(rb)
                if ma == mb:
                    continue
                block = segment * 131072 + offset // BLOCK
                evidence = classify(bytes(ma), bytes(mb), (relation, fork, block),
                                    crash, kind == 'catalog', images, ranges,
                                    page_type=(page_types or {}).get(relation))
                if evidence is None:
                    differences.append((path, block))
                else:
                    crash_pages.append(evidence)
    return {'crash': crash, 'logical_equal': not differences and not crash_pages,
            'differences': differences, 'crash_zero_fill': crash_pages,
            'comparison_accepted': not differences}


def verdict(comparison, raw_l_a, raw_l_b, physical_a, physical_b):
    """No crash run passes on a missing/undecodable pre-restart WAL copy,
    even if its sampled pages happened to compare equal.
    """
    return (comparison['comparison_accepted'] and raw_l_a['ok'] and raw_l_b['ok']
            and physical_a['ok'] and physical_b['ok']
            and (not comparison['crash'].both_crashed or comparison['crash'].ready))
