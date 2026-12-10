package ed25519parity

import (
	"bufio"
	"bytes"
	"crypto/sha512"
	"encoding/hex"
	"fmt"
	"os"
	"strings"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"
)

const (
	expectedMlDsa65OracleSHA384 = "c523f9e0d1d1e2e523248912628e4ef5fe23b390f70fbf25d8346fce60eb77512e8ce03997e4e464169377f3c1f0a826"
	expectedMlDsa65CaseCount    = 28
	exactNonemptyContext        = "sigrelay-slice21-nonempty-context"
)

var expectedMlDsa65Headers = []string{
	"sigrelay.m8-023.ml-dsa-65-provider-parity-oracle.v1",
	"case-count:28",
	"nist-acvp-revision:2972def23bf9f3680c2c531561ed9bdd0f1086ad",
	"nist-siggen-prompt-sha256:447749d72817b211160d243311ce32302f3023e59c355b0f70be2bd3e9e7830d",
	"nist-siggen-expected-sha256:228d011bbe274aeb93e22eea1e0d57b78f43795cf6a64fb5ef1e626485a0bedb",
	"nist-sigver-prompt-sha256:aeba1135e5dbda1681369cc7a7598c3d53e492d1c9881098556ba4dbe067b376",
	"nist-sigver-expected-sha256:99c5b82abf37bdf6f7bd11c6976e4d8007d70f9953dc13566232404647865bb8",
	"nist-acvp-case:ML-DSA-65|internal|externalMu=false|tgId=10|tcId=136|testPassed=true",
	"nonempty-context-hex:73696772656c61792d736c69636532312d6e6f6e656d7074792d636f6e74657874",
}

func TestSharedMlDsa65OracleMatchesCIRCLAcceptance(t *testing.T) {
	oracleBytes, err := os.ReadFile("../../ml_dsa_65_parity/ml_dsa_65_oracle.txt")
	if err != nil {
		t.Fatal(err)
	}
	digest := sha512.Sum384(oracleBytes)
	if actual := hex.EncodeToString(digest[:]); actual != expectedMlDsa65OracleSHA384 {
		t.Fatalf("oracle SHA-384 mismatch: %s", actual)
	}

	scanner := bufio.NewScanner(bytes.NewReader(oracleBytes))
	scanner.Buffer(make([]byte, 4096), 64*1024)
	for _, expected := range expectedMlDsa65Headers {
		if !scanner.Scan() || scanner.Text() != expected {
			t.Fatalf("noncanonical oracle header: %s", expected)
		}
	}

	seen := make(map[string]struct{}, expectedMlDsa65CaseCount)
	orderedResults := make([]string, 0, expectedMlDsa65CaseCount)
	nonemptyPremiseChecked := false
	for scanner.Scan() {
		fields := strings.Split(scanner.Text(), "|")
		if len(fields) != 5 {
			t.Fatal("noncanonical oracle case field count")
		}
		id, expected := fields[0], fields[1]
		if id == "" {
			t.Fatal("empty oracle case id")
		}
		if _, exists := seen[id]; exists {
			t.Fatalf("duplicate oracle case id: %s", id)
		}
		seen[id] = struct{}{}
		publicKey := mustDecodeMlDsa65Hex(t, fields[2])
		message := mustDecodeMlDsa65Hex(t, fields[3])
		signature := mustDecodeMlDsa65Hex(t, fields[4])
		if id == "nonempty-context" {
			if !exactNonemptyContextMlDsa65(publicKey, message, signature) {
				t.Fatal("nonempty-context: exact non-empty context premise rejected")
			}
			nonemptyPremiseChecked = true
		}
		accepted := strictEmptyContextMlDsa65(publicKey, message, signature)
		actual := "reject"
		if accepted {
			actual = "accept"
		}
		if expected != "accept" && expected != "reject" {
			t.Fatalf("%s: unknown expected result", id)
		}
		if actual != expected {
			t.Fatalf("%s: actual=%s expected=%s", id, actual, expected)
		}
		orderedResults = append(orderedResults, actual)
	}
	if err := scanner.Err(); err != nil {
		t.Fatal(err)
	}
	if len(orderedResults) != expectedMlDsa65CaseCount {
		t.Fatalf("case count %d", len(orderedResults))
	}
	if !nonemptyPremiseChecked {
		t.Fatal("nonempty-context premise case absent")
	}
}

func strictEmptyContextMlDsa65(publicKey, message, signature []byte) bool {
	return exactContextMlDsa65(publicKey, message, signature, []byte{})
}

func exactNonemptyContextMlDsa65(publicKey, message, signature []byte) bool {
	return exactContextMlDsa65(publicKey, message, signature, []byte(exactNonemptyContext))
}

func exactContextMlDsa65(publicKey, message, signature, context []byte) bool {
	if len(publicKey) != mldsa65.PublicKeySize || len(signature) != mldsa65.SignatureSize {
		return false
	}
	var encoded [mldsa65.PublicKeySize]byte
	copy(encoded[:], publicKey)
	var public mldsa65.PublicKey
	public.Unpack(&encoded)
	return mldsa65.Verify(&public, message, context, signature)
}

func mustDecodeMlDsa65Hex(t *testing.T, value string) []byte {
	t.Helper()
	decoded, err := hex.DecodeString(value)
	if err != nil {
		t.Fatal(fmt.Errorf("noncanonical oracle hex: %w", err))
	}
	if hex.EncodeToString(decoded) != value {
		t.Fatal("oracle hex is not lowercase canonical")
	}
	return decoded
}
