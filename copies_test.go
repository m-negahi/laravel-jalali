package jalali_test

import (
	"bytes"
	"os"
	"testing"
)

// The Rust crate is published from its own directory, so it needs its own copy
// of the files that both packages embed.
func TestTheRustCrateHasTheSameFiles(t *testing.T) {
	if _, err := os.Stat("rust"); err != nil {
		t.Skip("the module that Go downloads doesn't have the Rust crate")
	}
	for _, name := range []string{"locales.json", "holidays.json", "lang/fa.json", "lang/ar.json", "LICENSE"} {
		here, err := os.ReadFile(name)
		if err != nil {
			t.Fatal(err)
		}
		there, err := os.ReadFile("rust/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(here, there) {
			t.Errorf("%s changed: copy it to rust/%[1]s", name)
		}
	}
}
