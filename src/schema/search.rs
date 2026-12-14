use super::Schema;

/// Search kinds, matching the result types the web app navigated to
/// (`/${result.type}/${result.name}`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Method,
    Constructor,
    Type,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Method => "method",
            Kind::Constructor => "constructor",
            Kind::Type => "type",
        }
    }
}

/// One entry of the typeahead results.
#[derive(Clone, Debug)]
pub struct SearchResult {
    pub kind: Kind,
    pub name: String,
}

impl Schema {
    /// Mirrors SchemaService.search of the original frontend: case-
    /// insensitive substring matches over method names, constructor
    /// predicates and type names, prefix matches ranked first, ties
    /// keeping the original methods → constructors → types order.
    pub fn search(&self, term: &str) -> Vec<SearchResult> {
        let lower = term.to_lowercase();
        let mut results: Vec<SearchResult> = Vec::new();

        let add = |kind: Kind, name: &str, results: &mut Vec<SearchResult>| {
            if name.to_lowercase().contains(&lower) {
                results.push(SearchResult {
                    kind,
                    name: name.to_string(),
                });
            }
        };

        for m in &self.methods {
            add(Kind::Method, &m.method, &mut results);
        }
        for c in &self.constructors {
            add(Kind::Constructor, &c.predicate, &mut results);
        }
        for t in &self.types {
            add(Kind::Type, &t.name, &mut results);
        }

        // Descending relevancy (prefix matches first), ties keep schema order.
        results.sort_by_key(|r| std::cmp::Reverse(relevancy(r, &lower)));
        results
    }
}

fn relevancy(r: &SearchResult, lower_term: &str) -> i32 {
    if r.name.to_lowercase().starts_with(lower_term) {
        1
    } else {
        0
    }
}
