// Independent RFC 9180 key schedule using CIRCL X-Wing and Go ChaCha20Poly1305.
// Public fixed seeds only; no Rust source or Rust output is consumed.
package main

import (
	"bytes"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"github.com/cloudflare/circl/kem/xwing"
	"golang.org/x/crypto/chacha20poly1305"
	"os"
	"strings"
)

func u16(n uint16) []byte    { b := make([]byte, 2); binary.BigEndian.PutUint16(b, n); return b }
func u64(n uint64) []byte    { b := make([]byte, 8); binary.BigEndian.PutUint64(b, n); return b }
func cat(p ...[]byte) []byte { return bytes.Join(p, nil) }

var suite = cat([]byte("HPKE"), u16(0x647a), u16(1), u16(3))

func extract(salt []byte, label string, ikm []byte) []byte {
	h := hmac.New(sha256.New, salt)
	h.Write(cat([]byte("HPKE-v1"), suite, []byte(label), ikm))
	return h.Sum(nil)
}
func expand(prk []byte, label string, info []byte, n int) []byte {
	h := hmac.New(sha256.New, prk)
	h.Write(cat(u16(uint16(n)), []byte("HPKE-v1"), suite, []byte(label), info, []byte{1}))
	return h.Sum(nil)[:n]
}
func main() {
	if len(os.Args) < 2 {
		panic("contexts corpus path required")
	}
	rows, err := os.ReadFile(os.Args[1])
	if err != nil {
		panic(err)
	}
	lines := strings.Split(strings.TrimSpace(string(rows)), "\n")
	contexts := map[string][]byte{}
	for _, line := range lines {
		f := strings.Split(line, "\t")
		b, err := hex.DecodeString(f[2])
		if err != nil {
			panic(err)
		}
		contexts[f[0]+"/"+f[1]] = b
	}
	seed := bytes.Repeat([]byte{7}, 32)
	draw := bytes.Repeat([]byte{5}, 64)
	_, pk := xwing.DeriveKeyPair(seed)
	public, err := pk.MarshalBinary()
	if err != nil {
		panic(err)
	}
	enc, ss, err := xwing.Scheme().EncapsulateDeterministically(pk, draw)
	if err != nil {
		panic(err)
	}
	var out strings.Builder
	for _, profile := range []string{"V2_DEV_2", "V2_DEV_2_PROTO"} {
		for _, name := range []string{"message_8300", "message_8301", "login", "login_gen1"} {
			info := contexts[name+"_info/"+profile]
			aad := contexts[name+"_aad/"+profile]
			mode := byte(1)
			psk := bytes.Repeat([]byte{3}, 32)
			t := cat(u16(1), u16(3), u16(0x8003), u16(1))
			if profile == "V2_DEV_2_PROTO" {
				copy(t[2:4], u16(0x8004))
			}
			body := cat(t, bytes.Repeat([]byte{1}, 32), u64(4), u64(5))
			length := make([]byte, 4)
			binary.BigEndian.PutUint32(length, uint32(len(body)))
			id := cat([]byte("SRB1"), u16(1), u16(0x8107), u16(0x8107), u16(0x8000), length, body)
			if strings.HasPrefix(name, "login") {
				mode = 0
				psk = nil
				id = nil
			}
			context := cat([]byte{mode}, extract(nil, "psk_id_hash", id), extract(nil, "info_hash", info))
			secret := extract(ss, "secret", psk)
			key := expand(secret, "key", context, 32)
			nonce := expand(secret, "base_nonce", context, 12)
			a, err := chacha20poly1305.New(key)
			if err != nil {
				panic(err)
			}
			ct := a.Seal(nil, nonce, []byte("public HPKE fixture"), aad)
			fmt.Fprintf(&out, "%s\t%s\t%x\t%x\t%x\n", name, profile, public, enc, ct)
		}
	}
	if len(os.Args) == 4 && os.Args[2] == "--check" {
		current, err := os.ReadFile(os.Args[3])
		if err != nil || !bytes.Equal(current, []byte(out.String())) {
			os.Exit(1)
		}
		return
	}
	fmt.Print(out.String())
}
