package schema

import (
	"strings"
	"testing"
	"testing/fstest"
)

func fixtureFS() (fstest.MapFS, fstest.MapFS) {
	schemaContent := `{
      "constructors": [
        {"id": 123456, "predicate": "peerUser", "params": [{"name": "user_id", "type": "int53"}], "type": "Peer"},
        {"id": -1936178365, "predicate": "peerChannel", "params": [{"name": "channel_id", "type": "int53"}], "type": "Peer"},
        {"id": 1, "predicate": "boolTrue", "params": [], "type": "Bool"},
        {"id": 2, "predicate": "boolFalse", "params": [], "type": "Bool"},
        {"id": 3, "predicate": "photoEmpty", "params": [], "type": "Photo"},
        {"id": 4, "predicate": "testFlags", "params": [
          {"name": "flags", "type": "#"},
          {"name": "test_m", "type": "flags.2?true"},
          {"name": "test_v", "type": "flags.3?Vector<string>"},
          {"name": "str", "type": "string"}
        ], "type": "TestFlags"},
        {"id": 5, "predicate": "testBytes", "params": [{"name": "bytes", "type": "bytes"}], "type": "TestBytes"},
        {"id": 6, "predicate": "testBool", "params": [{"name": "b", "type": "Bool"}], "type": "TestBool"}
      ],
      "methods": [
        {"id": 7, "method": "testMethod", "params": [
          {"name": "flags", "type": "#"},
          {"name": "f1", "type": "flags.1?string"},
          {"name": "data", "type": "bytes"},
          {"name": "n", "type": "int"}
        ], "type": "Vector<int>"}
      ]
    }`
	resources := fstest.MapFS{"schema.json": &fstest.MapFile{Data: []byte(schemaContent)}}
	docs := fstest.MapFS{
		"methods/testMethod.md":       &fstest.MapFile{Data: []byte("method doc")},
		"constructors/peerUser.md":    &fstest.MapFile{Data: []byte("user doc")},
		"constructors/peerChannel.md": &fstest.MapFile{Data: []byte("")},
	}
	return resources, docs
}

func loadFixture(t *testing.T) *Schema {
	t.Helper()
	resources, docs := fixtureFS()
	s, err := Load(resources, docs)
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	return s
}

func TestLoadIndexes(t *testing.T) {
	s := loadFixture(t)
	if len(s.Methods) != 1 || len(s.Constructors) != 8 {
		t.Fatalf("unexpected counts: %d methods, %d constructors", len(s.Methods), len(s.Constructors))
	}
	if got := s.FindMethod("testMethod"); got == nil || got.Type != "Vector<int>" {
		t.Fatalf("FindMethod(testMethod) = %+v", got)
	}
	if got := s.FindMethod("nope"); got != nil {
		t.Fatalf("FindMethod(nope) should be nil, got %+v", got)
	}
	if got := s.FindConstructor("peerUser"); got == nil || got.Type != "Peer" {
		t.Fatalf("FindConstructor(peerUser) = %+v", got)
	}
	// Types aggregated in constructor order.
	wantTypes := []string{"Peer", "Bool", "Photo", "TestFlags", "TestBytes", "TestBool"}
	if len(s.Types) != len(wantTypes) {
		t.Fatalf("got %d types, want %d", len(s.Types), len(wantTypes))
	}
	for i, name := range wantTypes {
		if s.Types[i].Name != name {
			t.Errorf("Types[%d] = %q, want %q", i, s.Types[i].Name, name)
		}
	}
	peer := s.FindType("Peer")
	if peer == nil || len(peer.Constructors) != 2 || peer.Constructors[0] != "peerUser" || peer.Constructors[1] != "peerChannel" {
		t.Fatalf("FindType(Peer).Constructors = %+v", peer)
	}
	// Name lists.
	if names := s.MethodNames(); len(names) != 1 || names[0] != "testMethod" {
		t.Errorf("MethodNames = %v", names)
	}
	if names := s.PredicateNames(); len(names) != 8 || names[0] != "peerUser" {
		t.Errorf("PredicateNames = %v", names)
	}
	if names := s.TypeNames(); len(names) != 6 || names[0] != "Peer" {
		t.Errorf("TypeNames = %v", names)
	}
}

func TestDoc(t *testing.T) {
	s := loadFixture(t)
	if got := s.Doc("methods", "testMethod"); got != "method doc" {
		t.Errorf("Doc(methods, testMethod) = %q", got)
	}
	if got := s.Doc("constructors", "peerUser"); got != "user doc" {
		t.Errorf("Doc(constructors, peerUser) = %q", got)
	}
	// Empty and missing files both read as "".
	if got := s.Doc("constructors", "peerChannel"); got != "" {
		t.Errorf("Doc(constructors, peerChannel) = %q, want empty", got)
	}
	if got := s.Doc("constructors", "missing"); got != "" {
		t.Errorf("Doc(constructors, missing) = %q, want empty", got)
	}
}

func TestToHex(t *testing.T) {
	cases := []struct {
		id   int64
		want string
	}{
		{0, "0"},
		{123456, "1e240"},
		{-1936178365, "8c984343"}, // wraps around 2^32, matches web filter
		{4294967295, "ffffffff"},
	}
	for _, c := range cases {
		if got := ToHex(c.id); got != c.want {
			t.Errorf("ToHex(%d) = %q, want %q", c.id, got, c.want)
		}
	}
}

func TestSearch(t *testing.T) {
	s := loadFixture(t)
	// Substring, case-insensitive, across all three kinds.
	results := s.Search("test")
	kinds := map[string]int{}
	for _, r := range results {
		kinds[r.Kind]++
	}
	if kinds[KindMethod] != 1 || kinds[KindConstructor] != 3 {
		t.Fatalf("Search(test) kinds = %v, results = %+v", kinds, results)
	}
	// All constructor hits are prefix matches (relevancy 1), the method
	// "testMethod" is a prefix match too, "peerUser" is not a hit.
	// Prefix matches must come first.
	results = s.Search("test")
	for i := 0; i < len(results)-1; i++ {
		ri := relevancy(results[i], "test")
		rj := relevancy(results[i+1], "test")
		if ri < rj {
			t.Fatalf("prefix matches not ranked first: %+v", results)
		}
	}
	// No match.
	if got := s.Search("zzz"); len(got) != 0 {
		t.Fatalf("Search(zzz) = %+v, want empty", got)
	}
	// Prefix beats substring: "bool" matches boolTrue/boolFalse (prefix),
	// testBool (substring) and the Bool/TestBool types. Prefixes first,
	// then constructors before types in stable order.
	results = s.Search("bool")
	if len(results) != 5 {
		t.Fatalf("Search(bool) = %+v", results)
	}
	if results[0].Kind != KindConstructor || results[0].Name != "boolTrue" ||
		results[1].Kind != KindConstructor || results[1].Name != "boolFalse" {
		t.Fatalf("Search(bool) prefix ordering = %+v", results)
	}
	// Stable ties keep methods → constructors → types order.
	// "Peer" hits peerUser, peerChannel (constructors) and Peer (type).
	results = s.Search("peer")
	if len(results) != 3 {
		t.Fatalf("Search(peer) = %+v", results)
	}
	if results[0].Kind != KindConstructor || results[1].Kind != KindConstructor || results[2].Kind != KindType {
		t.Fatalf("Search(peer) kind order = %+v", results)
	}
	// Empty term matches everything (JS "" is a substring of any string).
	if got := s.Search(""); len(got) != 15 {
		t.Fatalf("Search(\"\") = %d results, want 15", len(got))
	}
}

func TestInputKindOf(t *testing.T) {
	cases := []struct {
		typ  string
		want InputKind
	}{
		{"int", InputNumber},
		{"int53", InputNumber},
		{"long", InputNumber},
		{"#", InputNumber},
		{"double", InputNumber},
		{"Bool", InputCheckbox},
		{"true", InputCheckbox},
		{"flags.2?true", InputCheckbox},
		{"string", InputText},
		{"bytes", InputText},
		{"flags.3?Vector<string>", InputText},
		{"flags.1?int", InputNumber},
		{"Vector<Peer>", InputNone}, // custom types have no input
	}
	for _, c := range cases {
		if got := InputKindOf(c.typ); got != c.want {
			t.Errorf("InputKindOf(%q) = %v, want %v", c.typ, got, c.want)
		}
	}
}

func TestActualType(t *testing.T) {
	cases := []struct {
		typ, want string
	}{
		{"int", "int"},
		{"#", "uint"},
		{"Vector<int>", "int"},
		{"Vector<Vector<int>>", "Vector<int>"},
		{"flags.1?string", "string"},
		// The web app checks indexOf("Vector<") first, so a flags type
		// wrapping a vector resolves to the vector's inner type.
		{"flags.12?Vector<long>", "long"},
		{"flags.1?", ""},
		{"Bool", "Bool"},
	}
	for _, c := range cases {
		if got := ActualType(c.typ); got != c.want {
			t.Errorf("ActualType(%q) = %q, want %q", c.typ, got, c.want)
		}
	}
}

func noVals() (map[string]string, map[string]bool) {
	return map[string]string{}, map[string]bool{}
}

func TestBuildExampleConstructorBasics(t *testing.T) {
	s := loadFixture(t)
	c := s.FindConstructor("peerUser")
	text, bools := noVals()
	got := BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want := `{
  "_": "peerUser",
  "user_id": null
}`
	if got != want {
		t.Fatalf("BuildExample =\n%s\nwant\n%s", got, want)
	}
}

func TestBuildExampleEmptyConstructor(t *testing.T) {
	got := BuildExample(KindConstructor, "boolTrue", []Param{}, map[string]string{}, map[string]bool{})
	if got != `{
  "_": "boolTrue"
}` {
		t.Fatalf("BuildExample = %q", got)
	}
	// Method without params renders as {}.
	got = BuildExample(KindMethod, "empty", []Param{}, map[string]string{}, map[string]bool{})
	if got != "{}" {
		t.Fatalf("BuildExample = %q", got)
	}
}

func TestBuildExampleFlags(t *testing.T) {
	s := loadFixture(t)
	c := s.FindConstructor("testFlags")

	// Nothing set: every flags.N param resets flags to 0 (web quirk),
	// str stays null.
	text, bools := noVals()
	got := BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want := `{
  "_": "testFlags",
  "flags": 0,
  "test_m": null,
  "test_v": null,
  "str": null
}`
	if got != want {
		t.Fatalf("flags unset:\ngot  %s\nwant %s", got, want)
	}

	// test_m checked (flags.2?true) but the later flags.3 param (test_v)
	// is unset and resets flags to 0 — the web app's else branch runs for
	// every unset flags.N parameter, so a lone checked bit only survives
	// when no later flag follows it.
	bools["test_m"] = true
	got = BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want = `{
  "_": "testFlags",
  "flags": 0,
  "test_m": true,
  "test_v": null,
  "str": null
}`
	if got != want {
		t.Fatalf("flags.2 set:\ngot  %s\nwant %s", got, want)
	}

	// Both flags set, str filled: flags accumulates 2 | 3 = 3, test_v
	// (Vector<string> with empty text) stays null but flags was still
	// set by the checkbox-less text truthiness check.
	text["str"] = "hi"
	text["test_v"] = "a"
	got = BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want = `{
  "_": "testFlags",
  "flags": 3,
  "test_m": true,
  "test_v": "a",
  "str": "hi"
}`
	if got != want {
		t.Fatalf("flags 2|3:\ngot  %s\nwant %s", got, want)
	}

	// A later unset flags.N resets flags back to 0 even when an earlier
	// one was set (the else branch of the web app).
	text2, bools2 := noVals()
	bools2["test_m"] = true // flags.2 set...
	// ...but flags.3 (test_v) is unset → final flags = 0.
	got = BuildExample(KindConstructor, c.Predicate, c.Params, text2, bools2)
	if !strings.Contains(got, `"flags": 0`) {
		t.Fatalf("later unset flag should reset flags to 0:\n%s", got)
	}
}

func TestBuildExampleBytesConstructor(t *testing.T) {
	s := loadFixture(t)
	c := s.FindConstructor("testBytes")
	// Constructor bytes: UTF-16 code units of the typed text; empty → [].
	text, bools := noVals()
	got := BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want := `{
  "_": "testBytes",
  "bytes": []
}`
	if got != want {
		t.Fatalf("empty bytes:\ngot  %s\nwant %s", got, want)
	}

	text["bytes"] = "hi"
	got = BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want = `{
  "_": "testBytes",
  "bytes": [
    104,
    105
  ]
}`
	if got != want {
		t.Fatalf("bytes hi:\ngot  %s\nwant %s", got, want)
	}
}

func TestBuildExampleBytesMethod(t *testing.T) {
	s := loadFixture(t)
	m := s.FindMethod("testMethod")
	// Method bytes: base64-decoded ("aGk=" → "hi"); empty → false.
	// The unset flags.1 param sets flags to 0 (web quirk), not null.
	text, bools := noVals()
	got := BuildExample(KindMethod, m.Method, m.Params, text, bools)
	want := `{
  "flags": 0,
  "f1": null,
  "data": false,
  "n": null
}`
	if got != want {
		t.Fatalf("method defaults:\ngot  %s\nwant %s", got, want)
	}

	text["data"] = "aGk="
	text["n"] = "42"
	got = BuildExample(KindMethod, m.Method, m.Params, text, bools)
	want = `{
  "flags": 0,
  "f1": null,
  "data": "hi",
  "n": 42
}`
	if got != want {
		t.Fatalf("method values:\ngot  %s\nwant %s", got, want)
	}

	// f1 set (flags.1?string): flags = 0 | 1 = 1.
	text["f1"] = "x"
	got = BuildExample(KindMethod, m.Method, m.Params, text, bools)
	if !strings.Contains(got, `"flags": 1`) {
		t.Fatalf("flags.1 should set flags to 1:\n%s", got)
	}

	// Zero numeric input falls through || null.
	text["n"] = "0"
	got = BuildExample(KindMethod, m.Method, m.Params, text, bools)
	if !strings.Contains(got, `"n": null`) {
		t.Fatalf("n=0 should render null:\n%s", got)
	}
}

func TestBuildExampleBool(t *testing.T) {
	s := loadFixture(t)
	c := s.FindConstructor("testBool")
	text, bools := noVals()
	got := BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want := `{
  "_": "testBool",
  "b": false
}`
	if got != want {
		t.Fatalf("Bool unset:\ngot  %s\nwant %s", got, want)
	}
	bools["b"] = true
	got = BuildExample(KindConstructor, c.Predicate, c.Params, text, bools)
	want = `{
  "_": "testBool",
  "b": true
}`
	if got != want {
		t.Fatalf("Bool set:\ngot  %s\nwant %s", got, want)
	}
}
