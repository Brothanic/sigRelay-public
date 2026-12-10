"""Synthetic proc/ip data only; no real adb, device addresses or settings changes."""
import importlib
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'u10-session'))
exposure = importlib.import_module('exposure')
HEADER = b'  sl  local_address rem_address st tx_queue rx_queue\n'
LO_LINK = b'1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 state UNKNOWN\n'
LO_ADDR = b'1: lo inet 127.0.0.1/8 scope host lo\n1: lo inet6 ::1/128 scope host\n'


class ExposureTests(unittest.TestCase):
    def proc(self, address, port=43210):
        return HEADER + ('0: %s:%04X 00000000:0000 0A 0 0\n' % (address, port)).encode()

    def test_ipv4_ipv6_and_mapped_loopback(self):
        self.assertEqual(exposure.listener_scope(43210,self.proc('0100007F'),HEADER),'loopback')
        self.assertEqual(exposure.listener_scope(43210,HEADER,self.proc('00000000000000000000000001000000')),'loopback')
        self.assertEqual(exposure.listener_scope(43210,HEADER,self.proc('0000000000000000FFFF00000100007F')),'loopback')

    def test_wildcard_is_positive_evidence_even_if_other_table_unavailable(self):
        self.assertEqual(exposure.listener_scope(43210,self.proc('00000000'),None),'all_interfaces')
        self.assertEqual(exposure.listener_scope(43210,None,self.proc('0'*32)),'all_interfaces')

    def test_missing_malformed_foreign_and_wrong_port_are_unknown(self):
        for tcp,tcp6 in [(None,None),(b'',HEADER),(b'bad',HEADER),(self.proc('010200C0'),HEADER),(self.proc('0100007F',1),HEADER)]:
            self.assertEqual(exposure.listener_scope(43210,tcp,tcp6),'unknown')

    def test_no_non_loopback_addresses_or_tunnel_is_absent(self):
        self.assertEqual(exposure.network_state(LO_ADDR,LO_LINK),dict(wlan_address='absent',vpn_tunnel='down',non_loopback_network='absent',interface_classes=[],link_data='available'))

    def test_wlan_and_cellular_addresses_are_paths(self):
        for name in ('wlan0','rmnet_data0','rndis0'):
            result=exposure.network_state(LO_ADDR+('2: %s inet 192.0.2.1/24 scope global\n'%name).encode(),LO_LINK+('2: %s: <UP,LOWER_UP> mtu 1500 state UP\n'%name).encode())
            self.assertEqual(result['non_loopback_network'],'present')
            self.assertEqual(result['wlan_address'],'present' if name=='wlan0' else 'absent')
            self.assertNotIn('192.0.2.1',str(result))

    def test_tailscale_global_addresses_count_as_paths(self):
        for name in ('tun0','tailscale0','wg0','vpn0'):
            result=exposure.network_state(LO_ADDR+('2: %s inet6 fd00::1/64 scope global\n'%name).encode(),LO_LINK+('2: %s: <POINTOPOINT,UP,LOWER_UP> mtu 1500 state UNKNOWN\n'%name).encode())
            self.assertEqual(result['vpn_tunnel'],'up')
            self.assertEqual(result['non_loopback_network'],'present')
            self.assertEqual(result['wlan_address'],'absent')
        down=exposure.network_state(LO_ADDR,LO_LINK+b'2: tun0: <POINTOPOINT> mtu 1500 state DOWN\n')
        self.assertEqual(down['non_loopback_network'],'absent')

    def test_unavailable_empty_and_malformed_queries_fail_closed(self):
        for addresses,links in [(None,LO_LINK),(b'',LO_LINK),(LO_ADDR,b''),(b'private malformed',LO_LINK)]:
            self.assertEqual(exposure.network_state(addresses,links)['non_loopback_network'],'unknown')

    def test_port_path_combines_scope_with_network_state(self):
        self.assertEqual(exposure.reverse_path('all_interfaces','present'),'present')
        self.assertEqual(exposure.reverse_path('all_interfaces','absent'),'absent')
        self.assertEqual(exposure.reverse_path('loopback','present'),'absent')
        self.assertEqual(exposure.reverse_path('unknown','absent'),'absent')

    def test_only_foreground_verifier_is_a_verification_prompt(self):
        for package in ('com.android.vending','com.google.android.packageinstaller','com.android.packageverifier'):
            raw=('topResumedActivity=ActivityRecord{abc u0 '+package+'/.VerifyActivity t1}\n').encode()
            self.assertEqual(exposure.verification_prompt(raw),'detected')
        self.assertEqual(exposure.verification_prompt(b'Hist #0: com.android.vending/.VerifyActivity\n mResumedActivity: ActivityRecord{abc u0 dev.sigrelay.sigrelay_memory/.MainActivity}'),'not_detected')
        self.assertEqual(exposure.verification_prompt(None),'unknown')
        self.assertEqual(exposure.verification_prompt(b'unrecognized private activity text'),'unknown')

    def test_s23_interface_classes_and_link_local_dummy_exclusion(self):
        for name, kind in [('wlan0','wlan'), ('tun1','vpn'), ('rmnet_data1','mobile'), ('epdg1','wifi_calling')]:
            links=LO_LINK+('2: %s: <UP,LOWER_UP> mtu 1500 state UP\n'%name).encode()
            for address in ('192.0.2.1/24','fd00::1/64'):
                family='inet6' if ':' in address else 'inet'
                result=exposure.network_state(LO_ADDR+('2: %s %s %s scope global\n'%(name,family,address)).encode(),links)
                self.assertEqual(result['interface_classes'],[kind])
                self.assertEqual(result['non_loopback_network'],'present')
            local=exposure.network_state(LO_ADDR+('2: %s inet6 fe80::1/64 scope link\n'%name).encode(),links)
            self.assertEqual(local['non_loopback_network'],'absent')
        for address, scope in [('fe80::1/64','link'),('fd00::1/64','global')]:
            result=exposure.network_state(LO_ADDR+('2: dummy0 inet6 %s scope %s\n'%(address,scope)).encode(),LO_LINK+b'2: dummy0: <UP,NOARP> mtu 1500 state UNKNOWN\n')
            self.assertEqual(result['non_loopback_network'],'absent')

    def test_unreadable_tcp6_without_positive_listener_evidence_is_unknown(self):
        self.assertEqual(exposure.listener_scope(43210,HEADER,None),'unknown')

    def test_address_classification_survives_denied_link_query(self):
        for name, kind in [('wlan0', 'wlan'), ('tun0', 'vpn'), ('rmnet_data0', 'mobile'), ('epdg0', 'wifi_calling')]:
            for address, family, scope in [('192.0.2.1/24', 'inet', 'global'), ('fd00::1/64', 'inet6', 'global'), ('fe80::1/64', 'inet6', 'link')]:
                addresses = LO_ADDR+('2: %s %s %s scope %s\n' % (name, family, address, scope)).encode()
                result = exposure.network_state(addresses, None)
                self.assertEqual(result['link_data'], 'unknown')
                self.assertEqual(result['interface_classes'], [] if scope == 'link' else [kind])
                self.assertEqual(result['non_loopback_network'], 'absent' if scope == 'link' else 'present')
        self.assertEqual(exposure.network_state(LO_ADDR, None)['non_loopback_network'], 'absent')
        for raw in (None, b'', b'malformed', b'2: wlan0 inet bad scope global\n'):
            self.assertEqual(exposure.network_state(raw, None)['non_loopback_network'], 'unknown')
