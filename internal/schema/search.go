package schema

import (
	"sort"
	"strings"
)

// Search kinds, matching the result types the web app navigated to
// (`/${result.type}/${result.name}`).
const (
	KindMethod      = "method"
	KindConstructor = "constructor"
	KindType        = "type"
)

// SearchResult is one entry of the typeahead results.
type SearchResult struct {
	Kind string // KindMethod, KindConstructor or KindType
	Name string
}

// Search mirrors SchemaService.search of the original frontend: case-
// insensitive substring matches over method names, constructor predicates
// and type names, prefix matches ranked first, ties keeping the original
// methods → constructors → types order.
func (s *Schema) Search(term string) []SearchResult {
	var results []SearchResult
	lower := strings.ToLower(term)

	add := func(kind, name string) {
		lname := strings.ToLower(name)
		if strings.Contains(lname, lower) {
			results = append(results, SearchResult{Kind: kind, Name: name})
		}
	}

	for _, m := range s.Methods {
		add(KindMethod, m.Method)
	}
	for _, c := range s.Constructors {
		add(KindConstructor, c.Predicate)
	}
	for _, t := range s.Types {
		add(KindType, t.Name)
	}

	sort.SliceStable(results, func(i, j int) bool {
		ri := relevancy(results[i], lower)
		rj := relevancy(results[j], lower)
		return ri > rj
	})
	return results
}

func relevancy(r SearchResult, lowerTerm string) int {
	if strings.HasPrefix(strings.ToLower(r.Name), lowerTerm) {
		return 1
	}
	return 0
}
