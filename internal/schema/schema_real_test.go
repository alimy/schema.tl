package schema

import (
	"os"
	"testing"
)

// TestLoadRealSchema smoke-tests the loader against the real embedded
// resources; it skips when run outside the repository checkout.
func TestLoadRealSchema(t *testing.T) {
	if _, err := os.Stat("../../resources/schema.json"); err != nil {
		t.Skipf("resources not available: %v", err)
	}
	resources := os.DirFS("../../resources")
	docs := os.DirFS("../../docs")
	s, err := Load(resources, docs)
	if err != nil {
		t.Fatalf("Load real schema: %v", err)
	}
	if len(s.Methods) < 800 || len(s.Constructors) < 1500 {
		t.Fatalf("suspiciously small schema: %d methods, %d constructors", len(s.Methods), len(s.Constructors))
	}
	// Spot checks against known schema entries.
	if m := s.FindMethod("help.getConfig"); m == nil {
		t.Fatal("help.getConfig not found")
	}
	if c := s.FindConstructor("message"); c == nil || c.Type != "Message" {
		t.Fatalf("message constructor = %+v", c)
	}
	if ty := s.FindType("Update"); ty == nil || len(ty.Constructors) < 10 {
		t.Fatalf("Update type = %+v", ty)
	}
	// Every type listed must resolve.
	for _, name := range s.TypeNames() {
		if s.FindType(name) == nil {
			t.Fatalf("listed type %q not found", name)
		}
	}
	// Search smoke test.
	res := s.Search("sendMessage")
	if len(res) == 0 {
		t.Fatal("search(sendMessage) empty")
	}
	// Doc lookup.
	if s.Doc("methods", "help.getConfig") == "" {
		t.Log("note: help.getConfig has no doc file")
	}
	// Playground on a real constructor.
	c := s.FindConstructor("message")
	got := BuildExample(KindConstructor, c.Predicate, c.Params, map[string]string{}, map[string]bool{})
	if len(got) == 0 {
		t.Fatal("empty playground output")
	}
	t.Logf("message example:\n%s", got)
}
