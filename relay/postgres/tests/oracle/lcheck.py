"""Binding raw L facts; visibility hints never waive xmax or CTID rules."""
import struct
from pages import Page, NORMAL, REDIRECT, DEAD


def check_l(images, slot_oids, system_oids, min_later_aligned, facts=None):
    """Raw invariant L, including immutable bootstrap locations and LP layout.

    min_later_aligned is a required bootstrap fact, not inferred from a sample
    that might contain no later rows. Returns facts suitable for the next check.
    """
    if min_later_aligned <= 0 or min_later_aligned % 8 or slot_oids & system_oids:
        raise ValueError('L inputs')
    import hashlib
    violations, ctids, layouts, xmins, residuals = [], {}, {}, {}, []
    for block, data in enumerate(images):
        page = Page(data)
        rows = []
        for item in page.items:
            if item.flags == NORMAL:
                head = page.tuple(item)
                start = item.offset + head['hoff']
                if start + 4 > item.offset + item.length:
                    raise ValueError('missing oid')
                oid, = struct.unpack_from('<I', data, start)
                rows.append((item, head, oid))
        if not any(oid in slot_oids for _, _, oid in rows):
            continue
        layouts[block] = (page.lower, page.upper, page.special, page.version, page.prune, page.raw_lp)
        residuals.append(page.upper - page.lower)
        redirect_targets = set()
        by_number = {item.number: (head, oid) for item, head, oid in rows}
        for item in page.items:
            if item.flags == DEAD:
                violations.append((block, 'dead line pointer'))
            elif item.flags == REDIRECT:
                target = by_number.get(item.offset)
                if target is None or target[1] not in system_oids:
                    violations.append((block, 'non-initdb redirect'))
                else:
                    redirect_targets.add(item.offset)
        if page.prune:
            violations.append((block, 'prune hint'))
        if page.upper - page.lower >= min_later_aligned:
            violations.append((block, 'later tuple fits'))
        for item, head, oid in rows:
            allowed_hot = oid in system_oids and item.number in redirect_targets
            if (oid not in slot_oids | system_oids or not head['live']
                    or (head['mask2'] & 0xc000 and not (allowed_hot and head['mask2'] & 0xc000 == 0x8000))):
                violations.append((block, 'foreign/dead/HOT tuple'))
            if head['xmax'] != 0:
                violations.append((block, 'xmax set'))
            if head['ctid'] != (block, item.number):
                violations.append((block, 'non-self tuple ctid'))
            if oid in slot_oids:
                if oid in ctids:
                    violations.append((block, 'duplicate slot row'))
                ctids[oid] = (block, item.number)
                xmins[oid] = head['xmin']
    if set(ctids) != set(slot_oids):
        violations.append((None, 'missing slot row'))
    # Canonical, field-by-field encoding: excludes only nonbinding LSN/checksum.
    digest = hashlib.sha384()
    for block, layout in sorted(layouts.items()):
        lower, upper, special, version, prune, words = layout
        digest.update(struct.pack('<IHHHHI', block, lower, upper, special, version, prune))
        for word in words:
            digest.update(struct.pack('<I', word))
    current = {'ctids': ctids, 'xmins': xmins, 'layouts': layouts,
               'digest': digest.hexdigest(), 'min_later_aligned': min_later_aligned,
               'max_residual': max(residuals, default=0)}
    if facts is not None and current != facts:
        violations.append((None, 'bootstrap facts changed'))
    return {'ok': not violations, 'violations': violations, 'facts': current}

