package uiapp

import (
	"fmt"
	"io/fs"
	"math/rand"
	"sort"
	"time"

	"github.com/egoist/mygo"
	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"
	"github.com/egoist/mygo/ui/markdown"

	"github.com/tjhorner/schema.tl/internal/schema"
)

// App is the application model: the loaded schema, the router and the
// signals the views share.
type App struct {
	Schema *schema.Schema
	Router *ui.Router

	win *mygo.Window

	// Hero search (home page).
	search        *ui.Signal[string] // typed term
	placeholder   *ui.Signal[string] // rotating placeholder (random method)
	typeaheadOpen *ui.Signal[bool]
	selected      *ui.Signal[int] // selected typeahead row

	// Home listing pagination: how many names each column shows,
	// grown by a page ("more" or a pull-up at the list's end).
	visibleMethods *ui.Signal[int]
	visibleConstrs *ui.Signal[int]
	visibleTypes   *ui.Signal[int]

	// The window's maximized state, followed by the maximize button's
	// icon.
	maximized *ui.Signal[bool]

	// Alphabetical name lists for the home columns (the web app's
	// orderBy filters).
	methodsSorted []string
	constrSorted  []string
	typesSorted   []string

	// Assets.
	searchIcon   *ui.SVG
	downloadIcon *ui.SVG
	plane        *ui.Bitmap

	// The title-bar window controls' glyphs, drawn white over the blue.
	minIcon     *ui.SVG
	maxIcon     *ui.SVG
	restoreIcon *ui.SVG
	closeIcon   *ui.SVG

	// Export payloads and markdown options are set in New/View.
	schemaJSON []byte
	schemaTL   []byte
	mdOpts     *markdown.Options

	placeholderTimer bool
}

// New builds the app model from a loaded schema. resources is the
// embedded resources tree (schema.json, schema.tl, img/...).
func New(sch *schema.Schema, resources fs.FS) (*App, error) {
	app := &App{
		Schema:         sch,
		Router:         ui.NewRouter("/"),
		search:         ui.NewSignal(""),
		placeholder:    nil, // set below
		typeaheadOpen:  ui.NewSignal(false),
		selected:       ui.NewSignal(0),
		visibleMethods: ui.NewSignal(listingStart),
		visibleConstrs: ui.NewSignal(listingStart),
		visibleTypes:   ui.NewSignal(listingStart),
		maximized:      ui.NewSignal(false),
	}
	// Crossfade pages into each other, so a navigation never shows the
	// window under the router: the page going out covers the one coming
	// in through the whole transition.
	app.Router.Transition = ui.PageMatch
	app.placeholder = ui.NewSignal(app.randomMethodName())

	app.methodsSorted = append([]string(nil), sch.MethodNames()...)
	sort.Strings(app.methodsSorted)
	app.constrSorted = append([]string(nil), sch.PredicateNames()...)
	sort.Strings(app.constrSorted)
	app.typesSorted = make([]string, len(sch.Types))
	for i, t := range sch.Types {
		app.typesSorted[i] = t.Name
	}
	sort.Strings(app.typesSorted)

	var err error
	if app.schemaJSON, err = fs.ReadFile(resources, "schema.json"); err != nil {
		return nil, fmt.Errorf("read schema.json: %w", err)
	}
	if app.schemaTL, err = fs.ReadFile(resources, "schema.tl"); err != nil {
		return nil, fmt.Errorf("read schema.tl: %w", err)
	}
	if app.searchIcon, err = ui.ParseSVG(mustRead(resources, "img/ic_search_black_24px.svg")); err != nil {
		return nil, fmt.Errorf("parse search icon: %w", err)
	}
	if app.downloadIcon, err = ui.ParseSVG(mustRead(resources, "img/ic_cloud_download_white_24px.svg")); err != nil {
		return nil, fmt.Errorf("parse download icon: %w", err)
	}
	if app.plane, err = ui.DecodeBitmap(mustRead(resources, "img/telegram-plane.png")); err != nil {
		return nil, fmt.Errorf("decode plane image: %w", err)
	}
	app.minIcon = ui.MustParseSVG([]byte(svgMinimize))
	app.maxIcon = ui.MustParseSVG([]byte(svgMaximize))
	app.restoreIcon = ui.MustParseSVG([]byte(svgRestore))
	app.closeIcon = ui.MustParseSVG([]byte(svgClose))
	return app, nil
}

// The window-control glyphs, stroked in the element's text color so
// they draw white over the blue bar.
const (
	svgMinimize = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect x="0" y="4.5" width="10" height="1" fill="currentColor"/></svg>`
	svgMaximize = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect x="0.5" y="0.5" width="9" height="9" fill="none" stroke="currentColor" stroke-width="1"/></svg>`
	svgRestore  = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect x="2.5" y="0.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1"/><rect x="0.5" y="2.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1"/></svg>`
	svgClose    = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M0 0l10 10M10 0L0 10" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>`
)

func mustRead(fsys fs.FS, name string) []byte {
	b, err := fs.ReadFile(fsys, name)
	if err != nil {
		panic(err)
	}
	return b
}

// Run opens the application window; call from mygo.App.WhenReady.
func (app *App) Run() {
	app.win = mygo.NewWindow(mygo.WindowOptions{
		Title:         "TL-Schema Explorer",
		TitleBarStyle: mygo.TitleBarHidden, // the header draws under the controls
		// The header draws its own circular window controls, so the
		// system's rectangular ones hide.
		HideWindowButtons: true,
		Width:             1100,
		Height:            810,
		MinWidth:          700,
		MinHeight:         500,
		Content:           ui.View(app.View),
	})
	// The maximize button's icon follows the window's state.
	app.win.OnMaximize(func() { app.maximized.Set(true) })
	app.win.OnUnmaximize(func() { app.maximized.Set(false) })
}

// View is the window's view: the header above the router's pages.
func (app *App) View() {
	// Window title follows the route title, as the web app's <title> did:
	// "name // TL-Schema Explorer" on detail pages.
	ui.Watch(app.Router.Title, func(v, _ string) {
		if app.win != nil {
			app.win.SetTitle(v)
		}
	})

	// Markdown options matching the web typography: documentation blocks
	// in the schema's docs/ tree. The theme is read once on purpose: the
	// app never switches the window's theme.
	app.mdOpts = ui.Untrack(func() *markdown.Options {
		theme := markdown.DefaultTheme(ui.Current().Theme())
		theme.Text = colText
		theme.Link = colLink
		return &markdown.Options{Theme: theme}
	})

	// Rotate the hero placeholder through method names every 5 seconds,
	// as the web app's setInterval did.
	app.rotatePlaceholder()

	ui.Column().Style(s.Width(s.Fill), s.Height(s.Fill), s.Background(colBg)).Children(func() {
		app.header(ui.Current().TitleBar())
		app.Router.View(app.page)
	})
}

func (app *App) rotatePlaceholder() {
	if app.placeholderTimer {
		return
	}
	app.placeholderTimer = true
	var tick func()
	tick = func() {
		app.placeholder.Set(app.randomMethodName())
		ui.Current().After(5*time.Second, tick)
	}
	ui.Current().After(5*time.Second, tick)
}

// randomMethodName returns a random method name for the hero input's
// placeholder, as the web app picked one per page load and every 5s.
func (app *App) randomMethodName() string {
	names := app.Schema.MethodNames()
	return names[rand.Intn(len(names))]
}

// page routes the router's pages, as the web app's $routeProvider did.
func (app *App) page(r *ui.Route) {
	switch {
	case r.Match("/"):
		r.Title("TL-Schema Explorer")
		app.home()
	case r.Match("/method/{name}"):
		if m := app.Schema.FindMethod(r.Param("name")); m != nil {
			r.Title(m.Method + " // TL-Schema Explorer")
			app.methodPage(m)
		} else {
			r.Title("TL-Schema Explorer")
			app.home()
		}
	case r.Match("/constructor/{predicate}"):
		if c := app.Schema.FindConstructor(r.Param("predicate")); c != nil {
			r.Title(c.Predicate + " // TL-Schema Explorer")
			app.constructorPage(c)
		} else {
			r.Title("TL-Schema Explorer")
			app.home()
		}
	case r.Match("/type/{name}"):
		if t := app.Schema.FindType(r.Param("name")); t != nil {
			r.Title(t.Name + " // TL-Schema Explorer")
			app.typePage(t)
		} else {
			r.Title("TL-Schema Explorer")
			app.home()
		}
	default:
		r.Title("TL-Schema Explorer")
		app.home()
	}
}
