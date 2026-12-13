package uiapp

import (
	"os"
	"path/filepath"

	"github.com/egoist/mygo"
)

// exportSchema opens the system save dialog and writes the embedded
// schema file to the chosen path, replacing the web app's plain
// downloads of /resources/schema.json and /resources/schema.tl.
func (app *App) exportSchema(name string) {
	var data []byte
	var filters []mygo.FileFilter
	switch name {
	case "schema.json":
		data = app.schemaJSON
		filters = []mygo.FileFilter{{Name: "JSON", Extensions: []string{"json"}}}
	case "schema.tl":
		data = app.schemaTL
		filters = []mygo.FileFilter{{Name: "TL Schema", Extensions: []string{"tl"}}}
	default:
		return
	}

	// Dialog.Save blocks until dismissed; run it off the click.
	go func() {
		path, err := mygo.Dialog.Save(mygo.SaveDialogOptions{
			Title:       "Save " + name,
			DefaultPath: name,
			ButtonLabel: "Save",
			Filters:     filters,
		})
		if err != nil || path == "" {
			return // cancelled or failed, as a cancelled download
		}
		if filepath.Ext(path) == "" {
			path += filepath.Ext(name)
		}
		_ = os.WriteFile(path, data, 0o644)
	}()
}
