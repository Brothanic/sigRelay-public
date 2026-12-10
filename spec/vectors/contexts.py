"""Independent C §Suite framing + v2 §5.4 vectors; only Python stdlib.
No Rust source/output is consumed. All inputs are public synthetic fixtures.
"""
import hashlib
from pathlib import Path
import struct
import sys
ROOT=Path(__file__).resolve().parents[2]
DEST=ROOT/'test-vectors'/'contexts.tsv'
def u16(v):return struct.pack('>H',v)
def u32(v):return struct.pack('>I',v)
def u64(v):return struct.pack('>Q',v)
def frame(f,k,s,b):return b'SRB1'+struct.pack('>4HI',1,f,k,s,len(b))+b
def digest(t,k,s,b):return hashlib.sha384(frame(1,k,s,t[:6]+u16(k)+u32(len(b))+b)).digest()
def vectors():
 rows=[]
 for profile,v in [('V2_DEV_2',3),('V2_DEV_2_PROTO',0x8004)]:
  t=struct.pack('>4H',1,v,0x8003,1)
  env=b'sigrelay-dev-2-proto------------' if v==0x8004 else b'sigrelay-dev-2-main-------------'
  for d in [0x8300,0x8301]:
   h=t+bytes([1])*32+u16(d)+bytes([2])*48+u16(0)+bytes([3])*32+u64(4)+u64(5)+u64(6)+bytes([7])*32+bytes([8])*32+u64(9)+u16(0x8001)+u16(0x8700)
   info=t[:6]+u16(0x8006)+u16(0x8003)+bytes([1])*32+u16(d)+bytes([8])*32+u16(0x8003)+bytes([3])*32+u64(1)+bytes([10])*48
   rows.append((f'message_{d:x}_psk_id',profile,frame(0x8107,0x8107,0x8000,t+bytes([1])*32+u64(4)+u64(5))))
   rows.extend([(f'message_{d:x}_info',profile,frame(3,0x8012,0x8001,info)),(f'message_{d:x}_aad',profile,frame(4,0x8105,0x8000,t[:6]+u16(0x8006)+digest(t,0x8105,0x8000,h)))])
  h=t+env+bytes([1])*32+bytes([2])*32+bytes([3])*32+u64(4)+u64(5)
  info=t[:6]+u16(0x800a)+u16(0x8004)+bytes([1])*32+u16(0x8302)+bytes([2])*32+u16(0x8005)+bytes([3])*32+u64(4)+bytes([10])*48
  tbs=t[:6]+u16(0x8000)+u16(0x8414)+u16(0x8004)+bytes([1])*32+u16(0x8302)+u16(0x8507)+bytes([6])*32+u64(7)+bytes([8])*48
  rows.extend([('login_info',profile,frame(3,0x811e,0x8000,info)),('login_aad',profile,frame(4,0x811f,0x8000,t[:6]+u16(0x800a)+digest(t,0x811f,0x8000,h))),('login_tbs',profile,frame(2,0x8113,0x8000,tbs)),('rotation_tbs',profile,frame(2,0x810c,0x8000,tbs[:8]+u16(0x8412)+tbs[10:]))])
  h1=h[:136]+u64(1)+h[144:]
  info1=info[:110]+u64(1)+info[118:]
  rows.extend([('login_gen1_info',profile,frame(3,0x811e,0x8000,info1)),('login_gen1_aad',profile,frame(4,0x811f,0x8000,t[:6]+u16(0x800a)+digest(t,0x811f,0x8000,h1)))])
 return ''.join(f'{n}\t{p}\t{b.hex()}\n' for n,p,b in rows).encode()
if __name__=='__main__':
 expected=vectors()
 if sys.argv[1:]==['--check']:raise SystemExit(0 if DEST.read_bytes()==expected else 1)
 if sys.argv[1:]:raise SystemExit('usage: contexts.py [--check]')
 DEST.write_bytes(expected)
