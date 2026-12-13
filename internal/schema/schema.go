// Package schema loads the Telegram TL schema and provides lookups,
// search and playground helpers, mirroring the behaviour of the original
// AngularJS frontend (legacy/js/app.js).
package schema

import (
	"encoding/json"
	"fmt"
	"io/fs"
	"strconv"
)

// Layer is the schema layer version. schema.json carries no layer field;
// this mirrors LAYER_NUMBER from the original js/schema.js (layer 233).
// Update it whenever resources/schema.json is refreshed.
const Layer = 233

// Param is a single parameter of a constructor or method.
type Param struct {
	Name string `json:"name"`
	Type string `json:"type"`
}

// Constructor is one TL constructor.
type Constructor struct {
	ID        int64   `json:"id"`
	Predicate string  `json:"predicate"`
	Params    []Param `json:"params"`
	Type      string  `json:"type"`
}

// Method is one TL method.
type Method struct {
	ID     int64   `json:"id"`
	Method string  `json:"method"`
	Params []Param `json:"params"`
	Type   string  `json:"type"`
}

// TypeEntry groups the constructors that build one TL type, in the order
// the original app aggregated them (legacy/js/app.js).
type TypeEntry struct {
	Name         string
	Constructors []string // predicates, in schema order
}

// Schema is the loaded TL schema with lookup indexes.
type Schema struct {
	Methods      []Method
	Constructors []Constructor
	Types        []*TypeEntry

	byMethod    map[string]*Method
	byPredicate map[string]*Constructor
	byType      map[string]*TypeEntry
	methodNames []string
	predNames   []string
	typeNames   []string
	docs        fs.FS
}

type schemaJSON struct {
	Constructors []Constructor `json:"constructors"`
	Methods      []Method      `json:"methods"`
}

// Load parses resources/schema.json and indexes it. docs is the FS holding
// the documentation tree (methods/<name>.md, constructors/<name>.md).
func Load(resources, docs fs.FS) (*Schema, error) {
	raw, err := fs.ReadFile(resources, "schema.json")
	if err != nil {
		return nil, fmt.Errorf("read schema.json: %w", err)
	}
	var data schemaJSON
	if err := json.Unmarshal(raw, &data); err != nil {
		return nil, fmt.Errorf("parse schema.json: %w", err)
	}

	s := &Schema{
		Methods:      data.Methods,
		Constructors: data.Constructors,
		byMethod:     make(map[string]*Method, len(data.Methods)),
		byPredicate:  make(map[string]*Constructor, len(data.Constructors)),
		byType:       make(map[string]*TypeEntry),
		docs:         docs,
	}
	for i := range s.Methods {
		m := &s.Methods[i]
		s.byMethod[m.Method] = m
		s.methodNames = append(s.methodNames, m.Method)
	}
	for i := range s.Constructors {
		c := &s.Constructors[i]
		s.byPredicate[c.Predicate] = c
		s.predNames = append(s.predNames, c.Predicate)
		// Aggregate types exactly as the web app did: first constructor
		// of a type creates the entry, later ones append their predicate.
		if t, ok := s.byType[c.Type]; ok {
			t.Constructors = append(t.Constructors, c.Predicate)
		} else {
			t := &TypeEntry{Name: c.Type, Constructors: []string{c.Predicate}}
			s.byType[c.Type] = t
			s.Types = append(s.Types, t)
		}
	}
	for _, t := range s.Types {
		s.typeNames = append(s.typeNames, t.Name)
	}
	return s, nil
}

// FindMethod returns the method with the given name, or nil.
func (s *Schema) FindMethod(name string) *Method { return s.byMethod[name] }

// FindConstructor returns the constructor with the given predicate, or nil.
func (s *Schema) FindConstructor(predicate string) *Constructor { return s.byPredicate[predicate] }

// FindType returns the type with the given name, or nil.
func (s *Schema) FindType(name string) *TypeEntry { return s.byType[name] }

// MethodNames, PredicateNames and TypeNames return every name, in schema
// order, for listing pages.
func (s *Schema) MethodNames() []string    { return s.methodNames }
func (s *Schema) PredicateNames() []string { return s.predNames }
func (s *Schema) TypeNames() []string      { return s.typeNames }

// Doc returns the Markdown documentation for a constructor or method,
// or "" when the file is missing or empty.
func (s *Schema) Doc(kind, name string) string {
	b, err := fs.ReadFile(s.docs, kind+"/"+name+".md")
	if err != nil {
		return ""
	}
	return string(b)
}

// ToHex formats a constructor/method id as lowercase hexadecimal, the way
// the web app's toHex filter did (negative values wrap around 2^32).
func ToHex(id int64) string {
	return strconv.FormatUint(uint64(uint32(id)), 16)
}
