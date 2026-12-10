import base64
from pathlib import Path
import secrets
import sys
import tempfile
import unittest
from unittest import mock
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import scanner
from scanner import Artifact, Inventory, CATEGORIES, scan, patterns, residual_gate


class ScannerTests(unittest.TestCase):
    def inventory(self, root, **changes):
        args=dict(adapter='reference',artifacts=(Artifact('data',root),),
                  not_applicable=frozenset(CATEGORIES-{'data'}),codecs_known=True,
                  associations_checked=True,protection_checked=True)
        args.update(changes)
        return Inventory(**args)

    def test_encodings_and_binary_serialization_with_positive_controls(self):
        token=secrets.token_bytes(48)
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder)
            values=list(patterns(token).values())
            values += [b'\\x'+token.hex().encode(),len(token).to_bytes(4,'little')+token]
            values += [base64.b64encode(b'x'*phase+token+b'end') for phase in range(3)]
            for n,data in enumerate(values):
                (root/'sample').write_bytes(data)
                result=scan(self.inventory(root),{'login':token},'positive')
                self.assertTrue(bool(result['hits']),'encoded control not detected')
                self.assertEqual(result['outcome'],'DETECTED')
            (root/'sample').write_bytes(b'gone')
            final=scan(self.inventory(root),{'login':token},'post-expiry')
            self.assertEqual(residual_gate(result,final,['login']),'PASS')
            self.assertTrue(token.hex() not in str(result),'scanner exposed canary')
            self.assertNotIn(folder,str(result))

    def test_whole_artifact_inventory_public_and_forbidden_not_excluded(self):
        public, forbidden=secrets.token_bytes(32),secrets.token_bytes(32)
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder)
            artifacts=[]
            for category in CATEGORIES-{'swap'}:
                d=root/category;d.mkdir();(d/'state').write_bytes(forbidden+public)
                artifacts.append(Artifact(category,d))
            inv=self.inventory(root,adapter='postgres',artifacts=tuple(artifacts),not_applicable=frozenset({'swap'}))
            r=scan(inv,{'login':forbidden,'public-control':public},'post-admission')
            self.assertEqual({h['category'] for h in r['hits']},CATEGORIES-{'swap'})
            self.assertEqual(r['outcome'],'DETECTED')
            for a in artifacts:
                (a.root/'state').write_bytes(public)
            r=scan(inv,{'login':forbidden,'public-control':public},'post-expiry')
            self.assertEqual(r['outcome'],'CLEAR')
            self.assertFalse(r['qualification'])

    def test_wal_page_header_split_and_noninitial_long_header(self):
        token=secrets.token_bytes(48)
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder); wal=root/'pg_wal';wal.mkdir()
            pages=[bytearray(8192),bytearray(8192)]
            pages[1][2:4]=(2).to_bytes(2,'little')
            pages[0][-24:]=token[:24];pages[1][40:64]=token[24:]
            (wal/('0'*24)).write_bytes(b''.join(pages))
            inv=self.inventory(root,adapter='postgres',not_applicable=frozenset(CATEGORIES-{'data','history','logs'}),
                               artifacts=(Artifact('data',root),Artifact('history',root/'missing'),Artifact('logs',root/'missing2')))
            r=scan(inv,{'expired':token},'positive')
            self.assertTrue(any(h['view']=='wal-deframed' and h['encoding']=='raw' for h in r['hits']))
            self.assertEqual(r['outcome'],'INCONCLUSIVE')  # deliberately missing mandatory roots

    def test_gaps_caps_symlinks_forbidden_and_missing_controls_fail_closed(self):
        token=secrets.token_bytes(32)
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder);(root/'a').write_bytes(b'clear')
            inv=self.inventory(root)
            r=scan(inv,{'login':token},'positive')
            self.assertEqual(residual_gate(r,scan(inv,{'login':token},'post-expiry'),['login']),'INCONCLUSIVE')
            for kw in ({'codecs_known':False},{'associations_checked':False},{'protection_checked':False},
                       {'not_applicable':frozenset()}, {'artifacts':(Artifact('data',root/'missing'),)}):
                self.assertEqual(scan(self.inventory(root,**kw),{'login':token},'post-expiry')['outcome'],'INCONCLUSIVE')
            self.assertEqual(scan(inv,{'login':token},'post-expiry',cap=1)['outcome'],'INCONCLUSIVE')
            (root/'link').symlink_to(root/'a')
            self.assertEqual(scan(inv,{'login':token},'post-expiry')['outcome'],'INCONCLUSIVE')
            (root/'link').unlink();(root/'.env.secret').write_bytes(token)
            r=scan(inv,{'login':token},'post-expiry')
            self.assertEqual(r['outcome'],'INCONCLUSIVE')
            self.assertEqual(r['hits'],[])  # file was never read

    def test_default_temp_aliases_and_escape_refusal(self):
        token = secrets.token_bytes(48)
        with tempfile.TemporaryDirectory() as folder, tempfile.TemporaryDirectory() as other:
            root = Path(folder)
            (root/'state').write_bytes(token)
            for alias in (root,root.resolve()):
                self.assertEqual(scan(self.inventory(alias),{'login':token},'positive')['outcome'],'DETECTED')
            (root/'outside').symlink_to(other,target_is_directory=True)
            with mock.patch.object(scanner,'_read',side_effect=AssertionError('must reject before reads')):
                self.assertEqual(scan(self.inventory(root),{'login':token},'positive')['outcome'],'INCONCLUSIVE')
            (root/'outside').unlink()
            for name in ('private','memory','credentials','.ssh'):
                (root/name).mkdir()
                self.assertEqual(scan(self.inventory(root),{'login':token},'positive')['outcome'],'INCONCLUSIVE')
                (root/name).rmdir()

    def test_directory_swapped_to_outside_symlink_before_read(self):
        token = secrets.token_bytes(48)
        with tempfile.TemporaryDirectory() as folder, tempfile.TemporaryDirectory() as other:
            root = Path(folder); sub = root/'sub'; sub.mkdir()
            (sub/'state').write_bytes(b'clear')
            (Path(other)/'state').write_bytes(token)
            original = scanner._read
            def swap(fd,path,cap):
                sub.rename(root/'old')
                sub.symlink_to(other,target_is_directory=True)
                return original(fd,path,cap)
            with mock.patch.object(scanner,'_read',side_effect=swap):
                result=scan(self.inventory(root),{'login':token},'positive')
            self.assertEqual(result['outcome'],'INCONCLUSIVE')
            self.assertEqual(result['hits'],[])

    def test_urlsafe_and_wrapped_base64_all_alignments(self):
        # Varied bytes prevent repeating phases from masking an alignment bug.
        token = bytes(range(128,248))
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder)
            for encode in (base64.b64encode,base64.urlsafe_b64encode):
                for phase in range(3):
                    encoded=encode(b'x'*phase+token+b'end')
                    for newline in (b'\n',b'\r\n'):
                        wrapped=newline.join(encoded[i:i+76] for i in range(0,len(encoded),76))
                        (root/'state').write_bytes(wrapped)
                        r=scan(self.inventory(root),{'login':token},'positive')
                        self.assertEqual(r['outcome'],'DETECTED')
                        self.assertTrue(any(h['view']=='base64-unwrapped' and h['encoding'].startswith('base64') for h in r['hits']))


    def test_unwrapped_view_reports_only_additional_base64_hits(self):
        token = bytes(range(128,248))
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for encode in (base64.b64encode, base64.urlsafe_b64encode):
                encoded = encode(token)
                wrapped = b'\r\n'.join(encoded[i:i+76] for i in range(0,len(encoded),76))
                # One contiguous copy is counted in file, one wrapped copy only
                # in normalized view. Whitespace must not duplicate raw/hex hits.
                data = b'!'.join((token,token.hex().encode(),encoded,wrapped))
                (root/'state').write_bytes(data)
                result = scan(self.inventory(root), {'login':token}, 'positive')
                hits = result['hits']
                extra = [h for h in hits if h['view'] == 'base64-unwrapped']
                self.assertTrue(extra)
                self.assertTrue(all(h['encoding'].startswith('base64') for h in extra))
                encoding = 'base64url' if encode is base64.urlsafe_b64encode else 'base64'
                full = [h for h in hits if h['encoding'] == encoding]
                self.assertEqual({h['view']:h['count'] for h in full},
                                 {'file':1,'base64-unwrapped':1})
                for content in (encoded,encoded+b'\n',token+b'\n',token.hex().encode()+b'\n'):
                    (root/'state').write_bytes(content)
                    result = scan(self.inventory(root), {'login':token}, 'positive')
                    self.assertFalse(any(h['view'] == 'base64-unwrapped' for h in result['hits']))

    def test_unwrapped_view_cannot_create_raw_or_hex_false_hits(self):
        token = bytes(range(128,248))
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for content in (token[:60]+b'\n'+token[60:],
                            token.hex()[:120].encode()+b'\n'+token.hex()[120:].encode()):
                (root/'state').write_bytes(content)
                result = scan(self.inventory(root), {'login':token}, 'positive')
                self.assertFalse(any(h['encoding'] in ('raw','hex-lower','hex-upper')
                                     for h in result['hits']))
