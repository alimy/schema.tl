package uiapp

import (
	"strings"

	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"
	"github.com/egoist/mygo/ui/markdown"

	"github.com/tjhorner/schema.tl/internal/schema"
)

// methodPage renders a method's detail page: title with its hex id and
// M badge, documentation, the parameters table with live inputs, the
// return type link and the playground example.
func (app *App) methodPage(m *schema.Method) {
	app.detail(schema.KindMethod, m.Method, m.ID, m.Params, m.Type,
		"Parameters", "Returns", "This method has no fields.",
		func() string { return app.Schema.Doc("methods", m.Method) })
}

// constructorPage renders a constructor's detail page: title with its
// hex id and C badge, documentation, the fields table with live inputs,
// the constructed type link and the playground example.
func (app *App) constructorPage(c *schema.Constructor) {
	app.detail(schema.KindConstructor, c.Predicate, c.ID, c.Params, c.Type,
		"Fields", "Constructs", "This constructor has no fields.",
		func() string { return app.Schema.Doc("constructors", c.Predicate) })
}

// typePage renders a type's detail page: title with its T badge and the
// table of its constructors.
func (app *App) typePage(t *schema.TypeEntry) {
	ui.ScrollView().Style(s.Width(s.Fill), s.Grow(1)).Children(func() {
		ui.Column().Style(pageStyle, s.Align(s.Start)).Children(func() {
			app.pageTitle(schemaKindType, t.Name)
			ui.Text("Constructors").Style(h2Style)
			app.constructorTable(t.Constructors)
		})
	})
}

// detail renders the shared layout of method and constructor pages.
func (app *App) detail(kind, name string, id int64, params []schema.Param, resultType, tableTitle, returnsWord, emptyText string, doc func() string) {
	isMethod := kind == schema.KindMethod

	// One signal per input, read by the playground binding.
	textSigs := map[string]*ui.Signal[string]{}
	boolSigs := map[string]*ui.Signal[bool]{}
	for _, p := range params {
		switch schema.InputKindOf(p.Type) {
		case schema.InputCheckbox:
			boolSigs[p.Name] = ui.NewSignal(false)
		case schema.InputText, schema.InputNumber:
			textSigs[p.Name] = ui.NewSignal("")
		}
	}

	// The playground output, recomputed as any input changes.
	playground := func() string {
		textVals := make(map[string]string, len(textSigs))
		for n, sig := range textSigs {
			textVals[n] = sig.Get()
		}
		boolVals := make(map[string]bool, len(boolSigs))
		for n, sig := range boolSigs {
			boolVals[n] = sig.Get()
		}
		return schema.BuildExample(kind, name, params, textVals, boolVals)
	}

	ui.ScrollView().Style(s.Width(s.Fill), s.Grow(1)).Children(func() {
		ui.Column().Style(pageStyle, s.Align(s.Start)).Children(func() {
			app.pageTitle(kind, name+"#"+schema.ToHex(id))

			if d := doc(); d != "" {
				markdown.View(d, app.mdOpts)
			}

			ui.Text(tableTitle).Style(h2Style)
			if len(params) == 0 {
				ui.Text(emptyText).Style(s.TextColor(colText), s.FontSize(16))
			} else {
				app.paramsTable(params, textSigs, boolSigs, isMethod)
			}

			// "Returns <link>" / "Constructs <link>".
			ui.RichText(func() {
				ui.Text(returnsWord+" ").Style(s.FontSize(20), s.FontWeight(s.Bold), s.TextColor(colText))
				ui.Link(resultType, "/type/"+schema.ActualType(resultType)).
					Style(s.Of(s.TextColor(colLink), s.FontSize(20), s.FontWeight(s.Bold)))
			}).Style(s.MarginTop(24), s.MarginBottom(8))

			ui.Text("Example (beta)").Style(h2Style)
			if len(params) > 0 {
				ui.Text("Type values in the table above to update the example below.").
					Style(s.TextColor(colText), s.FontSize(16), s.MarginBottom(10))
			}
			ui.RichText(func() {
				ui.Text("You can use this example in the API Playground at ").
					Style(s.TextColor(colText), s.FontSize(16))
				ui.Link("Telegram for Devs", "https://web.telegram.org/z/").
					Style(s.Of(s.TextColor(colLink), s.FontSize(16)))
				ui.Text(". ").Style(s.TextColor(colText), s.FontSize(16))
				ui.Text("Please note").Style(s.Of(s.TextColor(colText), s.FontSize(16), s.FontWeight(s.Bold)))
				ui.Text(" that only primitive types (such as numbers and strings) are supported. You will need to go to other constructors' pages to build them.").
					Style(s.TextColor(colText), s.FontSize(16))
			}).Style(s.MarginBottom(14))

			app.codeBlock(playground)
		})
	})
}

// pageTitle renders the h1: the kind badge beside the monospace title,
// centered on the title's line with the web app's 10px gap.
func (app *App) pageTitle(kind, title string) {
	ui.Row().Style(s.Align(s.Center), s.Gap(10), s.MarginBottom(10)).Children(func() {
		badge(kind, 30, 22)
		ui.Text(title).Style(titleStyle)
	})
}

// paramsTable renders the Name/Type/Value table with a live input per
// parameter, mirroring the web app's input types: a number field for
// int/long/#/double, a check box for Bool and a text field for
// string/bytes; other types have no input. On method pages the flags
// parameter's input is hidden, as the web app's ng-show did.
func (app *App) paramsTable(params []schema.Param, textSigs map[string]*ui.Signal[string], boolSigs map[string]*ui.Signal[bool], isMethod bool) {
	ui.Box().Style(s.Width(s.Fill), s.Columns(s.Tracks(s.FitContent(), s.FitContent(), s.Fr(1)))).Children(func() {
		// Header row.
		tableCell("Name", thStyle)
		tableCell("Type", thStyle)
		tableCell("Value", thStyle)

		for _, p := range params {
			name := p.Type
			tableCell(p.Name, tdStyle)
			tableCellLink(p.Type, "/type/"+schema.ActualType(p.Type))
			tableCellValue(name, func() {
				if isMethod && p.Name == "flags" {
					return // ng-show="param.name !== 'flags'"
				}
				switch schema.InputKindOf(p.Type) {
				case schema.InputCheckbox:
					ui.Checkbox(boolSigs[p.Name], "").Label(p.Name)
				case schema.InputText, schema.InputNumber:
					ui.TextInput(textSigs[p.Name]).
						Style(inputStyle, s.MaxWidth(220), s.FontSize(16)).
						Label(p.Name)
				}
			})
		}
	})
}

// tableCell renders one grid cell of a table holding plain text.
func tableCell(text string, st s.Attr) {
	ui.Box().Style(st).Children(func() {
		ui.Text(text).Style(s.FontSize(16))
	})
}

// tableCellValue renders one grid cell wrapping extra content.
func tableCellValue(_ string, content func()) {
	ui.Box().Style(tdStyle).Children(content)
}

// tableCellLink renders a table cell whose text links somewhere.
func tableCellLink(text, url string) {
	ui.Box().Style(tdStyle).Children(func() {
		ui.Link(text, url).Style(s.Of(s.TextColor(colLink), s.FontSize(16)))
	})
}

// constructorTable renders the single-column table of a type's
// constructors.
func (app *App) constructorTable(predicates []string) {
	ui.Box().Style(s.Width(s.Fill), s.Columns(s.Tracks(s.Fr(1)))).Children(func() {
		tableCell("Predicate", thStyle)
		for _, p := range predicates {
			tableCellLink(p, "/constructor/"+p)
		}
	})
}

// codeBlock renders the playground JSON in the Visual Studio 2015 dark
// theme, recoloring its lines as the output changes.
func (app *App) codeBlock(playground func() string) {
	ui.Box().Style(codeBlockSt).Children(func() {
		ui.Dynamic(func() {
			for _, line := range strings.Split(playground(), "\n") {
				ui.RichText(func() {
					codeLine(line)
				}).Style(s.TextColor(colCodeText), s.NoWrap(true), s.LineHeight(1.4))
			}
		})
	})
}

// codeLine colors one line of playground JSON: keys light blue, strings
// orange, numbers green and true/false/null blue, as the vs2015 theme
// did. Leading spaces render as text, keeping the two-space indents of
// JSON.stringify's output.
func codeLine(line string) {
	trimmed := strings.TrimLeft(line, " ")
	if trimmed == "" {
		ui.Text(" ")
		return
	}
	if n := len(line) - len(trimmed); n > 0 {
		ui.Text(strings.Repeat(" ", n))
	}
	if strings.HasPrefix(trimmed, "\"") {
		if idx := strings.Index(trimmed, "\": "); idx >= 0 {
			ui.Text(trimmed[:idx+1]).Style(s.TextColor(colCodeKey))
			ui.Text(": ").Style(s.TextColor(colCodeText))
			codeValue(trimmed[idx+3:])
			return
		}
	}
	codeValue(trimmed)
}

// codeValue colors a JSON value fragment, dropping its trailing comma
// back onto the default color.
func codeValue(v string) {
	comma := ""
	if strings.HasSuffix(v, ",") {
		comma = ","
		v = v[:len(v)-1]
	}
	color := colCodeText
	switch {
	case v == "":
	case v[0] == '"':
		color = colCodeStr
	case v[0] >= '0' && v[0] <= '9' || v[0] == '-':
		color = colCodeNum
	case v == "true" || v == "false" || v == "null":
		color = colCodeLit
	}
	ui.Text(v).Style(s.TextColor(color))
	if comma != "" {
		ui.Text(",").Style(s.TextColor(colCodeText))
	}
}
