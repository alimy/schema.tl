package schema

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"errors"
	"strconv"
	"strings"
	"unicode/utf16"
)

// InputKind classifies a parameter's input widget, mirroring the htmlType
// filter of the original frontend.
type InputKind int

const (
	InputNone     InputKind = iota // no input control ("hidden")
	InputText                      // text input
	InputCheckbox                  // check box
	InputNumber                    // number input
)

// InputKindOf maps a parameter type to its input kind (htmlType filter).
func InputKindOf(t string) InputKind {
	lt := strings.ToLower(t)
	switch {
	case strings.Contains(lt, "int") || strings.Contains(lt, "long") || t == "#" || strings.Contains(lt, "double"):
		return InputNumber
	case strings.Contains(lt, "bool") || strings.Contains(lt, "true") || strings.Contains(lt, "false"):
		return InputCheckbox
	case strings.Contains(lt, "string") || strings.Contains(lt, "bytes"):
		return InputText
	}
	return InputNone
}

// ActualType resolves a parameter type to the type page it links to,
// mirroring the actualType filter: Vector<X> → X, "#" → uint,
// flags.N?T → T.
func ActualType(t string) string {
	if strings.Contains(t, "Vector<") {
		lower := strings.ToLower(t)
		if i := strings.Index(lower, "vector<"); i >= 0 {
			rest := t[i+len("vector<"):]
			if j := strings.LastIndex(rest, ">"); j >= 0 {
				return rest[:j]
			}
		}
	}
	if t == "#" {
		return "uint"
	}
	if strings.HasPrefix(t, "flags") {
		if parts := strings.SplitN(t, "?", 2); len(parts) == 2 {
			return parts[1]
		}
	}
	return t
}

// errNotNumber marks an empty or unparseable number input.
var errNotNumber = errors.New("not a number")

// playground value kinds.
type pvKind byte

const (
	pvNull pvKind = iota
	pvNumber
	pvString
	pvBool
	pvIntArray
	pvBinary
)

type pv struct {
	kind pvKind
	num  float64
	str  string
	boo  bool
	arr  []int
}

type pvEntry struct {
	key string
	val pv
}

// playground builds the example JSON object exactly the way the original
// updatePlayground functions did, including their quirks: the flags field
// is ORed with the bit *index* (not 1<<index) and reset to 0 by any unset
// flags.N parameter; a numeric 0 falls through `|| null`; constructor
// bytes become UTF-16 code units while method bytes are base64-decoded.
type playground struct {
	entries []pvEntry
	index   map[string]int
}

func (p *playground) set(key string, v pv) {
	if i, ok := p.index[key]; ok {
		p.entries[i].val = v
		return
	}
	p.index[key] = len(p.entries)
	p.entries = append(p.entries, pvEntry{key: key, val: v})
}

func (p *playground) get(key string) pv {
	if i, ok := p.index[key]; ok {
		return p.entries[i].val
	}
	return pv{kind: pvNull}
}

// numberValue reads the current numeric value of key (null → 0).
func (p *playground) numberValue(key string) float64 {
	v := p.get(key)
	if v.kind == pvNumber {
		return v.num
	}
	return 0
}

// truthy reports whether the input value for param counts as truthy in
// JavaScript, as the flags check `if (vals[param.name])` saw it.
func truthy(p Param, textVals map[string]string, boolVals map[string]bool) bool {
	switch InputKindOf(p.Type) {
	case InputCheckbox:
		return boolVals[p.Name]
	case InputNumber:
		n, err := parseNumber(textVals[p.Name])
		return err == nil && n != 0
	case InputText:
		return textVals[p.Name] != ""
	}
	return false
}

func parseNumber(s string) (float64, error) {
	s = strings.TrimSpace(s)
	if s == "" {
		return 0, errNotNumber
	}
	return strconv.ParseFloat(s, 64)
}

func assignValue(p *playground, param Param, textVals map[string]string, boolVals map[string]bool) {
	switch InputKindOf(param.Type) {
	case InputNumber:
		if n, err := parseNumber(textVals[param.Name]); err == nil && n != 0 {
			p.set(param.Name, pv{kind: pvNumber, num: n})
		} else {
			p.set(param.Name, pv{kind: pvNull})
		}
	case InputCheckbox:
		if boolVals[param.Name] {
			p.set(param.Name, pv{kind: pvBool, boo: true})
		} else {
			p.set(param.Name, pv{kind: pvNull})
		}
	case InputText:
		if s := textVals[param.Name]; s != "" {
			p.set(param.Name, pv{kind: pvString, str: s})
		} else {
			p.set(param.Name, pv{kind: pvNull})
		}
	default:
		p.set(param.Name, pv{kind: pvNull})
	}
}

// flagBit extracts the bit index from a "flags.N?T" type, as
// /flags\.([0-9]+)/g did.
func flagBit(t string) (int, bool) {
	rest := strings.TrimPrefix(t, "flags.")
	i := 0
	for i < len(rest) && rest[i] >= '0' && rest[i] <= '9' {
		i++
	}
	if i == 0 {
		return 0, false
	}
	n := 0
	for _, c := range rest[:i] {
		n = n*10 + int(c-'0')
	}
	return n, true
}

// BuildExample renders the playground JSON for a constructor or method,
// byte-for-byte matching JSON.stringify(example, null, 2) of the web app.
// kind is KindConstructor or KindMethod; name is the predicate or method
// name; textVals and boolVals hold the current input values.
func BuildExample(kind, name string, params []Param, textVals map[string]string, boolVals map[string]bool) string {
	p := &playground{index: map[string]int{}}
	isConstructor := kind == KindConstructor

	if isConstructor {
		p.set("_", pv{kind: pvString, str: name})
	}
	for _, param := range params {
		// flags.N?T parameters fold into the flags field first.
		if strings.HasPrefix(param.Type, "flags.") {
			if bit, ok := flagBit(param.Type); ok && truthy(param, textVals, boolVals) {
				cur := int64(p.numberValue("flags"))
				p.set("flags", pv{kind: pvNumber, num: float64(cur | int64(bit))})
			} else {
				p.set("flags", pv{kind: pvNumber, num: 0})
			}
		}
		switch {
		case param.Type == "Bool":
			p.set(param.Name, pv{kind: pvBool, boo: boolVals[param.Name]})
		case param.Type == "bytes":
			if isConstructor {
				// (v||"").split("").map(charCodeAt): UTF-16 code units;
				// an empty value stays an empty array (truthy in JS).
				units := utf16.Encode([]rune(textVals[param.Name]))
				arr := make([]int, len(units))
				for i, u := range units {
					arr[i] = int(u)
				}
				p.set(param.Name, pv{kind: pvIntArray, arr: arr})
			} else {
				// atob(v||'') || false: empty or invalid → false.
				if raw, err := base64.StdEncoding.DecodeString(textVals[param.Name]); err == nil && len(raw) > 0 {
					p.set(param.Name, pv{kind: pvBinary, str: string(raw)})
				} else {
					p.set(param.Name, pv{kind: pvBool, boo: false})
				}
			}
		default:
			assignValue(p, param, textVals, boolVals)
		}
	}
	return p.marshalIndent()
}

func (p *playground) marshalIndent() string {
	if len(p.entries) == 0 {
		return "{}"
	}
	var b strings.Builder
	b.WriteString("{\n")
	for i, e := range p.entries {
		b.WriteString("  ")
		b.WriteString(quoteJSON(e.key))
		b.WriteString(": ")
		b.WriteString(e.val.json())
		if i != len(p.entries)-1 {
			b.WriteString(",")
		}
		b.WriteString("\n")
	}
	b.WriteString("}")
	return b.String()
}

func (v pv) json() string {
	switch v.kind {
	case pvNull:
		return "null"
	case pvNumber:
		return marshalFloat(v.num)
	case pvString:
		return quoteJSON(v.str)
	case pvBool:
		if v.boo {
			return "true"
		}
		return "false"
	case pvIntArray:
		if len(v.arr) == 0 {
			return "[]"
		}
		var b strings.Builder
		b.WriteString("[\n")
		for i, n := range v.arr {
			b.WriteString("    ")
			b.WriteString(marshalFloat(float64(n)))
			if i != len(v.arr)-1 {
				b.WriteString(",")
			}
			b.WriteString("\n")
		}
		b.WriteString("  ]")
		return b.String()
	case pvBinary:
		return quoteJSON(v.str)
	}
	return "null"
}

// quoteJSON encodes s as a JSON string the way JSON.stringify does
// (no HTML escaping).
func quoteJSON(s string) string {
	var buf bytes.Buffer
	enc := json.NewEncoder(&buf)
	enc.SetEscapeHTML(false)
	_ = enc.Encode(s)
	return strings.TrimSuffix(buf.String(), "\n")
}

func marshalFloat(f float64) string {
	b, err := json.Marshal(f)
	if err != nil {
		return "null"
	}
	return string(b)
}
