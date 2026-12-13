// TL-Schema Explorer is a native desktop app, built with mygo's native
// UI, for searching the Telegram API schema: methods, constructors,
// types, documentation and a live API playground example.
package main

import (
	"embed"
	"fmt"
	"io/fs"
	"log"

	"github.com/egoist/mygo"

	"github.com/tjhorner/schema.tl/internal/schema"
	"github.com/tjhorner/schema.tl/internal/uiapp"
)

// The schema data, its documentation and the UI's image assets are all
// embedded.
//
//go:embed resources
var resourcesFS embed.FS

//go:embed docs
var docsFS embed.FS

func main() {
	resources, err := fs.Sub(resourcesFS, "resources")
	if err != nil {
		log.Fatal(err)
	}
	docs, err := fs.Sub(docsFS, "docs")
	if err != nil {
		log.Fatal(err)
	}

	sch, err := schema.Load(resources, docs)
	if err != nil {
		log.Fatalf("load schema: %v", err)
	}

	app, err := uiapp.New(sch, resources)
	if err != nil {
		log.Fatalf("build app: %v", err)
	}

	mygo.App.WhenReady(func() {
		app.Run()
	})
	if err := mygo.App.Run(); err != nil {
		fmt.Println(err)
	}
}
