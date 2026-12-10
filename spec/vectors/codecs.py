"""Independent SRBE vectors from spec/v2.md §3/4/8/14 and Appendix A.

No Rust source, encoder, or build output is read. Dummy opaque key/signature/
ciphertext bytes are structural fixtures, never crypto-validity evidence.
"""
import hashlib
from pathlib import Path
import struct
import sys

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'test-vectors' / 'codecs'

def u16(n): return struct.pack('>H', n)
def u32(n): return struct.pack('>I', n)
def u64(n): return struct.pack('>Q', n)
def ident(n=1): return bytes([n]) * 32
def dg(n=1): return bytes([n]) * 48
def opt(n=None): return u16(1) if n is None else u16(2) + u64(n)
def byte_string(b): return u32(len(b)) + b
def hsig(): return u16(1) + bytes(64) + u16(2) + bytes(3309)
def hpk(): return u16(1) + bytes([3])*32 + u16(2) + bytes([4])*1952

def prefix(kind, schema, body, frame=None):
    return b'SRB1' + struct.pack('>4HI', 1, kind if frame is None else frame, kind, schema, len(body)) + body

J_MAX = 2**62 - 1  # V2-SCHED-028 item index ceiling
U64_MAX = 2**64 - 1
# Appendix B relay operation selectors used by operation-named fixtures.
OPERATIONS = {'submit':0x9102, 'subscribe':0x9104, 'upload':0x9107}

def kdf_params_valid(purpose, a, b):
    """Stateless index constraints of V2-KDF-002..006, V2-SINK-002 and V2-LC-002."""
    if purpose == 0x9401: return a >= 1 and b == 0  # A_CHAIN_STEP: event k >= 1
    if purpose == 0x9404: return b % 4 in (1,2,3) and b // 4 <= J_MAX  # SEED_RESERVE: 4*j + r
    if purpose == 0x9403: return b <= J_MAX  # (n, j)
    if purpose == 0x9406: return (a, b) != (0, 0) and b <= J_MAX  # SLOT or OFF_SLOT
    if purpose == 0x9405: return a > 0 and b == 0  # SLOT
    if purpose in (0x9407,0x9408): return a > 0 and a % 7 == 0 and b == 0  # rotation SLOT
    if purpose in (0x9400,0x9409,0x940a): return a == 0 and b == 0
    return purpose == 0x9402  # A_DIRECTION: any (kP0, kP1)

def field_mutant(canonical, hash_only, obj, control, offset, value, width=None):
    """One body field of an accepted control changed, in the control's own framing.

    Hash-only cores exist only as ObjectDigestFrame (§3), so their mutants are digest
    frames; a transmitted frame would be refused before the field is read. The
    control, body offset and widths go to field-controls.tsv for the decoder check.
    """
    original=canonical[control]
    kind,schema=struct.unpack('>HH',original[8:12])
    body=original[16:]
    width=len(value) if width is None else width
    assert body[offset:offset+width] != value
    body=body[:offset]+value+body[offset+width:]
    if kind in hash_only:
        return 'REJECT_DIGEST',obj(kind,body,True,schema),control+'_digest',width
    return 'REJECT',prefix(kind,schema,body),control,width

def vectors(profile, version):
    tup = struct.pack('>4H', 1, version, 0x8003, 1)
    env = (b'sigrelay-dev-2-proto------------' if version == 0x8004 else b'sigrelay-dev-2-main-------------')
    rows = []
    canonical = {}
    hash_only = set()
    controls = []
    def obj(kind, body, hashed=False, schema=0x8000):
        if hashed: body = tup[:6] + u16(kind) + u32(len(body)) + body
        return prefix(kind,schema,body,1 if hashed else None)
    def add(name, kind, body, hashed=False, schema=0x8000):
        value=obj(kind,body,schema=schema)
        canonical[name]=value
        if hashed and kind != 0x8029: hash_only.add(kind)
        rows.append((name,profile,'REJECT' if hashed and kind != 0x8029 else 'ACCEPT',value))
        if hashed or kind == 0x8104:
            digest=obj(kind,body,True,schema)
            rows.append((name+'_digest',profile,'ACCEPT_DIGEST',digest))
            rows.append((name+'_digest_as_object',profile,'REJECT',digest))
            rows.append((name+'_object_as_digest',profile,'REJECT_DIGEST',value))
        return value
    def reject(name,value): rows.append((name,profile,'REJECT',value))
    def field(name, control, offset, value, width=None):
        outcome,mutant,control,width=field_mutant(canonical,hash_only,obj,control,offset,value,width)
        rows.append((name,profile,outcome,mutant))
        controls.append((name,profile,control,offset,width,len(value)))
    def header(bucket):
        value=tup+ident(2)+u16(0x8300)+dg(3)+u16(0)+ident(4)+u64(0)+u64(0)+u64(1)+ident(5)+ident(6)+u64(100)+u16(0x8001)+u16(bucket)
        assert len(value)==224
        return value
    def envelope(size,bucket):
        body=header(bucket)+bytes([7])*1120+byte_string(bytes([8])*(size+92))
        full=prefix(0x8106,0x8000,body+bytes(48))
        return full[:-48]+hashlib.sha384(full[:-48]).digest()
    add('message_header',0x8105,header(0x8700),True)
    for size,bucket in [(256,0x8700),(1024,0x8701),(4096,0x8702),(8192,0x8703),(16384,0x8704)]:
        content=tup+u16(0x8000)+ident(5)+u64(1)+u32(size)+u16(bucket)+byte_string(b'x'*size)
        add(f'content_{size}',0x8012,content,schema=0x8001)
        value=envelope(size,bucket)
        rows.append((f'envelope_{size}',profile,'ACCEPT',value)); canonical[f'envelope_{size}']=value
    assert len(canonical['envelope_256'])==1760 and len(canonical['envelope_16384'])==17888
    padded=tup+u16(0x8000)+ident(5)+u64(1)+u32(1)+u16(0x8700)+byte_string(b'x'+bytes(255))
    add('content_padding',0x8012,padded,schema=0x8001)
    reject('content_bad_padding',obj(0x8012,padded[:-1]+b'\x01',schema=0x8001))
    reject('content_wrong_bucket',obj(0x8012,tup+u16(0x8000)+ident(5)+u64(1)+u32(1)+u16(0x8701)+byte_string(b'x'+bytes(1023)),schema=0x8001))
    reject('content_invalid_utf8',obj(0x8012,padded[:60]+b'\xff'+padded[61:],schema=0x8001))
    reject('content_zero_payload_id',obj(0x8012,padded[:10]+bytes(32)+padded[42:],schema=0x8001))
    reject('content_large_ref_gated',obj(0x8012,tup+u16(0x8001)+padded[10:],schema=0x8001))
    reject('content_unknown_schema',obj(0x8012,tup+u16(0xffff)+padded[10:],schema=0x8001))
    reject('content_declared_u32_max',obj(0x8012,padded[:50]+u32(0xffffffff)+padded[54:],schema=0x8001))
    reject('envelope_wrong_slot',obj(0x8106,header(0x8700)[:90]+u16(4)+header(0x8700)[92:]+bytes(1120)+byte_string(bytes(348))+dg()))
    rotation=tup+ident(1)+u64(1)+u64(2)+u64(2)+ident(2)+bytes(1216)+ident(3)+hpk()+u64(100)+u16(1)
    assert len(rotation)==3342
    add('rotation_core',0x810c,rotation,True)
    add('rotation_cert',0x810d,rotation+hsig()+hsig()+dg())
    for offset,value in [(40,u64(0)),(48,u64(3)),(56,u64(0)),(3340,u16(3))]:
        field('field_rotation_'+str(offset),'rotation_core',offset,value)
    status_vectors(tup,env,obj,add,reject,field)
    binding_invitation_vectors(tup,env,profile,obj,add,reject,rows,field)
    add('psk_id',0x8107,tup+ident()+u64(0)+u64(0))
    login_vectors(tup,env,obj,add,reject)
    kdf_vectors(tup,add)
    add('ref',0x8122,tup+u16(0x9600)+ident())
    add('submit_admitted',0x8123,tup+u16(0x9201)+opt(1)+opt(1)+opt())
    add('submit_stale',0x8123,tup+u16(0x9202)+opt()+opt()+opt(1))
    add('fetch',0x8124,tup+ident()+u64(0)+u16(64)+u32(60000))
    reject('fetch_65',obj(0x8124,tup+ident()+u64(0)+u16(65)+u32(60000)))
    reject('fetch_wait_over',obj(0x8124,tup+ident()+u64(0)+u16(64)+u32(60001)))
    add('page_header',0x8125,tup+ident()+u64(1)+u16(1)+u16(1))
    add('sequenced_entry',0x8126,tup+u64(1)+opt(1)+u64(2))
    zero=obj(0x8126,tup+u64(1)+opt(0)+u64(2))
    rows.append(('sequenced_entry_present_zero',profile,'ACCEPT',zero))
    for mode in (0x9700,0x9701,0x9702):
        for present in (False,True):
            body=tup+ident()+u64(0)+u64(1)+u16(1)+dg()+u16(mode)+opt(2 if present else None)
            value=obj(0x8127,body)
            name=f'upload_{mode:x}_{"present" if present else "absent"}'
            if present == (mode==0x9702): add(name,0x8127,body)
            else: reject(name,value)
    reject('upload_revision_overflow',obj(0x8127,tup+ident()+u64(2**64-1)+u64(0)+u16(0)))
    add('upload_result',0x8128,tup+u16(0x9200)+u64(1))
    # H=1 and cursor=1 leave no retained entries above the cursor (V2-RECV-025).
    add('high_water',0x8129,tup+ident()+u64(2)+u64(1)*3+u64(0))
    add('cursor',0x812a,tup+ident()+u64(0)+u64(0))
    add('settings',0x812b,tup+u16(30))
    add('sink_flag',0x812c,tup+ident()+u16(0x9710))
    add('route_assignment',0x812d,tup+ident(1)+ident(2))
    seed=tup+ident(1)+ident(2)
    add('prelude_seed',0x8002,seed,True)
    add('prelude',0x800b,seed+dg(3)+dg(4),True)
    instance=tup+ident()+u16(0x8100)+ident(2)+dg(3)+u16(0x8101)+ident(4)+dg(5)+dg(6)+dg(7)
    add('bootstrap_instance',0x800c,instance,True)
    reject('bootstrap_role_order',obj(0x800c,tup+ident()+u16(0x8100)+ident(4)+dg(5)+u16(0x8101)+ident(2)+dg(3)+dg(6)+dg(7)))
    add('reply_public_key',0x8027,tup+ident()+ident(2)+u64(1)+bytes(1216)+ident(3),True)
    add('public_xwing',0x8029,tup+u16(0x8a00)+ident()+u64(1)+byte_string(bytes(1216)),True)
    add('public_hybrid',0x8029,tup+u16(0x8a01)+ident()+u64(1)+byte_string(hpk()),True)
    responder=tup+ident(1)+ident(2)+ident(3)+ident(4)+u64(1)+hpk()+ident(5)+ident(6)+u64(1)+hpk()+u16(0x8101)+ident(7)+u64(1)+bytes(1216)+ident(8)
    assert len(responder)==5482
    add('responder_seed',0x8003,responder,True)
    release=tup+ident()+u16(0x8200)+u16(0x9000)+u64(0)+u64(0)+u64(1)+u16(1)+u64(1)+ident(2)+bytes(1216)+dg(3)+dg(4)+dg(5)+u16(1)*3+ident(6)
    assert len(release)==1508
    add('bootstrap_release_core',0x8100,release,True)
    add('bootstrap_release',0x8101,release+hsig()+dg())
    add('release_marker',0x8104,tup+ident()+u64(1)+u16(0x9010)+u16(0x8200)+dg()+u64(0)+u64(1))
    add('bootstrap_contribution_plaintext',0x811a,tup+ident()+u16(0x8200)+bytes(32))
    add('bootstrap_contribution_header',0x811b,tup+ident()+u16(0x8200)+ident(2)+ident(3),True)
    add('contribution_plaintext',0x8118,tup+ident()+u64(1)+u64(0)+bytes(32))
    add('contribution_header',0x8119,tup+ident()+u16(0x8200)+u64(1)+u64(0)+u64(1)+ident(2)+ident(3),True)
    index_ceiling_vectors(tup,add,field)
    request=tup+env+ident()+u16(0x9102)+u16(2)+byte_string(canonical['ref'])+byte_string(canonical['envelope_256'])
    add('relay_request',0x8120,request)
    response=tup+env+ident()+u16(0x9200)+u16(3)+byte_string(canonical['page_header'])+byte_string(canonical['sequenced_entry'])+byte_string(canonical['envelope_256'])
    add('relay_page',0x8121,response)
    reject('relay_live_stream_op',obj(0x8120,tup+env+ident()+u16(0x9501)+u16(0)))
    reject('relay_count_1025',obj(0x8120,tup+env+ident()+u16(0x9102)+u16(1025)))
    reject('relay_entry_over_cap',obj(0x8120,tup+env+ident()+u16(0x9102)+u16(1)+u32(32769)))
    reject('relay_nested_container',obj(0x8120,tup+env+ident()+u16(0x9102)+u16(1)+byte_string(canonical['relay_request'])))
    operation_vectors(tup,env,canonical,add)
    field_negatives(canonical,tup,env,field,reject)
    subscribe_vectors(tup,env,profile,canonical,obj,reject,controls)
    for name in ('message_header','bootstrap_release_core'):
        digest=obj(int.from_bytes(canonical[name][8:10],'big'),canonical[name][16:],True)
        reject('relay_hash_only_'+name,obj(0x8120,tup+env+ident()+u16(0x9102)+u16(1)+byte_string(digest)))
    for op in range(0x9100,0x9116):
        reject(f'operation_{op:x}_wrong_entry',obj(0x8120,tup+env+ident()+u16(op)+u16(1)+byte_string(canonical['settings'] if op != 0x910c else canonical['fetch'])))
    reject('rejected_page',obj(0x8121,response[:72]+u16(0x9204)+response[74:]))
    reject('unpaired_sequenced',obj(0x8121,tup+env+ident()+u16(0x9200)+u16(1)+byte_string(canonical['sequenced_entry'])))
    for ordinals in [(2,1),(1,1)]:
        h=obj(0x8125,tup+ident()+u64(1)+u16(2)+u16(1))
        pairs=b''.join(byte_string(obj(0x8126,tup+u64(i+1)+opt(o)+u64(2)))+byte_string(canonical['envelope_256']) for i,o in enumerate(ordinals))
        # A9: these pages are structurally valid. Numeric plausibility is a receiver disposition.
        page=obj(0x8121,tup+env+ident()+u16(0x9200)+u16(5)+byte_string(h)+pairs)
        rows.append(('page_ordinal_'+str(ordinals),profile,'ACCEPT',page))
    for name,_,outcome,value in list(rows):
        if outcome != 'ACCEPT_DIGEST': continue
        rows.append((name+'_truncated',profile,'REJECT_DIGEST',value[:-1]))
        rows.append((name+'_trailing',profile,'REJECT_DIGEST',value+b'\0'))
        for label,offset,replacement in [('tuple',16,bytes(6)),('purpose',22,u16(0xffff)),('length',24,u32(0xffffffff))]:
            rows.append((name+'_bad_'+label,profile,'REJECT_DIGEST',value[:offset]+replacement+value[offset+len(replacement):]))
    for name,value in list(canonical.items()):
        reject(name+'_truncated',value[:-1])
        reject(name+'_trailing',value+b'\0')
        reject(name+'_bad_schema',value[:10]+u16(0xffff)+value[12:])
    successor=tup+u16(0x8a01)+ident()+u64(2)+byte_string(hpk())
    rows.append(('public_hybrid_successor_digest',profile,'ACCEPT_DIGEST',obj(0x8029,successor,True)))
    check_operation_names(rows)
    check_field_controls(rows,controls,hash_only)
    return rows,controls

def kdf_vectors(tup,add):
    for purpose in range(0x9400,0x940b):
        out=64 if purpose in (0x9407,0x9408) else 8 if purpose==0x9409 else 32
        # Positive controls use indices their purpose can carry: the first A_CHAIN_STEP
        # event is k = 1 (V2-KDF-003) and a SEED_RESERVE b is 4*j + r, r in 1..3 (V2-KDF-005).
        a,b={
            0x9401:(1,0), 0x9404:(0,1), 0x9405:(1,0), 0x9406:(0,1),
            0x9407:(7,0), 0x9408:(7,0),
        }.get(purpose,(0,0))
        assert kdf_params_valid(purpose,a,b)
        add(f'kdf_{purpose:x}',0x8117,tup+u16(purpose)+ident()+u64(a)+u64(b)+u16(out))

def index_ceiling_vectors(tup,add,field):
    # A.22 index ceiling (V2-SCHED-028): index J_max accepts and J_max + 1 rejects, with the
    # adjacent interval and target_side_slot at the u64 maximum, which they may carry.
    add('contribution_plaintext_index_j_max',0x8118,tup+ident()+u64(U64_MAX)+u64(J_MAX)+bytes(32))
    field('field_contribution_plaintext_index_above_j_max','contribution_plaintext_index_j_max',48,u64(J_MAX+1))
    add('contribution_header_index_j_max',0x8119,tup+ident()+u16(0x8200)+u64(U64_MAX)+u64(J_MAX)+u64(U64_MAX)+ident(2)+ident(3),True)
    field('field_contribution_header_index_above_j_max','contribution_header_index_j_max',50,u64(J_MAX+1))

def subscribe_vectors(tup,env,profile,canonical,obj,reject,controls):
    # SUBSCRIBE expects one Fetch, so a public key entry differs from request_9104 only in
    # the entry. UPLOAD (0x9107) rows wait for an accepted UPLOAD control: its UploadCore and
    # RevisionManifest codecs have not landed, and a row that cannot reach its field is not
    # a field test (WA-ASTRA-03, follow-up WIRE-UPLOAD-VECTORS).
    for name in ('public_xwing','public_hybrid'):
        digest=obj(0x8029,canonical[name][16:],True)
        for entry,suffix in ((canonical[name],''),(digest,'_digest')):
            body=tup+env+ident()+u16(OPERATIONS['subscribe'])+u16(1)+byte_string(entry)
            reject('relay_subscribe_'+name+suffix,prefix(0x8120,0x8000,body))
            fetch=len(canonical['fetch'])+4
            assert canonical['request_9104'][16:]==body[:76]+byte_string(canonical['fetch'])
            controls.append(('relay_subscribe_'+name+suffix,profile,'request_9104',76,fetch,len(entry)+4))

def check_operation_names(rows):
    """Each operation-named RelayRequest carries the Appendix B selector it names."""
    for name,_,_,value in rows:
        if value[8:10] != u16(0x8120): continue
        selector=int.from_bytes(value[88:90],'big')
        parts=name.split('_')
        if parts[0] in ('request','operation') and len(parts[1])==4:
            assert selector==int(parts[1],16), name
        elif parts[0]=='relay' and parts[1] in OPERATIONS:
            assert selector==OPERATIONS[parts[1]], name

def check_field_controls(rows,controls,hash_only):
    """Each recorded mutant keeps its accepted control's framing; hash-only mutants are digests."""
    table={(name,profile):(outcome,value) for name,profile,outcome,value in rows}
    assert len(table)==len(rows)
    recorded={(name,profile) for name,profile,*_ in controls}
    for name,profile,outcome,value in rows:
        if name.startswith('field_') and int.from_bytes(value[8:10],'big') in hash_only:
            assert outcome=='REJECT_DIGEST' and (name,profile) in recorded, name
    for name,profile,control,offset,old,new in controls:
        outcome,value=table[name,profile]
        accepted,original=table[control,profile]
        assert accepted in ('ACCEPT','ACCEPT_DIGEST') and outcome=='REJECT'+accepted[6:], name
        head=28 if accepted=='ACCEPT_DIGEST' else 16
        assert value[:12]==original[:12] and value[16:head-4]==original[16:head-4]
        assert value[12:16]==u32(len(value)-16) and value[head-4:head]==u32(len(value)-head)
        body,base=value[head:],original[head:]
        assert body[:offset]+base[offset:offset+old]+body[offset+new:]==base, name

def login_vectors(tup,env,obj,add,reject):
    # A.14a: the hashed HPKE header retains the share-key selectors.
    fields=tup+env+ident(2)+ident(3)
    selectors=ident(4)+u64(1)
    expires=u64(60000)
    header=fields+selectors+expires
    sealed=bytes([9])*1224
    body=fields+expires+sealed
    add('login_challenge_header',0x811f,header,True)
    value=add('login_challenge',0x8112,body,schema=0x8001)
    assert len(body)==1336 and len(value)==1352
    legacy=header+sealed
    assert len(legacy)==1376
    reject('login_challenge_legacy_layout',obj(0x8112,legacy))
    reject('login_challenge_legacy_schema',obj(0x8112,body))
    reject('login_challenge_legacy_body',obj(0x8112,legacy,schema=0x8001))
    reject('login_challenge_short_body',obj(0x8112,body[:-1],schema=0x8001))
    reject('login_challenge_long_body',obj(0x8112,body+b'\0',schema=0x8001))
    reject('login_wrong_environment',obj(0x8112,tup+bytes(32)+body[40:],schema=0x8001))
    add('login_share',0x811e,tup+ident(3)+bytes([10])*32)
    proof=tup+env+ident(3)+ident(2)+u64(1)+u64(1)+bytes([11])*32+bytes([12])*32
    add('login_proof_core',0x8113,proof,True)
    value=add('login_proof',0x8114,proof+hsig()+dg())
    assert len(value)==3625

def binding_invitation_vectors(tup,env,profile,obj,add,reject,rows,field):
    for genesis in (True,False):
        binding=tup+ident()+u64(1)+dg(2)+dg(3)+ident(4)+u64(1)+dg(5)+ident(6)+u64(1)+dg(7)
        binding+=(u16(1) if genesis else u16(2)+dg(8))+u64(0 if genesis else 1)+ident(9)+dg(10)
        assert len(binding)==(410 if genesis else 458)
        name='binding_genesis' if genesis else 'binding_successor'
        add(name,0x8138,binding,True)
        for off,width in [(8,32),(40,8),(48,48),(96,48),(144,32),(176,8),(184,48),(232,32),(264,8),(272,48)]:
            bad=binding[:off]+bytes(width)+binding[off+width:]
            rows.append((f'{name}_digest_zero_{off}',profile,'REJECT_DIGEST',obj(0x8138,bad,True)))
        for off in (40,176,264):
            bad=binding[:off]+u64(2)+binding[off+8:]
            rows.append((f'{name}_noninitial_{off}',profile,'REJECT_DIGEST',obj(0x8138,bad,True)))
        for off,value in [(0,bytes(8)),(320,u16(3)),(330 if genesis else 378,bytes(32)),(362 if genesis else 410,bytes(48))]:
            bad=binding[:off]+value+binding[off+len(value):]
            rows.append((f'{name}_invalid_{off}',profile,'REJECT_DIGEST',obj(0x8138,bad,True)))
        rev=322 if genesis else 370
        bad=binding[:rev]+u64(1 if genesis else 0)+binding[rev+8:]
        rows.append((name+'_predecessor_revision',profile,'REJECT_DIGEST',obj(0x8138,bad,True)))
    target=ident(1)+ident(2)+u64(1)+bytes(1216)+ident(3)
    cap=env+ident(4)+dg(5)+ident(6)+u64(1)+hpk()+u64(100)+u64(604800100)+u16(0x8600)+ident(7)
    add('request_seal_target',0x8000,target)
    add('invitation_capability',0x8001,cap)
    for off,val in [(64,u64(0)),(64,u64(2)),(1288,bytes(32))]:
        # Named by value: the two index mutants at 64 shared one name before.
        field(f'field_target_{off}_{val.hex()[:16]}','request_seal_target',off,val)
    for off,val in [(0,bytes(32)),(32,bytes(32)),(64,bytes(48)),(112,bytes(32)),(144,u64(2)),(2148,u64(100)),(2148,u64(604800101)),(2156,u16(0x8000)),(2156,u16(0x8601)),(2158,bytes(32))]:
        field(f'field_capability_{off}_{val.hex()[:16]}','invitation_capability',off,val)

def status_vectors(tup,env,obj,add,reject,field):
    for revision in (0,1,3):
        field(f'field_rotation_revision_{revision}','rotation_core',56,u64(revision))
        field(f'field_rotation_cert_revision_{revision}','rotation_cert',56,u64(revision))
    for status in range(0x9200,0x9206):
        if status not in (0x9200,0x9203,0x9204):
            reject(f'container_status_{status:x}',obj(0x8121,tup+env+ident()+u16(status)+u16(0)))
        if status not in (0x9200,0x9205):
            reject(f'field_upload_status_{status:x}',obj(0x8128,tup+u16(status)+u64(1)))
        if status not in (0x9201,0x9202,0x9203,0x9204):
            reject(f'field_submit_status_{status:x}',obj(0x8123,tup+u16(status)+opt()+opt()+opt()))
    add('submit_rejected',0x8123,tup+u16(0x9204)+opt()+opt()+opt())
    add('submit_try_later',0x8123,tup+u16(0x9203)+opt()+opt()+opt())
    add('upload_conflict',0x8128,tup+u16(0x9205)+u64(0))

def operation_vectors(tup,env,canonical,add):
    """A.15/16 supported operation shapes, independent of Rust entry typing."""
    def ref(kind): return prefix(0x8122,0x8000,tup+u16(kind)+ident())
    def container(kind,selector,entries):
        return tup+env+ident()+u16(selector)+u16(len(entries))+b''.join(byte_string(e) for e in entries)
    requests={
        0x9100:[ref(0x9607)], 0x9101:[canonical['login_proof']],
        0x9102:[ref(0x9600),canonical['envelope_256']],
        0x9105:[canonical['cursor']], 0x9106:[ref(0x9601)],
        0x910c:[canonical['settings']], 0x910d:[canonical['sink_flag']],
        0x910e:[ref(0x9605)], 0x9114:[ref(0x9604)],
    }
    page=[canonical['page_header'],canonical['sequenced_entry'],canonical['envelope_256']]
    responses={0x9100:[canonical['login_challenge']], 0x9101:[],
        0x9102:[canonical['submit_admitted']], 0x9105:[],
        0x9106:[canonical['high_water']], 0x910c:[], 0x910d:[],
        0x9114:[canonical['route_assignment']],
        0x910e:[canonical['invitation_capability'],canonical['request_seal_target']]}
    for op in (0x9103,0x9104,0x9109,0x9110,0x9113):
        requests[op]=[canonical['fetch']]
        if op in (0x9103,0x9104):
            responses[op]=page
    for op,entries in sorted(requests.items()):
        add(f'request_{op:x}',0x8120,container(0x8120,op,entries))
    for op,entries in sorted(responses.items()):
        add(f'response_{op:x}',0x8121,container(0x8121,0x9200,entries))
    add('response_submit_stale',0x8121,container(0x8121,0x9200,[canonical['submit_stale']]))
    for status in (0x9203,0x9204):
        add(f'response_failure_{status:x}',0x8121,container(0x8121,status,[]))

def field_negatives(canonical,tup,env,field,reject):
    """Mutations of spec fields, retaining valid SRBE prefixes and body lengths."""
    def change(name,label,offset,value,width=None):
        field('field_'+name+'_'+label,name,offset,value,width)
    registries={
        'message_header':[(40,0x8302),(90,4),(220,0x8000),(222,0x8705)],
        'content_padding':[(8,0xffff),(54,0x8705)],
        'ref':[(8,0x9608)], 'submit_admitted':[(8,0x9206),(10,0),(20,3),(30,0)],
        'fetch':[(48,0),(48,65)], 'page_header':[(48,65),(50,0),(50,3)],
        'sequenced_entry':[(16,0),(16,3)],
        'upload_9700_absent':[(56,129),(106,0x9703),(108,0)],
        'upload_result':[(8,0x9206)], 'settings':[(8,0),(8,2),(8,31)],
        'sink_flag':[(40,0x9712)], 'bootstrap_instance':[(40,0x8102),(122,0x8102)],
        'public_xwing':[(8,0x8a02)], 'public_hybrid':[(54,0),(88,1)],
        'responder_seed':[(144,0),(178,1),(2204,0),(2238,1),(4192,0x8100),(4192,0x8102)],
        'bootstrap_release_core':[(40,0x8202),(42,0x9001)],
        'bootstrap_release':[(1508,0),(1574,1)], 'login_proof':[(184,0),(250,1)],
        'release_marker':[(48,0x9014),(50,0x8202)],
        'bootstrap_contribution_plaintext':[(40,0x8202)],
        'bootstrap_contribution_header':[(40,0x8202)], 'contribution_header':[(40,0x8202)],
        'relay_request':[(72,0x9116)], 'relay_page':[(72,0x9206)],
    }
    for name,fields in registries.items():
        for offset,value in fields: change(name,f'registry_{offset}_{value:x}',offset,u16(value))
    for purpose in range(0x9400,0x940b):
        name=f'kdf_{purpose:x}'
        change(name,'purpose',8,u16(0x940b))
        for wrong in (0,8,32,64,65535):
            if u16(wrong)!=canonical[name][-2:]: change(name,f'out_len_{wrong}',58,u16(wrong))
    for name in ('public_xwing','public_hybrid'):
        change(name,'material_length',50,u32(1215 if name=='public_xwing' else 1987))
    change('content_padding','zero_payload_length',50,u32(0))
    change('upload_9700_absent','revision_not_successor',48,u64(2))
    for offset in (44,52): change('bootstrap_release_core',f'nonzero_index_{offset}',offset,u64(1))
    for offset in (68,1470,1472,1474):
        change('bootstrap_release_core',f'option_present_{offset}',offset,opt(1),2)
        change('bootstrap_release_core',f'option_tag_{offset}',offset,u16(0))
    for status in range(0x9200,0x9206):
        seq=1 if status==0x9201 else None
        ordinal=seq
        marker=1 if status==0x9202 else None
        for i,label in enumerate(('seq','ordinal','marker')):
            options=[seq,ordinal,marker]; options[i]=None if options[i] is not None else 1
            body=tup+u16(status)+b''.join(opt(v) for v in options)
            reject(f'field_submit_{status:x}_{label}_presence',prefix(0x8123,0x8000,body))
    for offset in (12,22): change('submit_admitted',f'zero_sequence_{offset}',offset,u64(0))
    change('sequenced_entry','zero_seq',8,u64(0))
    change('sequenced_entry','ordinal_absent',16,opt(),10)
    for name in ('login_challenge_header','login_challenge','login_proof_core','login_proof','relay_request','relay_page'):
        change(name,'environment',8,bytes(32))
    identity_negatives(change)
    # A.16 pages: every entry remains a complete transmitted object.
    def page(first,sequences):
        h=prefix(0x8125,0x8000,tup+ident()+u64(first)+u16(len(sequences))+u16(1))
        entries=[h]
        for seq in sequences:
            entries.extend([prefix(0x8126,0x8000,tup+u64(seq)+opt(1)+u64(2)),canonical['envelope_256']])
        return prefix(0x8121,0x8000,tup+env+ident()+u16(0x9200)+u16(len(entries))+b''.join(byte_string(e) for e in entries))
    for label,first,sequences in [('first_seq',2,[1]),('seq_repeat',1,[1,1]),('seq_decrease',2,[2,1]),('seq_zero',0,[0])]:
        reject('field_page_'+label,page(first,sequences))

def identity_negatives(change):
    # Offsets are in Appendix A/W bodies, independent of Rust validators.
    fields={
        'message_header':([8,92,148,180],[42],[140],[]),
        'content_padding':([10],[],[],[]), 'psk_id':([8],[],[],[]),
        'login_challenge_header':([40,72,104],[],[136],[]),
        'login_challenge':([40,72],[],[],[]),
        'login_share':([8],[],[],[]), 'login_proof_core':([40,72],[],[104],[]),
        'login_proof':([40,72],[3561],[104],[]), 'ref':([10],[],[],[]),
        'fetch':([8],[],[],[]), 'page_header':([8],[],[],[]),
        'upload_9700_absent':([8],[58],[],[]), 'high_water':([8],[],[],[]),
        'cursor':([8],[],[],[]), 'sink_flag':([8],[],[],[]),
        'route_assignment':([8,40],[],[],[]),
        'prelude_seed':([8,40],[],[],[]), 'prelude':([8,40],[72,120],[],[]),
        'bootstrap_instance':([8,42,124],[74,156,204,252],[],[]),
        'reply_public_key':([8,40,1296],[],[],[72]),
        'public_xwing':([10],[],[42],[]), 'public_hybrid':([10],[],[42],[]),
        'responder_seed':([8,40,72,104,2132,2164,4194,5450],[],[],[136,2196,4226]),
        'bootstrap_release_core':([8,78,1476],[1326,1374,1422],[70],[]),
        'bootstrap_release':([8,78,1476],[1326,1374,1422,4885],[70],[]),
        'release_marker':([8],[52],[40],[]),
        'bootstrap_contribution_plaintext':([8],[],[],[]),
        'bootstrap_contribution_header':([8,42,74],[],[],[]),
        'contribution_plaintext':([8],[],[],[]), 'contribution_header':([8,66,98],[],[],[]),
        'relay_request':([40],[],[],[]), 'relay_page':([40],[],[],[]),
    }
    for purpose in range(0x9400,0x940b): fields[f'kdf_{purpose:x}']=([10],[],[],[])
    for name,(ids,digests,generations,initial) in fields.items():
        for offset in ids: change(name,f'zero_id_{offset}',offset,bytes(32))
        for offset in digests: change(name,f'zero_digest_{offset}',offset,bytes(48))
        for offset in generations+initial: change(name,f'zero_generation_{offset}',offset,u64(0))
        for offset in initial: change(name,f'noninitial_generation_{offset}',offset,u64(2))

def outputs():
    ordinary,ordinary_controls=vectors('V2_DEV_2',3)
    proto,proto_controls=vectors('V2_DEV_2_PROTO',0x8004)
    rows=ordinary+proto
    controls=''.join(f'{name}\t{profile}\t{control}\t{offset}\t{old}\t{new}\n' for name,profile,control,offset,old,new in ordinary_controls+proto_controls).encode()
    data=''.join(f'{name}\t{profile}\t{accept}\t{value.hex()}\n' for name,profile,accept,value in rows).encode()
    manifest=f'generator: spec/vectors/codecs.py\nrows: {len(rows)}\nprofiles: V2_DEV_2, V2_DEV_2_PROTO\nstructural only; opaque crypto fields are synthetic\nResponderContributionCommitmentSeedCore: 5482 = 8+4*32+8+1988+2*32+8+1988+2+32+8+1216+32\nBootstrapReplyPayloadCore: 12141 = 72+48+5482+48+2+32+8+1216+32+32+32+1216+3921\nBootstrapReply plaintext object: 12157 = 16+12141; smallest W bucket: 16384; ciphertext: 16400; W BootstrapReplyEnvelope: 17858 = 16+222+1120+4+16400+48+48 (cap 32768)\nfield-controls.tsv: mutant, profile, accepted control, body offset, control and mutant field widths\n'.encode()
    digests=''.join(f'{name}\t{profile}\t{hashlib.sha384(value).hexdigest()}\n' for name,profile,outcome,value in rows if name in ('binding_genesis_digest','binding_successor_digest')).encode()
    result={'objects.tsv':data,'MANIFEST.txt':manifest,'binding-digests.tsv':digests,'field-controls.tsv':controls}
    result['SHA384SUMS']=''.join(f'{hashlib.sha384(value).hexdigest()}  {name}\n' for name,value in sorted(result.items())).encode()
    return result

def main():
    result=outputs()
    if sys.argv[1:]==['--check']:
        return 0 if all((DEST/name).read_bytes()==value for name,value in result.items()) else 1
    if sys.argv[1:]: raise SystemExit('usage: codecs.py [--check]')
    DEST.mkdir(parents=True,exist_ok=True)
    for name,value in result.items(): (DEST/name).write_bytes(value)
    return 0
if __name__=='__main__': raise SystemExit(main())
