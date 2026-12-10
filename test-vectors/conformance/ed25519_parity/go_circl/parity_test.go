package ed25519parity

import (
	"bytes"
	"crypto/sha512"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"testing"

	ed25519 "github.com/cloudflare/circl/sign/ed25519"
)

const (
	expectedOracleSHA384 = "86e4019723ffd58b6c12e52895ce05b523eb6b9660cdc00ffe3297892fbe832885f35b27c870c1ab090f97f3815bf45d"
	expectedCaseCount    = 47
)

var (
	fieldModulus = []byte{
		0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
		0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
		0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
		0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
	}
	smallOrderEncodings = mustDecodeHexValues([]string{
		"0100000000000000000000000000000000000000000000000000000000000000",
		"c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
		"0000000000000000000000000000000000000000000000000000000000000080",
		"26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
		"ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
		"26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
		"0000000000000000000000000000000000000000000000000000000000000000",
		"c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
	})
)

type oracle struct {
	Format    string     `json:"format"`
	CaseCount int        `json:"case_count"`
	Baseline  baseline   `json:"baseline"`
	Cases     []testCase `json:"cases"`
}

type baseline struct {
	PublicKeyHex string `json:"public_key_hex"`
	MessageHex   string `json:"message_hex"`
	SignatureHex string `json:"signature_hex"`
}

type testCase struct {
	ID       string `json:"id"`
	Mutation string `json:"mutation"`
	ValueHex string `json:"value_hex"`
	Offset   int    `json:"offset"`
	XOR      byte   `json:"xor"`
	Expected string `json:"expected"`
}

func TestSharedOracleMatchesCIRCLAcceptance(t *testing.T) {
	oracleBytes, err := os.ReadFile("../ed25519_oracle.json")
	if err != nil {
		t.Fatal(err)
	}
	digest := sha512.Sum384(oracleBytes)
	if actual := hex.EncodeToString(digest[:]); actual != expectedOracleSHA384 {
		t.Fatalf("oracle SHA-384 mismatch: %s", actual)
	}

	decoder := json.NewDecoder(bytes.NewReader(oracleBytes))
	decoder.DisallowUnknownFields()
	var parsed oracle
	if err := decoder.Decode(&parsed); err != nil {
		t.Fatal(err)
	}
	if err := decoder.Decode(&struct{}{}); err != io.EOF {
		t.Fatalf("trailing JSON value: %v", err)
	}
	if parsed.Format != "sigrelay.m8-023.ed25519-provider-parity-oracle.v1" ||
		parsed.CaseCount != expectedCaseCount || len(parsed.Cases) != expectedCaseCount {
		t.Fatal("oracle envelope mismatch")
	}

	publicKey := mustDecodeHex(t, parsed.Baseline.PublicKeyHex, ed25519.PublicKeySize)
	message := mustDecodeHex(t, parsed.Baseline.MessageHex, 152)
	signature := mustDecodeHex(t, parsed.Baseline.SignatureHex, ed25519.SignatureSize)
	seen := make(map[string]struct{}, expectedCaseCount)

	for index, current := range parsed.Cases {
		if current.ID == "" {
			t.Fatalf("case %d has empty id", index)
		}
		if _, exists := seen[current.ID]; exists {
			t.Fatalf("duplicate case id: %s", current.ID)
		}
		seen[current.ID] = struct{}{}

		casePublic := bytes.Clone(publicKey)
		caseMessage := bytes.Clone(message)
		caseSignature := bytes.Clone(signature)
		if err := applyMutation(current, casePublic, caseMessage, caseSignature); err != nil {
			t.Fatalf("%s: %v", current.ID, err)
		}

		accepted := strictEd25519(casePublic, caseMessage, caseSignature)
		expected := current.Expected == "accept"
		if current.Expected != "accept" && current.Expected != "reject" {
			t.Fatalf("%s: unknown expected result", current.ID)
		}
		if accepted != expected {
			t.Fatalf("%s: accepted=%v expected=%v", current.ID, accepted, expected)
		}
	}
}

func strictEd25519(publicKey, message, signature []byte) bool {
	return len(publicKey) == ed25519.PublicKeySize &&
		len(signature) == ed25519.SignatureSize &&
		canonicalEdwards(publicKey) &&
		canonicalEdwards(signature[:32]) &&
		!smallOrderEdwards(publicKey) &&
		!smallOrderEdwards(signature[:32]) &&
		ed25519.Verify(publicKey, message, signature)
}

func canonicalEdwards(encoded []byte) bool {
	if len(encoded) != 32 {
		return false
	}
	y := bytes.Clone(encoded)
	y[31] &= 0x7f
	for index := len(y) - 1; index >= 0; index-- {
		if y[index] < fieldModulus[index] {
			return true
		}
		if y[index] > fieldModulus[index] {
			return false
		}
	}
	return false
}

func smallOrderEdwards(encoded []byte) bool {
	for _, smallOrder := range smallOrderEncodings {
		if bytes.Equal(encoded, smallOrder) {
			return true
		}
	}
	return false
}

func applyMutation(current testCase, publicKey, message, signature []byte) error {
	value, err := hex.DecodeString(current.ValueHex)
	if err != nil {
		return err
	}
	switch current.Mutation {
	case "none":
		if len(value) != 0 || current.Offset != 0 || current.XOR != 0 {
			return fmt.Errorf("noncanonical none mutation")
		}
	case "replace_public_key":
		if len(value) != 32 || current.Offset != 0 || current.XOR != 0 {
			return fmt.Errorf("noncanonical public-key replacement")
		}
		copy(publicKey, value)
	case "replace_r":
		if len(value) != 32 || current.Offset != 0 || current.XOR != 0 {
			return fmt.Errorf("noncanonical R replacement")
		}
		copy(signature[:32], value)
	case "replace_s":
		if len(value) != 32 || current.Offset != 0 || current.XOR != 0 {
			return fmt.Errorf("noncanonical S replacement")
		}
		copy(signature[32:], value)
	case "xor_message":
		if len(value) != 0 || current.Offset < 0 || current.Offset >= len(message) || current.XOR == 0 {
			return fmt.Errorf("noncanonical message mutation")
		}
		message[current.Offset] ^= current.XOR
	case "xor_signature":
		if len(value) != 0 || current.Offset < 0 || current.Offset >= len(signature) || current.XOR == 0 {
			return fmt.Errorf("noncanonical signature mutation")
		}
		signature[current.Offset] ^= current.XOR
	default:
		return fmt.Errorf("unknown mutation %q", current.Mutation)
	}
	return nil
}

func mustDecodeHex(t *testing.T, value string, expectedLength int) []byte {
	t.Helper()
	decoded, err := hex.DecodeString(value)
	if err != nil {
		t.Fatal(err)
	}
	if len(decoded) != expectedLength {
		t.Fatalf("decoded length %d, expected %d", len(decoded), expectedLength)
	}
	return decoded
}

func mustDecodeHexValues(values []string) [][]byte {
	decoded := make([][]byte, 0, len(values))
	for _, value := range values {
		bytesValue, err := hex.DecodeString(value)
		if err != nil {
			panic(err)
		}
		decoded = append(decoded, bytesValue)
	}
	return decoded
}
