# An application referencing a sibling library

`Quote/` and `Packing/` are separate Raven projects in the same directory. The Quote application calls `Carton.Capacity()` from the Packing library. Only Quote declares a project reference.

From this directory, build and run just the application:

```sh
neo run --project Quote/Quote.rvnproj
```

The command builds Packing first, stages the private dependency with Quote and prints `12`. To build the projects listed in the optional solution, run `neo build --solution Parcels.slnx`. With the development CLI, run the collected application with `neo artifacts/bin/Quote/neoclr/Quote.dll` from the solution directory. Change the capacity in `Packing/src/Packing.rvn` and run Quote again to see the library edit reach the application.

In VS Code, open this folder and run **Tasks: Run Build Task**. The Raven extension reads the solution's XML project entries. Hover over `Capacity` in Quote for the signature. Go to Definition may open the library's metadata declaration. The editable implementation is in [Packing.rvn](Packing/src/Packing.rvn).
