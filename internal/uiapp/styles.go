// Package uiapp is the native mygo UI of TL-Schema Explorer, mirroring
// the layout, colors and interactions of the original AngularJS web app
// (legacy/css/styles.css, legacy/js/app.js).
package uiapp

import (
	s "github.com/egoist/mygo/style"
)

// Colors from legacy/css/styles.css.
var (
	colTopbar   = s.Hex("#2CA5E0") // header and hero background
	colBg       = s.Hex("#F5F5F5") // page background
	colText     = s.Hex("#212121") // body text
	colLink     = s.Hex("#1E88E5") // links
	colBorder   = s.Hex("#BDBDBD") // table cell borders
	colSelected = s.Hex("#E0E0E0") // selected typeahead row
	colHeading  = s.Hex("#424242") // listing column headings
	colBlack    = s.Hex("#000000") // listing column headings' text
	colWhite    = s.Hex("#FFFFFF")

	colConstructor = s.Hex("#ef5350") // C badge
	colMethod      = s.Hex("#66BB6A") // M badge
	colType        = s.Hex("#29B6F6") // T badge

	// Playground code block: a white card like the rest of the page, with
	// the Visual Studio 2015 light palette for the syntax colors.
	colCodeBg   = s.Hex("#FFFFFF")
	colCodeKey  = s.Hex("#0451A5") // JSON keys, dark blue
	colCodeStr  = s.Hex("#A31515") // strings, dark red
	colCodeNum  = s.Hex("#098658") // numbers, dark green
	colCodeLit  = s.Hex("#0000FF") // true/false/null, blue
	colCodeText = s.Hex("#1E1E1E") // punctuation and plain text
)

// Fonts the web app asked for.
const (
	fontMono = "Fira Mono"
)

// Shared style bundles.
var (
	headerStyle = s.Of(s.Width(s.Fill), s.Background(colTopbar)) // padding is dynamic: the window controls' room (header)
	headerInner = s.Of(s.MaxWidth(1100), s.Width(s.Fill), s.Align(s.Center))

	// The circular title-bar buttons: 28×28 with a 14 radius over the
	// blue bar, white glyphs, a faint white wash when hovered or
	// pressed, dimmed glyphs when disabled. The close button washes red.
	navButtonStyle = s.Of(s.Width(28), s.Height(28), s.Radius(14), s.Padding(0),
		s.Background(s.Transparent), s.BorderWidth(0), s.TextColor(colWhite),
		s.Align(s.Center), s.Justify(s.Center),
		s.Hover(s.Background(s.RGBA(255, 255, 255, 0.15))),
		s.Pressed(s.Background(s.RGBA(255, 255, 255, 0.25))))

	windowButtonStyle = s.Of(s.Width(28), s.Height(28), s.Radius(14), s.Padding(0),
		s.Background(s.Transparent), s.BorderWidth(0), s.TextColor(colWhite),
		s.Align(s.Center), s.Justify(s.Center),
		s.Hover(s.Background(s.RGBA(255, 255, 255, 0.15))),
		s.Pressed(s.Background(s.RGBA(255, 255, 255, 0.25))))

	windowCloseStyle = s.Of(s.Width(28), s.Height(28), s.Radius(14), s.Padding(0),
		s.Background(s.Transparent), s.BorderWidth(0), s.TextColor(colWhite),
		s.Align(s.Center), s.Justify(s.Center),
		s.Hover(s.Background(s.Hex("#E8112D"))),
		s.Pressed(s.Background(s.Hex("#C42B1C"))))

	// The hero paints above the listings that follow it in the scroll:
	// the typeahead, floating out of the hero, must not be painted under
	// them.
	// The hero paints above the listings that follow it in the page:
	// the typeahead, floating out of the hero, must not be painted under
	// them.
	heroStyle   = s.Of(s.Width(s.Fill), s.Background(colTopbar), s.Padding(100, 0), s.Align(s.Center), s.ZIndex(10))
	heroTitleSt = s.Of(s.FontSize(21), s.TextColor(colWhite), s.MarginBottom(40))
	heroInputSt = s.Of(s.Width(500), s.Background(colWhite), s.Radius(10),
		s.Shadow(s.BoxShadow{Y: 3, Blur: 6, Color: s.RGBA(0, 0, 0, 0.16)},
			s.BoxShadow{Y: 3, Blur: 6, Color: s.RGBA(0, 0, 0, 0.23)}))
	// The typeahead floats over the page below the input, overlapping
	// the input's bottom rounding by 10, pushing nothing down: six rows
	// tall (plus the padding), scrolling through any more.
	typeaheadSt = s.Of(s.Width(500), s.Position(s.Absolute), s.Top(32), s.Left(0),
		s.ZIndex(20), s.Background(colWhite), s.TextColor(colText),
		s.Radius(0, 0, 10, 10), s.MaxHeight(310), s.PaddingTop(10),
		s.Shadow(s.BoxShadow{Y: 3, Blur: 6, Color: s.RGBA(0, 0, 0, 0.16)},
			s.BoxShadow{Y: 4, Blur: 3, Color: s.RGBA(0, 0, 0, 0.23)}))

	listingStyle = s.Of(s.MaxWidth(900), s.Width(s.Fill), s.MarginX(s.AutoMargin), s.MarginTop(30), s.MarginBottom(60))
	// The listing column headings: the heaviest weight there is, black.
	colHeadingSt = s.Of(s.FontSize(17), s.FontWeight(s.Black), s.TextColor(colBlack), s.MarginBottom(12))
	listItemSt   = s.Of(s.TextColor(colLink), s.FontSize(16), s.MarginBottom(8))
	moreRowSt    = s.Of(s.TextColor(colLink), s.FontSize(16), s.FontWeight(s.Bold), s.MarginBottom(8))

	pageStyle = s.Of(s.MaxWidth(1100), s.Width(s.Fill), s.MarginX(s.AutoMargin),
		s.MarginY(24), s.PaddingX(24))
	titleStyle = s.Of(s.Font(fontMono), s.FontSize(32), s.FontWeight(s.Bold), s.TextColor(colText), s.Align(s.Center))
	h2Style    = s.Of(s.FontSize(24), s.FontWeight(s.Bold), s.TextColor(colText), s.MarginTop(32), s.MarginBottom(16))
	h3Style    = s.Of(s.FontSize(20), s.FontWeight(s.Bold), s.TextColor(colText), s.MarginTop(20), s.MarginBottom(10))

	thStyle = s.Of(s.Padding(10), s.FontWeight(s.Bold), s.TextColor(colText))
	tdStyle = s.Of(s.Padding(10), s.TextColor(colText), s.BorderWidth(s.Pad(1, 0, 0, 0)), s.BorderColor(colBorder))

	// The detail page's value inputs, as the web app's Bootstrap form
	// controls: white, rounded, with a light border.
	inputStyle = s.Of(s.Background(colWhite), s.Radius(5),
		s.BorderWidth(1), s.BorderColor(colBorder), s.Padding(6, 10))

	// The playground code block: a white card as wide as the page, its
	// border and radius as the tables'.
	codeBlockSt = s.Of(s.Width(s.Fill), s.Background(colCodeBg), s.Radius(5),
		s.BorderWidth(1), s.BorderColor(colBorder), s.Padding(16),
		s.Overflow(s.ScrollX), s.TextColor(colCodeText), s.Font(fontMono), s.FontSize(14))
)

// badgeColor returns the badge background color for a search result or
// page kind.
func badgeColor(kind string) s.Color {
	switch kind {
	case schemaKindMethod:
		return colMethod
	case schemaKindType:
		return colType
	}
	return colConstructor
}

const (
	schemaKindMethod      = "method"
	schemaKindConstructor = "constructor"
	schemaKindType        = "type"
)
