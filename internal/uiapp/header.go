package uiapp

import (
	s "github.com/egoist/mygo/style"
	"github.com/egoist/mygo/ui"

	"github.com/tjhorner/schema.tl/internal/schema"
)

// header renders the blue top bar: the app name linking home, the
// schema.json / schema.tl downloads and the global search box the web
// app showed everywhere but the home page. The window has its system
// title bar hidden (TitleBarHidden) and its system window buttons
// hidden too (HideWindowButtons), so the header is the title bar: a
// top band with the circular back/forward navigation at the left and
// the circular window controls at the right, the content below, and
// all of it drags the window.
func (app *App) header(bar ui.Reader[ui.TitleBar]) {
	ui.Column().Style(headerStyle).DragWindow().Children(func() {
		// The title-bar band: back and forward at the left, the window
		// controls at the right (the room the system's took, had they
		// shown, kept clear by the dynamic padding).
		ui.Row().Style(s.Dynamic(func() s.Attr {
			b := bar.Get()
			return s.Of(s.Width(s.Fill), s.Height(max(b.Height, 32)),
				s.Align(s.Center), s.Padding(0, b.Right+8, 0, b.Left+8))
		})).Children(func() {
			ui.BackButton(app.Router).Style(navButtonStyle, s.MarginLeft(4))
			ui.ForwardButton(app.Router).Style(navButtonStyle)

			ui.Row().Style(s.Grow(1), s.Align(s.Center), s.Justify(s.End), s.Gap(6)).Children(func() {
				app.windowButton("Minimize", windowButtonStyle, app.minIcon, func() { app.win.Minimize() })
				app.maximizeButton()
				app.windowButton("Close", windowCloseStyle, app.closeIcon, func() { app.win.Close() })
			})
		})

		ui.Row().Style(s.Padding(0, 20, 20, 20)).Children(func() {
			ui.Row().Style(headerInner).Children(func() {
				// "TL-Schema Explorer (Layer 233)" with the plane icon,
				// bold white, linking home.
				ui.Row().Style(s.Align(s.Center), s.Gap(10), s.Cursor(s.CursorPointer)).OnClick(func() {
					app.Router.Push("/")
				}).Children(func() {
					ui.Image(app.plane).Style(s.Width(20), s.Height(20)).IgnoreInput(true)
					ui.Textf("TL-Schema Explorer (Layer %d)", schema.Layer).
						Style(s.TextColor(colWhite), s.FontWeight(s.Bold), s.FontSize(16))
				})

				// Right side: the downloads.
				ui.Row().Style(s.Grow(1), s.Align(s.Center), s.Justify(s.End), s.Gap(15)).Children(func() {
					app.downloadLink("schema.json")
					app.downloadLink("schema.tl")
				})
			})
		})
	})
}

// windowButton renders one of the circular title-bar window controls:
// a 28×28 round button with a white glyph, the close button washing
// red on hover and press.
func (app *App) windowButton(label string, st s.Attr, icon *ui.SVG, onClick func()) {
	ui.ButtonBase().Label(label).Tooltip(label).OnClick(onClick).
		Style(s.Of(st, s.Cursor(s.CursorPointer))).
		Children(func() { ui.Icon(icon).Style(s.Width(10), s.Height(10)) })
}

// maximizeButton renders the maximize/restore control, its glyph
// following the window's state.
func (app *App) maximizeButton() {
	ui.ButtonBase().Label("Maximize").Tooltip("Maximize").OnClick(func() {
		if app.maximized.Get() {
			app.win.Unmaximize()
		} else {
			app.win.Maximize()
		}
	}).Style(s.Of(windowButtonStyle, s.Cursor(s.CursorPointer))).Children(func() {
		ui.Show(app.maximized, func() {
			ui.Icon(app.restoreIcon).Style(s.Width(10), s.Height(10))
		})
		ui.Show(func() bool { return !app.maximized.Get() }, func() {
			ui.Icon(app.maxIcon).Style(s.Width(10), s.Height(10))
		})
	})
}

// downloadLink renders one of the header's download links, which open a
// native save dialog exporting the embedded schema files.
func (app *App) downloadLink(name string) {
	ui.Row().Style(s.Align(s.Center), s.Gap(6), s.Cursor(s.CursorPointer)).OnClick(func() {
		app.exportSchema(name)
	}).Children(func() {
		ui.Icon(app.downloadIcon).Style(s.FontSize(20))
		ui.Text(name).Style(s.TextColor(colWhite), s.FontSize(16))
	})
}
