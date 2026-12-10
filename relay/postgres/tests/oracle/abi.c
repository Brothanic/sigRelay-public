/* Source-only ABI assertions for the qualified PG18 LP64 decoder.
 * Compile against the pinned server includes when qualifying another platform.
 * Not a server executable and never linked into the adapter.
 */
#include "postgres.h"
#include "catalog/pg_class.h"
#include "catalog/pg_control.h"
#include "catalog/pg_attribute.h"
#include "utils/rel.h"
#include "access/htup.h"
#include "access/htup_details.h"
#include <stddef.h>
#define OFFSET(type, field, value) _Static_assert(offsetof(type, field) == value, #field)
_Static_assert(sizeof(Size) == 8, "LP64 required");
_Static_assert(CLASS_TUPLE_SIZE == 144, "pg_class fixed size");
OFFSET(FormData_pg_class, relpages, 96);
OFFSET(FormData_pg_class, reltuples, 100);
OFFSET(FormData_pg_class, relallvisible, 104);
OFFSET(FormData_pg_class, relallfrozen, 108);
OFFSET(FormData_pg_class, relfrozenxid, 136);
OFFSET(FormData_pg_class, relkind, 119);
OFFSET(FormData_pg_class, relnatts, 120);
OFFSET(ControlFileData, checkPointCopy, 40);
OFFSET(CheckPoint, nextXid, 24);
OFFSET(CheckPoint, nextOid, 32);
OFFSET(CheckPoint, nextMulti, 36);
OFFSET(CheckPoint, nextMultiOffset, 40);
OFFSET(CheckPoint, oldestXid, 44);
OFFSET(CheckPoint, oldestMulti, 52);
/* META042 C5b (C5B-SOL-03): the init file's index tuple is HEAPTUPLESIZE bytes of HeapTupleData, whose t_data
 * process pointer at bytes 16-23 files.parse_init excludes; the payload follows the 24-byte header. */
OFFSET(HeapTupleData, t_len, 0);
OFFSET(HeapTupleData, t_self, 4);
OFFSET(HeapTupleData, t_tableOid, 12);
OFFSET(HeapTupleData, t_data, 16);
_Static_assert(sizeof(HeapTupleData) == 24, "HeapTupleData size");
_Static_assert(HEAPTUPLESIZE == 24, "HEAPTUPLESIZE");
/* The two variable ABI inputs to parse_init are emitted by a qualification
 * caller using sizeof(RelationData) and ATTRIBUTE_FIXED_PART_SIZE.
 */
