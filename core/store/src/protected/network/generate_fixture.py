"""Independent public synthetic network envelope v2 fixture, not production crypto."""
from pathlib import Path
import struct,sys
repo=Path(__file__).resolve().parents[5]
sys.path.insert(0,str(repo/'spec/vectors'))
from protected_store import encrypt
u16=lambda v:struct.pack('>H',v)
u32=lambda v:struct.pack('>I',v)
u64=lambda v:struct.pack('>Q',v)
rep=lambda v,n:bytes([v])*n
empty=next(bytes.fromhex(line.split('\t')[1]) for line in (repo/'test-vectors/store-v1.tsv').read_text().splitlines() if line.split('\t')[0]=='V2_DEV_2_PROTO')
profile=empty[10:50]
def snapshot(context,direction):
 return empty[:58]+rep(context,32)+u16(direction)+empty[92:]
def desc(context,direction):
 return rep(context,32)+u16(direction)+rep(6 if context==1 else 16,48)+rep(7 if context==1 else 17,32)+u16(0)
authority=b'SRNETKEY'+u16(1)+profile+u16(0)+u16(0)+rep(10,32)+rep(11,32)+u64(100)
authority+=rep(1,32)+rep(2,64)+rep(3,64)+rep(4,32)+b''.join(rep(v,32) for v in range(5,10))
authority+=desc(1,0x8300)+desc(2,0x8301)+rep(12,32)+rep(13,32)
assert len(authority)==774
plain=b'SRNETBND'+u16(1)+profile+u64(0)
for field in [authority,snapshot(1,0x8300),snapshot(2,0x8301)]:plain+=u32(len(field))+field
wrapped=b'public root handle'
aad=b'SRV2ENC\0'+u16(2)+profile+rep(8,32)+rep(1,32)+u32(len(wrapped))+wrapped+rep(3,24)+u32(len(plain)+16)
blob=aad+encrypt(rep(2,32),rep(3,24),aad,plain)
dest=Path(__file__).with_name('v1.hex')
if sys.argv[1:]==['--check']:
 assert dest.read_text()==blob.hex()+'\n'
 print('independent fixture matches')
elif not sys.argv[1:]:
 dest.write_text(blob.hex()+'\n'); print('fixture created')
else:raise SystemExit('usage: generate-fixture.py [--check]')
