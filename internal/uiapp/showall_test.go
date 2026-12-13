package uiapp

import (
	"os"
	"testing"
	"time"

	"github.com/egoist/mygo/ui"

	"github.com/tjhorner/schema.tl/internal/schema"
)

// loadRealApp builds the app from the real embedded resources; it skips
// when run outside the repository checkout.
func loadRealApp(t *testing.T) *App {
	t.Helper()
	if _, err := os.Stat("../../resources/schema.json"); err != nil {
		t.Skipf("resources not available: %v", err)
	}
	resources := os.DirFS("../../resources")
	docs := os.DirFS("../../docs")
	sch, err := schema.Load(resources, docs)
	if err != nil {
		t.Fatalf("load schema: %v", err)
	}
	app, err := New(sch, resources)
	if err != nil {
		t.Fatalf("new app: %v", err)
	}
	return app
}

// TestShowAllFrames reproduces the freeze reported after clicking the
// three "Show all" links: it opens every column fully and times the
// frame that follows each click, then the frames after them, which
// should not keep laying the 3,000+ rows out.
func TestShowAllFrames(t *testing.T) {
	app := loadRealApp(t)
	tt := ui.NewTester(app.View, 1100, 800)
	tt.Frame()

	steps := []struct {
		name string
		open *ui.Signal[bool]
		rows int
	}{
		{"methods", app.showAllMethods, len(app.methodsSorted)},
		{"constructors", app.showAllConstrs, len(app.constrSorted)},
		{"types", app.showAllTypes, len(app.typesSorted)},
	}
	for _, step := range steps {
		start := time.Now()
		step.open.Set(true)
		tt.Frame()
		elapsed := time.Since(start)
		t.Logf("show all %s (%d rows): %v", step.name, step.rows, elapsed)
		if elapsed > 2*time.Second {
			t.Errorf("opening %s took %v, over the 2s budget", step.name, elapsed)
		}
	}

	// The steady state: further frames must be cheap, or the window
	// stays frozen after the clicks, as the force-quit report said.
	for i := 0; i < 5; i++ {
		start := time.Now()
		tt.Frame()
		elapsed := time.Since(start)
		t.Logf("steady frame %d: %v", i, elapsed)
		if elapsed > 100*time.Millisecond {
			t.Errorf("steady frame %d took %v, over the 100ms budget", i, elapsed)
		}
	}
}
