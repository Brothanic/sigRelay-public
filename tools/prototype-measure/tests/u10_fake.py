# Task-owned subprocess fixture; no Android SDK, real adb or real service.
PROGRAM = r'''#!/usr/bin/env python3
import hashlib,json,os,shlex,struct,sys,tempfile,time
from pathlib import Path
name=Path(sys.argv[0]).name
args=sys.argv[1:]
root=Path(os.environ['U10_FAKE_ROOT'])
fault=os.environ.get('U10_FAULT','')
def done(value=b'', code=0):
    sys.stdout.buffer.write(value);sys.stdout.buffer.flush();sys.exit(code)
def read(n):
    b=sys.stdin.buffer.read(n)
    if len(b)!=n:sys.exit(1)
    return b
def blob():return read(struct.unpack('>I',read(4))[0])
if name=='heavy-slot':
    import subprocess
    sys.exit(subprocess.call(args[args.index('--')+1:]))
if name=='cargo':
    if args[0]=='metadata':
        target=root/('relay-target' if 'relay/Cargo.toml' in ' '.join(args) else 'native-target')
        done(json.dumps({'target_directory':str(target)}).encode())
    if fault=='build':sys.exit(1)
    sys.exit(0)
if name=='git':
    done(b'a'*40+b'\n' if 'rev-parse' in args else b'')
if name=='build-flutter':
    if fault=='apk-build':sys.exit(1)
    out=Path(args[args.index('--output')+1]);out.mkdir()
    config=Path(args[args.index('--network-config')+1]).read_bytes()
    apk=b'synthetic frozen APK';(out/'app-profile.apk').write_bytes(apk)
    (out/'apk.json').write_text(json.dumps(dict(source_commit='a'*40,network_profile=True,debuggable=True,sha256=hashlib.sha256(apk).hexdigest(),config_sha256=hashlib.sha256(config).hexdigest())))
    sys.exit(0)
if name=='apkanalyzer':done(b'dev.sigrelay.sigrelay_memory\n')
if name=='session-edge':
    if fault=='edge-before-bound':sys.exit(1)
    import socket
    reservation=socket.socket();reservation.bind(('127.0.0.1',0))
    port=reservation.getsockname()[1]
    (root/'reserved-port').write_text(str(port))
    done_bound=b'garbage\n' if fault=='bound-malformed' else ('BOUND_READY %d\n'%port).encode()
    sys.stdout.buffer.write(done_bound);sys.stdout.buffer.flush()
    for _ in range(4):blob()
    read(6)
    if fault=='edge-before-serving':sys.exit(1)
    sys.stdout.buffer.write(b'SERVING_READY\n');sys.stdout.buffer.flush()
    if fault=='edge-after-serving':sys.exit(1)
    read(5);done(b'STOPPED\n')
if name=='proto-peer':
    if args==['--validate-public']:
        value=blob();done(b'PUBLIC_VALID\n',1 if value.startswith(b'malformed') else 0)
    read(2)
    for _ in range(3):blob()
    public=b'SRNETPUB\0\1'+b'x'*40
    sys.stdout.buffer.write(struct.pack('>I',len(public))+public);sys.stdout.buffer.flush()
    blob();read(6)
    def reply(op):
        values=[0]*57
        if op==3 and polled==1:values[8]=1
        values[8:13]=[values[8],0,0,0,0]
        values[13:16]=[0]*3
        if op==5:
            values[:8]=[23,23,0,20,1000,2000,3000,4000]
            values[8]=32;values[13:16]=[32,32,0];values[16:21]=[20,1,2,3,4]
            values[32]=28;values[37:40]=[27,27,0];values[40:45]=[20,1,2,3,4];values[56]=1
        frame=b'U10R\2'+bytes([op,0 if fault=='peer' and op else 1])+struct.pack('>57Q',*values)
        sys.stdout.buffer.write(frame);sys.stdout.buffer.flush()
    reply(0)
    polled=0
    while True:
        op=read(1)[0]
        if op==0:sys.exit(0)
        if op==3:polled+=1
        reply(op)
        if fault=='peer':sys.exit(1)
if name=='adb':
    p=root/'adb-state';state=json.loads(p.read_text());state['calls'].append(args)
    def save():
        # Close the same-directory temp before atomic publication to readers.
        with tempfile.NamedTemporaryFile(mode='w',dir=p.parent,delete=False) as staged:
            json.dump(state,staged)
        os.replace(staged.name,p)
    def finish(value=b'',code=0):
        save();done(value,0 if len(args)>2 and args[2]=='exec-out' else code)
    if args==['devices','-l']:
        if fault.startswith('cleanup-'):
            state['guards']=state.get('guards',0)+1
            if fault=='cleanup-swap':finish(b'List of devices attached\nreplacement device usb:1-1\n')
            if state['guards']<=5:finish(b'List of devices attached\n')
        finish(b'List of devices attached\n'+(b'' if fault=='device' or (fault=='abstract-loss' and state.get('reverse')) else b'fixture device usb:1-1\n'))
    assert args[:2]==['-s','fixture'];a=args[2:]
    if a[0]=='shell':a=[a[0],*shlex.split(' '.join(a[1:]))]
    pkg='dev.sigrelay.sigrelay_memory'
    if a in (['shell','false'], ['exec-out','false']):finish(b'',1)
    if a[:4]==['shell','pm','list','packages']:
        value=b'' if fault=='empty-packages' else b'package:android\n'
        if state.get('installed') or fault=='package-exists':value+=('package:'+pkg+'\n').encode()
        finish(value)
    if a[:3]==['shell','settings','get']:
        finish(b'1\n' if fault=='verifier-on' else b'null\n' if fault=='verifier-default' else b'bad\n' if fault=='verifier-bad' else b'0\n')
    if a[:4]==['shell','dumpsys','activity','activities']:
        assert a[4:]==['|','grep','-E','^[[:space:]]*(topResumedActivity|mResumedActivity|ResumedActivity)[[:space:]]*[:=]']
        if fault in ('oem-update','oem-update-stuck') and (fault=='oem-update-stuck' or state.get('starts',0)==1):finish(b'topResumedActivity=ActivityRecord{abc u0 com.android.systemui/com.android.wm.shell.packageupdate.PackageUpdateActivity t1}\n')
        if fault=='not-resumed':finish(b'topResumedActivity=ActivityRecord{abc u0 com.android.launcher/.Home t1}\n')
        finish(b'topResumedActivity=ActivityRecord{abc u0 com.android.vending/.PackageVerificationActivity t1}\n' if fault in ('verification-prompt','verification-prompt-idle') and state.get('replacing') else b'topResumedActivity=ActivityRecord{abc u0 dev.sigrelay.sigrelay_memory/.MainActivity t1}\n')
    if a==['shell','ip','-o','addr','show']:
        if fault=='network-unavailable':finish(b'',1)
        value=b'1: lo inet 127.0.0.1/8 scope host lo\n1: lo inet6 ::1/128 scope host\n'
        if fault in ('wlan','wlan-vpn'):value+=b'2: wlan0 inet 192.0.2.1/24 scope global wlan0\n'
        if fault in ('vpn','wlan-vpn'):value+=b'3: tun0 inet6 fd00::1/64 scope global\n'
        if fault=='cellular':value+=b'4: rmnet_data0 inet 198.51.100.1/30 scope global\n'
        finish(value)
    if a==['shell','ip','-o','link','show']:
        if fault!='link-available':finish(b'request send failed: Permission denied\n',1)
        value=b'1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 state UNKNOWN\n2: wlan0: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 state UP\n4: rmnet_data0: <UP,LOWER_UP> mtu 1500 state UNKNOWN\n'
        if fault in ('vpn','wlan-vpn'):value+=b'3: tun0: <POINTOPOINT,UP,LOWER_UP> mtu 1500 state UNKNOWN\n'
        finish(value)
    if a[:2]==['shell','cat'] and a[-1] in ('/proc/net/tcp','/proc/net/tcp6'):
        if fault=='scope-unavailable':finish(b'',1)
        value=b' sl local_address rem_address st tx_queue rx_queue\n'
        if fault=='profile-debug-listener' and state.get('running') and a[-1].endswith('tcp'):
            debug_port=20000+state['starts']
            state.setdefault('debug_ports',[])
            if debug_port not in state['debug_ports']:state['debug_ports'].append(debug_port)
            value+=('0: 0100007F:%04X 00000000:0000 0A 0:0 00:0 0 10001 0 0\n'%debug_port).encode()
        if a[-1].endswith('tcp6') and state.get('reverse') and (state.get('remote','tcp:').startswith('tcp:') or fault=='abstract-ip'):
            address='00000000000000000000000001000000' if fault=='scope-loopback' else '0'*32
            value+=('0: %s:%04X 00000000000000000000000000000000:0000 0A 0:0 00:0 0 10001 0 0\n'%(address,int((root/'reserved-port').read_text()))).encode()
        finish(value)
    if a==['shell','cat','/proc/net/unix']:
        if fault=='unix-unavailable':finish(b'',1)
        value=b'Num RefCount Protocol Flags Type St Inode Path\n'
        if fault=='large-unix':
            value+=b''.join(('%016x: 2 0 0 0001 03 123 /unrelated/path with spaces %d\n'%(i,i)).encode() for i in range(2000))
        if state.get('squatter'):
            value+=('1: 2 0 00010000 0001 01 123 @'+state['squatter']+'\n').encode()
        if state.get('reverse') and state.get('remote','').startswith('localabstract:'):
            value+=('00000001: 00000002 00000000 00010000 0001 01 123 @'+state['remote'][14:]+'\n').encode()
        finish(value)
    if a[:2]==['shell','getprop']:finish(b'Synthetic\n')
    if a[0]=='install':
        state['replacing']='-r' in a
        save()
        if '-r' in a and state.get('running'):finish(b'app must be stopped',1)
        if '-r' in a and fault in ('reinstall-timeout','verification-prompt','verification-prompt-idle'):
            # Test harness consumes readiness before starting its scaled timers.
            # 30 s is the longest scaled timer: allow 5 s grace, then fail closed.
            parent=int(os.environ.get('U10_FAKE_PARENT_PID',os.getppid()))
            # Test-only override may shorten, but never extend, the 35 s default.
            limit=float(os.environ.get('U10_FAKE_INSTALL_DEADLINE','35'))
            if not 0<limit<=35:sys.exit(74)
            deadline=time.monotonic()+limit
            sys.stdout.buffer.write(b'INSTALL_READY\n');sys.stdout.buffer.flush()
            while os.getppid()==parent and time.monotonic()<deadline:time.sleep(.05)
            sys.exit(73)
        if '-r' in a and fault=='slow-reinstall':time.sleep(1.2)
        state['installed']=True;state['export']=True;finish(b'Success\n',1 if fault=='install' else 0)
    if a[:2]==['shell','am']:
        state['running']=a[2]=='start'
        if state['running']:state['starts']=state.get('starts',0)+1;state['pid_queries']=0
        finish()
    if a[:2]==['shell','pidof']:
        state['pid_queries']=state.get('pid_queries',0)+1
        present=state.get('running') and fault!='never-pid' and (fault!='delayed-pid' or state['pid_queries']>=3)
        finish(b'123\n' if present else b'',0 if present else 1)
    if a[0]=='uninstall':
        if fault in ('uninstall','export-remove'):finish(b'',1)
        if fault=='uninstall-ambiguous':
            state['installed']=False;state['running']=False;finish(b'Failure [DELETE_FAILED_INTERNAL_ERROR]\n',1)
        state['installed']=False;state['running']=False;finish(b'Success\n')
    if a[0] in ('exec-out','shell') and a[1]=='run-as':
        op=a[3]
        if op=='id':
            assert a[4:]==['-u']
            if fault=='uid-unavailable':finish(b'',1)
            finish(b'10001\n')
        if op=='stat':
            assert a[4]=='-c' and a[6]=='no_backup/sigrelay-proto-network-export/session-public.bin'
            assert a[5] in ('%a %s %h %F', "'%a %s %h %F'")
            value=a[5].replace('%a','600').replace('%s','50').replace('%h','1').replace('%F','regular file')+'\n'
            finish(b'stat: no such file\n' if fault=='export-missing' else value.encode(),1 if fault=='export-missing' else 0)
        if op=='cat':finish(b'x'*16385 if fault=='export-oversized' else b'malformed'+b'!'*41 if fault=='export-malformed' else b'SRNETPUB\0\1'+b'x'*40)
        if op=='rm':
            if fault=='export-remove':finish(b'',1)
            if fault!='export-test':state['export']=False
            finish()
        if op=='test':finish(b'',int(state.get('export',False)))
    if a[0]=='reverse':
        address='tcp:'+ (root/'reserved-port').read_text()
        mappings=state.setdefault('mappings',{})
        if a[1]=='--list':
            if fault=='reverse-conflict' and not state.get('remote'):mappings[address]=address
            value=''.join('UsbFfs '+remote+' '+local+'\n' for remote,local in mappings.items())
            if fault=='reverse-duplicate' and state.get('reverse'):value+=value
            finish(value.encode() if value else b'\n')
        if a[1]=='--no-rebind':
            if a[2] in mappings or fault=='abstract-occupied':finish(b'',1)
            state['reverse']=True;state['remote']=a[2];state['local']=a[3]
            mappings[a[2]]='tcp:1' if fault=='reverse-mismatch' else a[3]
            if fault=='reverse-timeout':save();time.sleep(5)
            finish(b'',1 if fault=='reverse-create' else 0)
        if a[1]=='--remove':
            if fault=='reverse-remove':finish(b'',1)
            if a[2] not in mappings:finish(b'',1)
            del mappings[a[2]];state['reverse']=False;finish()
    raise AssertionError(a)
raise AssertionError(name)
'''
