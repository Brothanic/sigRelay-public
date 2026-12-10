/* META042 C7b: test-only, read-only WAL image metadata over the pinned PostgreSQL 18 XLogReader (the reader that
 * pg_waldump and recovery use). It runs only on a retained copy of a stopped twin's pg_wal, never on a live server.
 *
 * Arguments: retained pg_wal directory, timeline, segment size, REDO, minimum end (all decimal).
 *
 * The REDO pointer must be the checkpoint's exact record boundary (no search ahead). Records are read like crash
 * recovery reads them: until the reader finds no further valid record. That end is what recovery replayed, so the
 * image set below is exactly the set recovery could apply. XLogReader validates page headers, continuation records,
 * record headers and CRCs before it exposes a decoded record.
 *
 * Completeness (C7b SOL-06, ASTRA-01): a segment that does not exist ends the WAL only beyond the last retained
 * segment; a missing interior segment, a short segment, a directory enumeration error or any other I/O error is fatal.
 * The caller's minimum end (a flushed position observed before the stop) must be reached, unless the reader aborted
 * the record at the end for a piece missing at or after it (reported as missing_contrecord). Where the WAL ends is
 * decided by PostgreSQL itself, not re-implemented here: the same reader applies XLogReaderValidatePageHeader (PG 18.6
 * xlogreader.c:1235; magic 1254, info bits 1269/1311, xlp_pageaddr 1331) and ValidXLogRecordHeader (1138; xl_tot_len
 * 1145, xl_prev 1166/1182) and the continuation checks (760, 773). The caller binds that end to PostgreSQL's recovery
 * with the --continuation mode below after the restart, and cross-checks it with the pinned pg_waldump.
 *
 * --continuation DIR TIMELINE SEGSIZE END LASTREC MISSING: after crash recovery, PostgreSQL resumes writing at its end
 * of WAL with the next record's xl_prev pointing at the last replayed record (xlog.c:6059-6060; EndOfLog 5896, or the
 * missing page 6050 when a continuation was missing). This mode reads the restarted twin's first record at END (after
 * the page header if END is page-aligned) and requires it to start there with xl_prev == LASTREC and to be this
 * recovery's own end-of-recovery checkpoint (a shutdown checkpoint whose REDO is itself, xlog.c 6359, 7255), so it was
 * written by the recovery rather than replayed by it: recovery replayed exactly the records the capture decoded. (A
 * capture whose last record was aborted for a missing piece (MISSING, nonzero) instead requires recovery's
 * XLOG_OVERWRITE_CONTRECORD for exactly that record at the missing page, xlog.c 6156 and 7482-7531, then the
 * checkpoint.)
 *
 * TWIN-BINDING-RECYCLE: when that missing page lies in a later segment than END, recovery's overwrite record and its
 * end-of-recovery checkpoint (whose REDO is then in the new segment) are written there, and the checkpoint may already
 * have recycled END's segment (xlog.c CreateCheckPoint RemoveOldXlogFiles; wal_keep_size is 0). The mode then does
 * not reread END's segment: it binds directly to the overwrite record at the missing page. It requires that page's
 * header to be the missing page of this timeline with XLP_FIRST_IS_OVERWRITE_CONTRECORD (xlog.c 7519) and no
 * continuation flag, the record to be exactly one XLOG_OVERWRITE_CONTRECORD of the expected length at the first
 * record position with overwritten_lsn = the aborted record (the record starting at END) and xl_prev = LASTREC, and
 * the next record to be linked to it and be the end-of-recovery checkpoint. A segment that is genuinely missing or
 * unreadable still refuses; a stat failure names the phase, the requested segment, the highest scanned segment, the
 * page and errno.
 *
 * Output, JSON lines, metadata only (never tuple or image bytes):
 *   {"image": ...}  every block reference that carries a full-page image: record LSN, relation locator, fork, block,
 *                   apply flag, hole offset and length, raw bimg_info;
 *   {"xid": ...}    the LSN of each record whose XID differs from the previous record's (0 is not reported): the
 *                   harness attributes images to maintenance blocks by their forced XIDs;
 *   {"complete": ...} the last line, with REDO, the end, the record count and the end reason.
 */
#define FRONTEND 1
#include "postgres.h"
#include "access/transam.h"
#include "access/xlog_internal.h"
#include "access/xlogreader.h"
#include "access/rmgr.h"
#include "catalog/pg_control.h"
#include "common/fe_memutils.h"
#include "common/logging.h"
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

typedef struct Capture {
    TimeLineID timeline;
    int segment_size;
    const char *dir;
    XLogSegNo last_segment; /* the highest retained segment of the timeline */
    const char *phase;      /* "capture" or "continuation", named in refusals */
    /* The segment whose absence ended the input (ENOENT above `last_segment`) and its errno, 0 if none: the end of
     * the WAL for a capture, but a continuation that needed a record there names both in its refusal. */
    XLogSegNo absent_segment;
    int absent_errno;
} Capture;

static void segment_path(const Capture *c, XLogSegNo seg, char *path) {
    char name[MAXFNAMELEN];
    XLogFileName(name, c->timeline, seg, c->segment_size);
    if (snprintf(path, MAXPGPATH, "%s/%s", c->dir, name) >= MAXPGPATH)
        pg_fatal("capture path too long");
}

static void open_segment(XLogReaderState *s, XLogSegNo seg, TimeLineID *tli) {
    char path[MAXPGPATH];
    Capture *c = s->private_data;
    if (*tli != c->timeline) pg_fatal("capture timeline changed");
    segment_path(c, seg, path);
    s->seg.ws_file = open(path, O_RDONLY | PG_BINARY, 0);
    if (s->seg.ws_file < 0) {
        int err = errno;
        char name[MAXFNAMELEN];
        XLogFileName(name, c->timeline, seg, c->segment_size);
        pg_fatal("capture segment unavailable: phase %s, segment %s, errno %d (%s)", c->phase, name, err,
                 strerror(err));
    }
}

static void close_segment(XLogReaderState *s) {
    close(s->seg.ws_file);
    s->seg.ws_file = -1;
}

/* A whole page from the retained segment; a segment that does not exist is the end of the WAL (as in recovery). */
static int read_page(XLogReaderState *s, XLogRecPtr page, int required, XLogRecPtr record, char *buffer) {
    Capture *c = s->private_data;
    char path[MAXPGPATH];
    struct stat st;
    XLogSegNo seg;
    WALReadError error;
    (void) record;
    if (required > XLOG_BLCKSZ) return -1;
    XLByteToSeg(page, seg, c->segment_size);
    segment_path(c, seg, path);
    if (stat(path, &st) != 0) {
        int err = errno;
        char name[MAXFNAMELEN], last[MAXFNAMELEN];
        /* Only a segment beyond the last retained one is the end of the WAL. */
        if (err == ENOENT && seg > c->last_segment) {
            c->absent_segment = seg;
            c->absent_errno = err;
            return -1;
        }
        /* Metadata only: the phase, file names, an LSN and errno (TWIN-BINDING-RECYCLE). */
        XLogFileName(name, c->timeline, seg, c->segment_size);
        XLogFileName(last, c->timeline, c->last_segment, c->segment_size);
        pg_fatal("capture segment missing inside the retained range or unreadable: phase %s, segment %s, "
                 "highest scanned %s, page %X/%08X, errno %d (%s)",
                 c->phase, name, last, LSN_FORMAT_ARGS(page), err, strerror(err));
    }
    if (st.st_size != c->segment_size) pg_fatal("capture segment size: phase %s, page %X/%08X", c->phase,
                                                LSN_FORMAT_ARGS(page));
    if (!WALRead(s, buffer, page, XLOG_BLCKSZ, c->timeline, &error))
        pg_fatal("capture WAL read failed: phase %s, page %X/%08X", c->phase, LSN_FORMAT_ARGS(page));
    return XLOG_BLCKSZ;
}

/* The highest segment number of `timeline` in the retained directory (0 if none). */
static XLogSegNo scan_segments(const Capture *c) {
    DIR *d = opendir(c->dir);
    struct dirent *e;
    XLogSegNo last = 0;
    if (!d) pg_fatal("capture directory unreadable");
    for (;;) {
        TimeLineID tli;
        errno = 0;
        e = readdir(d);
        if (e == NULL) {
            if (errno) pg_fatal("capture directory enumeration failed");
            break;
        }
        XLogSegNo seg;
        if (!IsXLogFileName(e->d_name)) continue;
        XLogFromFileName(e->d_name, &tli, &seg, c->segment_size);
        if (tli == c->timeline && seg > last) last = seg;
    }
    closedir(d);
    return last;
}

static unsigned long long number(const char *text) {
    char *end = NULL;
    unsigned long long v;
    errno = 0;
    v = strtoull(text, &end, 10);
    if (errno || !end || *end || end == text) pg_fatal("capture argument is not a decimal number");
    return v;
}

/* The continuation mode (see the header comment). */
/* Where a record following `end` starts: after the page header when `end` is page-aligned. */
static XLogRecPtr record_start(XLogRecPtr end, int segment_size) {
    if (end % XLOG_BLCKSZ != 0) return end;
    return end + (XLogSegmentOffset(end, segment_size) == 0 ? SizeOfXLogLongPHD : SizeOfXLogShortPHD);
}

/* The end-of-recovery checkpoint (xlog.c 6171/6359 RequestCheckpoint(CHECKPOINT_END_OF_RECOVERY)): a shutdown
 * checkpoint (6947, 7255) whose REDO is its own position (7046-7060) on this timeline. */
static void require_end_of_recovery_checkpoint(XLogReaderState *s, TimeLineID timeline) {
    CheckPoint checkpoint;
    if (XLogRecGetRmid(s) != RM_XLOG_ID || (XLogRecGetInfo(s) & ~XLR_INFO_MASK) != XLOG_CHECKPOINT_SHUTDOWN ||
        XLogRecGetDataLen(s) != sizeof(CheckPoint))
        pg_fatal("continuation: the first record at the decoded end is not recovery's end-of-recovery checkpoint");
    memcpy(&checkpoint, XLogRecGetData(s), sizeof(CheckPoint));
    if (checkpoint.redo != s->ReadRecPtr || checkpoint.ThisTimeLineID != timeline)
        pg_fatal("continuation: the checkpoint at the decoded end is not this recovery's");
}

/* The page header of `page` as stored in the restarted twin's segment (read independently of the reader's buffer). */
static XLogLongPageHeaderData stored_page_header(const Capture *c, XLogRecPtr page) {
    char path[MAXPGPATH];
    XLogLongPageHeaderData header;
    XLogSegNo seg;
    int fd;
    ssize_t n;
    XLByteToSeg(page, seg, c->segment_size);
    segment_path(c, seg, path);
    memset(&header, 0, sizeof(header));
    fd = open(path, O_RDONLY | PG_BINARY, 0);
    if (fd < 0) {
        int err = errno;
        char name[MAXFNAMELEN];
        XLogFileName(name, c->timeline, seg, c->segment_size);
        pg_fatal("continuation: the missing page's segment %s is unreadable: errno %d (%s)", name, err,
                 strerror(err));
    }
    n = pread(fd, &header, sizeof(header), (off_t) XLogSegmentOffset(page, c->segment_size));
    close(fd);
    if (n != (ssize_t) sizeof(header)) pg_fatal("continuation: the missing page's header is unreadable");
    return header;
}

/* A continuation that found no record: refuses naming the absent segment and its errno when the input ended there
 * (TWIN-BINDING-RECYCLE review: a required recovery segment that is missing keeps its file name and errno). */
static void refuse_no_record(const Capture *c, const char *what) {
    char name[MAXFNAMELEN], last[MAXFNAMELEN];
    if (!c->absent_errno) pg_fatal("continuation: %s", what);
    XLogFileName(name, c->timeline, c->absent_segment, c->segment_size);
    XLogFileName(last, c->timeline, c->last_segment, c->segment_size);
    pg_fatal("continuation: %s: segment %s missing above the highest scanned %s, errno %d (%s)", what, name, last,
             c->absent_errno, strerror(c->absent_errno));
}

/* TWIN-BINDING-RECYCLE (see the header comment): the restarted twin's first record when the capture's aborted record
 * continued into a later segment. Reading starts at the missing page itself (the reader skips its header and refuses
 * a continuation flag there, xlogreader.c 604-623), never in the aborted record's own segment. Returns the overwrite
 * record's position; the reader is left on it. */
static XLogRecPtr bind_overwrite_page(XLogReaderState *s, const Capture *c, XLogRecPtr missing, XLogRecPtr expected,
                                      XLogRecPtr lastrec) {
    XLogLongPageHeaderData header;
    xl_overwrite_contrecord xlrec;
    XLogRecord *r;
    char *error = NULL;
    XLogBeginRead(s, missing);
    r = XLogReadRecord(s, &error);
    if (!r) refuse_no_record(c, "no valid record at the capture's missing page");
    header = stored_page_header(c, missing);
    if (header.std.xlp_magic != XLOG_PAGE_MAGIC || header.std.xlp_pageaddr != missing ||
        header.std.xlp_tli != c->timeline || !(header.std.xlp_info & XLP_FIRST_IS_OVERWRITE_CONTRECORD) ||
        (header.std.xlp_info & XLP_FIRST_IS_CONTRECORD))
        pg_fatal("continuation: the missing page is not recovery's overwrite page on this timeline");
    if (s->ReadRecPtr != record_start(missing, c->segment_size) || XLogRecGetRmid(s) != RM_XLOG_ID ||
        (XLogRecGetInfo(s) & ~XLR_INFO_MASK) != XLOG_OVERWRITE_CONTRECORD ||
        XLogRecGetDataLen(s) != sizeof(xl_overwrite_contrecord) || XLogRecHasAnyBlockRefs(s) ||
        XLogRecGetTotalLen(s) != SizeOfXLogRecord + SizeOfXLogRecordDataHeaderShort + sizeof(xl_overwrite_contrecord))
        pg_fatal("continuation: recovery did not overwrite the capture's aborted record at its missing page");
    memcpy(&xlrec, XLogRecGetData(s), sizeof(xlrec));
    if (xlrec.overwritten_lsn != expected) pg_fatal("continuation: recovery overwrote another record");
    if (r->xl_prev != lastrec)
        pg_fatal("continuation: recovery's overwrite record does not link to the capture's last record");
    return s->ReadRecPtr;
}

static int continuation(char **argv) {
    Capture c;
    XLogRecPtr end, lastrec, missing, expected, read_from, overwrite = InvalidXLogRecPtr;
    XLogSegNo end_segment, missing_segment;
    XLogReaderState *s;
    XLogRecord *r;
    xl_overwrite_contrecord xlrec;
    char *error = NULL;
    c.dir = argv[0];
    c.phase = "continuation";
    c.absent_segment = 0;
    c.absent_errno = 0;
    c.timeline = (TimeLineID) number(argv[1]);
    c.segment_size = (int) number(argv[2]);
    end = (XLogRecPtr) number(argv[3]);
    lastrec = (XLogRecPtr) number(argv[4]);
    missing = (XLogRecPtr) number(argv[5]);
    if (!IsValidWalSegSize(c.segment_size) || !c.timeline || !end || !lastrec || lastrec >= end ||
        (missing && (missing % XLOG_BLCKSZ != 0 || missing <= end)))
        pg_fatal("invalid continuation bounds");
    c.last_segment = scan_segments(&c);
    expected = record_start(end, c.segment_size);
    s = XLogReaderAllocate(c.segment_size, c.dir,
                           XL_ROUTINE(.page_read = read_page, .segment_open = open_segment,
                                      .segment_close = close_segment),
                           &c);
    if (!s) pg_fatal("continuation allocation failed");
    XLByteToSeg(end, end_segment, c.segment_size);
    XLByteToSeg(missing, missing_segment, c.segment_size);
    if (missing && missing_segment != end_segment) {
        /* TWIN-BINDING-RECYCLE: END's segment may already be recycled; bind at the missing page directly. */
        read_from = missing;
        overwrite = bind_overwrite_page(s, &c, missing, expected, lastrec);
    } else {
        read_from = end;
        XLogBeginRead(s, end);
        r = XLogReadRecord(s, &error);
        if (!r) refuse_no_record(&c, "no valid record at the decoded end");
        if (missing) {
            /* The capture's last piece was never flushed: recovery overwrote the aborted record (xlog.c 6156,
             * 7482-7531) with XLOG_OVERWRITE_CONTRECORD as the first record of the missing page, xl_prev = its last
             * replayed record; the reader follows XLP_FIRST_IS_OVERWRITE_CONTRECORD to it (xlogreader.c 749-752). */
            if (s->overwrittenRecPtr != expected || s->ReadRecPtr != record_start(missing, c.segment_size) ||
                XLogRecGetRmid(s) != RM_XLOG_ID ||
                (XLogRecGetInfo(s) & ~XLR_INFO_MASK) != XLOG_OVERWRITE_CONTRECORD ||
                XLogRecGetDataLen(s) != sizeof(xl_overwrite_contrecord))
                pg_fatal("continuation: recovery did not overwrite the capture's aborted record at its missing page");
            memcpy(&xlrec, XLogRecGetData(s), sizeof(xlrec));
            if (xlrec.overwritten_lsn != expected || r->xl_prev != lastrec)
                pg_fatal("continuation: recovery overwrote another record");
            overwrite = s->ReadRecPtr;
        } else {
            if (s->ReadRecPtr != expected) pg_fatal("continuation: the first record after recovery is elsewhere");
            if (r->xl_prev != lastrec) pg_fatal("continuation: recovery's last record is not the capture's");
        }
    }
    if (overwrite != InvalidXLogRecPtr) {
        /* The record immediately after the overwrite record, linked to it. */
        r = XLogReadRecord(s, &error);
        if (!r) refuse_no_record(&c, "no end-of-recovery checkpoint after the overwrite record");
        if (r->xl_prev != overwrite)
            pg_fatal("continuation: no end-of-recovery checkpoint after the overwrite record");
    }
    /* Written by this recovery, not replayed by it: any record that merely existed at the decoded end before the
     * crash (a copy that ended early) fails here. */
    require_end_of_recovery_checkpoint(s, c.timeline);
    printf("{\"continuation\":true,\"at\":%llu,\"prev\":%llu,\"overwrite\":%llu,\"read_from\":%llu,"
           "\"end_of_recovery_checkpoint\":true}\n",
           (unsigned long long) s->ReadRecPtr, (unsigned long long) r->xl_prev, (unsigned long long) overwrite,
           (unsigned long long) read_from);
    XLogReaderFree(s);
    return 0;
}

int main(int argc, char **argv) {
    Capture c;
    XLogRecPtr redo, minimum, last, missing = InvalidXLogRecPtr;
    XLogReaderState *s;
    XLogRecord *r;
    TransactionId previous = InvalidTransactionId;
    char *error = NULL;
    unsigned long long records = 0, images = 0;
    XLogRecPtr last_record = InvalidXLogRecPtr;
    pg_logging_init(argv[0]);
    if (argc == 8 && strcmp(argv[1], "--continuation") == 0) return continuation(argv + 2);
    if (argc != 6) pg_fatal("expected directory, timeline, segment size, REDO and minimum end");
    c.dir = argv[1];
    c.phase = "capture";
    c.absent_segment = 0;
    c.absent_errno = 0;
    c.timeline = (TimeLineID) number(argv[2]);
    c.segment_size = (int) number(argv[3]);
    redo = (XLogRecPtr) number(argv[4]);
    minimum = (XLogRecPtr) number(argv[5]);
    if (!IsValidWalSegSize(c.segment_size) || !c.timeline || !redo || redo > minimum)
        pg_fatal("invalid capture bounds");
    c.last_segment = scan_segments(&c);
    s = XLogReaderAllocate(c.segment_size, c.dir,
                           XL_ROUTINE(.page_read = read_page, .segment_open = open_segment,
                                      .segment_close = close_segment),
                           &c);
    if (!s) pg_fatal("capture allocation failed");
    XLogBeginRead(s, redo);
    last = redo;
    for (;;) {
        r = XLogReadRecord(s, &error);
        if (!r) break;
        if (s->ReadRecPtr < last || s->EndRecPtr <= s->ReadRecPtr) pg_fatal("capture record order");
        if (records == 0 && s->ReadRecPtr != redo) pg_fatal("capture did not start at REDO");
        if (XLogRecGetXid(s) != InvalidTransactionId && XLogRecGetXid(s) != previous)
            printf("{\"xid\":%u,\"lsn\":%llu}\n", XLogRecGetXid(s), (unsigned long long) s->ReadRecPtr);
        previous = XLogRecGetXid(s);
        for (int i = 0; i <= XLogRecMaxBlockId(s); ++i) {
            DecodedBkpBlock *b = &s->record->blocks[i];
            if (!b->in_use || !b->has_image) continue;
            ++images;
            printf("{\"image\":true,\"lsn\":%llu,\"tablespace\":%u,\"database\":%u,\"node\":%u,\"fork\":%d,"
                   "\"block\":%u,\"apply\":%s,\"hole_offset\":%u,\"hole_length\":%u,\"bimg_info\":%u}\n",
                   (unsigned long long) s->ReadRecPtr, b->rlocator.spcOid, b->rlocator.dbOid,
                   b->rlocator.relNumber, (int) b->forknum, b->blkno, b->apply_image ? "true" : "false",
                   b->hole_offset, b->hole_length, b->bimg_info);
        }
        ++records;
        last_record = s->ReadRecPtr;
        last = s->EndRecPtr;
    }
    if (records == 0) pg_fatal("capture found no record at REDO");
    /* The WAL writer flushes whole pages, so the flushed position can fall inside a multi-page record whose later
     * piece was never written: the reader aborts exactly that record (abortedRecPtr, missingContrecPtr;
     * xlogreader.c 939-940) and recovery overwrites it (xlog.c 6156). Such an end is admissible only when the aborted
     * record is the one at the end and its missing piece lies at or after the flushed position. */
    if (s->abortedRecPtr == record_start(last, c.segment_size) && s->missingContrecPtr >= minimum)
        missing = s->missingContrecPtr;
    if (last < minimum && !missing) pg_fatal("capture ended before the observed flush position");
    printf("{\"complete\":true,\"redo\":%llu,\"end\":%llu,\"last_record\":%llu,\"records\":%llu,\"images\":%llu,"
           "\"missing_contrecord\":%llu,\"end_reason\":\"%s\"}\n",
           (unsigned long long) redo, (unsigned long long) last, (unsigned long long) last_record, records, images,
           (unsigned long long) missing, error ? "invalid_or_zero_record" : "no_further_segment");
    XLogReaderFree(s);
    return 0;
}
