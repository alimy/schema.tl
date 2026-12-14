package uiapp

import (
	"fmt"

	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"

	"github.com/tjhorner/schema.tl/internal/schema"
)

// home renders the home page: the blue hero with the search bar and its
// typeahead above the three-column index, every column a virtualized
// list scrolling its own rows.
func (app *App) home() {
	ui.Column().Style(s.Width(s.Fill), s.Grow(1)).Children(func() {
		app.hero()
		app.listings()
	})
}

// hero renders the blue hero with the big search bar.
func (app *App) hero() {
	ui.Column().Style(heroStyle).Children(func() {
		ui.Text("Search for Telegram API methods, constructors, and types").Style(heroTitleSt)
		app.heroSearch()
	})
}

// heroSearch renders the search input with the typeahead dropdown
// overlaying its bottom edge, as the web app's .hero-input did.
func (app *App) heroSearch() {
	// The input container: the text field with the search icon inside
	// its left padding, and the dropdown overlapping it from below.
	ui.Column().Style(s.Width(500), s.Align(s.Start)).Children(func() {
		ui.TextInput(app.search).
			Placeholder(app.placeholder).
			OnChange(app.searchChanged).
			OnTextKey(app.searchKey).
			OnFocus(func(focused bool) {
				if focused {
					app.typeaheadOpen.Set(true) // ng-focus opened the typeahead
				}
			}).
			Style(s.Width(s.Fill), s.FontSize(17), s.Padding(10, 10, 10, 40),
				s.Background(colWhite), s.Radius(10), s.TextColor(colText),
				s.BorderWidth(0),
				s.Shadow(s.BoxShadow{Y: 3, Blur: 6, Color: s.RGBA(0, 0, 0, 0.16)},
					s.BoxShadow{Y: 3, Blur: 6, Color: s.RGBA(0, 0, 0, 0.23)}),
				s.ZIndex(10)).
			Label("Search the schema")

		// The search icon sits inside the input's left padding,
		// click-through like a CSS background image.
		ui.Icon(app.searchIcon).Style(s.Position(s.Absolute), s.Left(13), s.Top(12),
			s.FontSize(20), s.TextColor(s.Hex("#000000"))).IgnoreInput(true)

		// The typeahead dropdown.
		ui.Show(app.typeaheadOpen, func() {
			app.typeahead()
		})
	})
}

// typeahead renders the dropdown of search results, its selected row
// following the arrow keys.
func (app *App) typeahead() {
	ui.Box().Style(typeaheadSt).Children(func() {
		ui.List(app.typeaheadResults, func(r schema.SearchResult) string {
			return r.Kind + "/" + r.Name
		}, func(r schema.SearchResult, row ui.ListRow) {
			ui.Row().Style(s.Align(s.Center), s.Gap(5), s.Padding(15, 10),
				s.Cursor(s.CursorPointer),
				s.When(func() bool { return row.Index() == app.selected.Get() },
					s.Background(colSelected))).
				OnClick(func() { app.goToResult(r) }).
				Children(func() {
					badge(r.Kind, 20, 14)
					ui.Text(r.Name).Style(s.FontSize(16), s.TextColor(colText))
				})
		}).Style(s.Width(s.Fill))
	})
}

// typeaheadResults computes the dropdown's items: the search results
// capped at 50, as the web app's limitTo:50 did; an empty term lists
// nothing. The dropdown shows six rows and scrolls through the rest.
func (app *App) typeaheadResults() []schema.SearchResult {
	term := app.search.Get()
	if term == "" {
		return nil
	}
	results := app.Schema.Search(term)
	if len(results) > 50 {
		results = results[:50]
	}
	return results
}

// searchChanged reacts to typing in the hero input: reset the selection
// and show the dropdown (the web app's updateSearchResults).
func (app *App) searchChanged() {
	app.selected.Set(0)
	app.typeaheadOpen.Set(true)
}

// searchKey handles the arrow keys and Enter in the hero input, as the
// web app's my-arrow-up/my-arrow-down/my-enter directives did. The
// selection is capped at 100 as the web app capped it, though only 50
// results show; Enter past the end of the results did nothing visible
// in the web app either.
func (app *App) searchKey(k ui.TextKey) bool {
	switch k.Key {
	case ui.KeyUp:
		if sel := app.selected.Get(); sel > 0 {
			app.selected.Set(sel - 1)
		}
		return true
	case ui.KeyDown:
		if sel := app.selected.Get(); sel < 100 {
			app.selected.Set(sel + 1)
		}
		return true
	case ui.KeyEnter:
		results := app.typeaheadResults()
		if sel := app.selected.Get(); sel < len(results) {
			app.goToResult(results[sel])
		}
		return true
	}
	return false
}

// goToResult navigates to a search result and resets the home search, so
// that returning to the home page shows a fresh page, as the web app's
// re-created views did.
func (app *App) goToResult(r schema.SearchResult) {
	app.typeaheadOpen.Set(false)
	app.search.Set("")
	app.selected.Set(0)
	app.Router.Push("/" + r.Kind + "/" + r.Name)
}

// listings renders the three-column index of method, constructor and
// type names, the columns filling the page under the hero.
func (app *App) listings() {
	ui.Row().Style(s.Of(listingStyle, s.Grow(1), s.Align(s.Stretch), s.Gap(30))).Children(func() {
		app.listingColumn("METHODS", "Methods", app.methodsSorted, app.visibleMethods, "/method/")
		app.listingColumn("CONSTRUCTORS", "Constructors", app.constrSorted, app.visibleConstrs, "/constructor/")
		app.listingColumn("TYPES", "Types", app.typesSorted, app.visibleTypes, "/type/")
	})
}

// How many names a listing column starts with, and how many each
// "more" click or pull-up at the list's end adds.
const (
	listingStart = 10
	listingPage  = 50
)

// moreRow is the sentinel list item that closes a listing column: the
// "more" link revealing the next page of names. A NUL can't start a
// schema name, so it never clashes with one.
const moreRow = "\x00more"

// listingColumn renders one of the three index columns: a heading
// hovering which tells how many names it holds, and a virtualized list
// of the first names alphabetically that grows by a page every
// pull-up at its end or "more" click. The list, not a For over every
// name, keeps the page and the accessibility tree small however many
// rows show: thousands of links in the tree froze the window for
// seconds on click and on every return to the page, to the point the
// system offered to force-quit the app.
func (app *App) listingColumn(title, plural string, names []string, visible *ui.Signal[int], prefix string) {
	var list *ui.ListElement[string, string]
	col := ui.Column().Style(s.Width(s.Fill), s.Height(s.Fill), s.Align(s.Start))
	col.Children(func() {
		ui.Text(title).Style(colHeadingSt).
			Tooltip(fmt.Sprintf("%d %s", len(names), plural))

		list = ui.List(func() []string {
			n := min(visible.Get(), len(names))
			items := append([]string(nil), names[:n]...)
			if n < len(names) {
				items = append(items, moreRow)
			}
			return items
		}, func(name string) string { return name }, func(name string, row ui.ListRow) {
			if name == moreRow {
				ui.Link("more...", "").Style(moreRowSt).OnClick(func() {
					visible.Set(min(visible.Get()+listingPage, len(names)))
				})
				return
			}
			// A name wider than the column is cut with an ellipsis, and
			// hovering it shows the whole name by it; a click opens its
			// page as before.
			ui.Link(name, prefix+name).
				Style(s.Of(listItemSt, s.Width(s.Fill), s.MaxLines(1), s.Ellipsis("…"))).
				TooltipTruncated()
		}).Style(s.Of(s.Width(s.Fill), s.Grow(1)))
	})
	// A pull-up at the list's end loads the next page: the list takes
	// the wheel while it can still scroll, so this hears only the
	// wheel it left at its end, the down-roll that pulls for more.
	col.OnScroll(func(ev ui.ScrollEvent) bool {
		if ev.DY > 0 && list != nil && list.AtEnd() && visible.Get() < len(names) {
			visible.Set(min(visible.Get()+listingPage, len(names)))
		}
		return false
	})
}

// badge renders the colored kind square (C, M or T) the web app drew
// with CSS ::before pseudo-elements: box×box DIPs with a font-size
// letter. The parent row centers it beside its text.
func badge(kind string, box, font float32) {
	ui.Box().Style(s.Width(box), s.Height(box), s.Radius(3),
		s.Background(badgeColor(kind)), s.Align(s.Center), s.Justify(s.Center),
		s.NoShrink(true)).Children(func() {
		ui.Text(badgeLetter(kind)).Style(s.FontSize(font), s.TextColor(colWhite))
	})
}

func badgeLetter(kind string) string {
	switch kind {
	case schemaKindMethod:
		return "M"
	case schemaKindType:
		return "T"
	}
	return "C"
}
