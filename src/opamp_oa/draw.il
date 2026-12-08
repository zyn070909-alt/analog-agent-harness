; Geometry follows the accepted S5 schematic. Device and port data come from
; the bundled run definition, while terminal coordinates come from PDK symbols.
procedure(ahOpampTerminal(inst name)
  let((term origin)
    term=car(setof(candidate inst~>master~>terminals candidate~>name == name))
    unless(term && car(term~>pins) error("Missing PDK terminal geometry"))
    origin=dbTransformPoint(centerBox(car(term~>pins)~>fig~>bBox) inst~>transform)
    origin
  )
)

procedure(ahOpampWire(cv points)
  let((result)
    result=schCreateWire(cv if(length(points) > 2 then "draw" else "route")
      "full" points 0 0 0 nil nil)
    unless(result error("Could not draw op amp wire"))
    result
  )
)

procedure(ahOpampLabel(cv wire point name justification)
  unless(schCreateWireLabel(cv wire point name justification "R0" "stick" 0.1 nil)
    error("Could not label op amp wire"))
)

procedure(ahOpampStub(cv start name dx)
  ahOpampWire(cv list(start list(xCoord(start)+dx yCoord(start))))
  ahOpampLabel(cv nil list(xCoord(start)+dx/2.0 yCoord(start)) name "centerCenter")
)

procedure(ahOpampPlace(cv pdk row)
  let((master inst)
    master=dbOpenCellViewByType(pdk cadr(row) "symbol" "schematicSymbol" "r")
    unless(master error("Missing op amp PDK symbol"))
    unwindProtect(
      progn(
        inst=dbCreateInst(cv master car(row) caddr(row) cadddr(row))
        unless(inst error("Could not create op amp instance"))
        foreach(param nth(4 row)
          unless(dbReplaceProp(inst car(param) "string" cadr(param))
            error("Could not set op amp dimension")))
        inst)
      dbClose(master))
  )
)

procedure(ahOpampPin(cv row)
  let((master)
    master=dbOpenCellViewByType("basic" nth(4 row) "symbol" "schematicSymbol" "r")
    unless(master error("Missing native pin symbol"))
    unwindProtect(
      unless(schCreatePin(cv master car(row) cadr(row) nil caddr(row) cadddr(row))
        error("Could not create op amp port"))
      dbClose(master))
  )
)

procedure(ahOpampWiring(cv devices mirror tail ground bias)
  let((mp1 mp2 mn1 mn2 mnref mntail wire)
    mp1=devices["MP1"] mp2=devices["MP2"]
    mn1=devices["MN1"] mn2=devices["MN2"]
    mnref=devices["MNREF"] mntail=devices["MNTAIL"]

    ; Current mirror load and differential input branches.
    ahOpampWire(cv list(ahOpampTerminal(mp1 "D") '(0 2.25) ahOpampTerminal(mn1 "D")))
    ahOpampWire(cv list(ahOpampTerminal(mp2 "D") '(4 2.25) ahOpampTerminal(mn2 "D")))
    ahOpampWire(cv '((4 2.25) (5.75 2.25)))
    ahOpampWire(cv list(ahOpampTerminal(mp1 "G") '(1.25 3.25)))
    wire=ahOpampWire(cv list('(1.25 3.25) ahOpampTerminal(mp2 "G")))
    ahOpampLabel(cv car(wire) '(1.625 3.25) mirror "lowerLeft")
    ahOpampWire(cv '((0 2.25) (1.25 2.25) (1.25 3.25)))
    ahOpampWire(cv list('(-1.75 1.25) ahOpampTerminal(mn1 "G")))
    ahOpampWire(cv list(ahOpampTerminal(mn2 "G") '(5.75 1.25)))

    ; Supply rail and common source bus.
    ahOpampWire(cv list(ahOpampTerminal(mp1 "S") '(0 4.5) '(4 4.5) ahOpampTerminal(mp2 "S")))
    ahOpampWire(cv '((-0.75 4.5) (0 4.5)))
    ahOpampWire(cv list(ahOpampTerminal(mp1 "B") '(-0.75 3.25) '(-0.75 4.5)))
    ahOpampWire(cv list(ahOpampTerminal(mp2 "B") '(4.75 3.25) '(4.75 4.5) '(4 4.5)))
    ahOpampWire(cv list(ahOpampTerminal(mn1 "S") '(0 0.25)))
    wire=ahOpampWire(cv '((0 0.25) (2 0.25)))
    ahOpampLabel(cv car(wire) '(0.5 0.25) tail "lowerLeft")
    ahOpampWire(cv list('(2 0.25) '(4 0.25) ahOpampTerminal(mn2 "S")))
    ahOpampWire(cv list('(2 0.25) ahOpampTerminal(mntail "D")))
    ahOpampStub(cv ahOpampTerminal(mn1 "B") ground 0.875)
    ahOpampStub(cv ahOpampTerminal(mn2 "B") ground -0.875)

    ; Diode-connected bias reference and ground return.
    ahOpampWire(cv list(ahOpampTerminal(mnref "D") '(-2 -0.25)
      '(-3.125 -0.25) '(-3.125 -1) ahOpampTerminal(mnref "G")))
    ahOpampWire(cv '((-4 -1) (-3.125 -1)))
    ahOpampStub(cv ahOpampTerminal(mntail "G") bias -0.875)
    ahOpampWire(cv list(ahOpampTerminal(mnref "S") '(-2 -2.5) '(2 -2.5) ahOpampTerminal(mntail "S")))
    ahOpampWire(cv list(ahOpampTerminal(mnref "B") '(-1.25 -1) '(-1.25 -2.5)))
    ahOpampWire(cv list(ahOpampTerminal(mntail "B") '(2.75 -1) '(2.75 -2.5) '(2 -2.5)))
  )
)

procedure(ahOpampDraw(library path cell pdk deviceRows portRows mirror tail ground bias)
  let((stage result lib cv devices counts)
    stage="library"
    result=errset(
      progn(
        when(ddGetObj(library) || isDir(path) || isFile(path)
          error("The run-specific OA library already exists"))
        lib=ddCreateLib(library path)
        unless(lib && lib~>readPath == path error("Could not create the run-specific library"))
        unless(techBindTechFile(lib pdk) && techGetTechLibName(lib) == pdk
          error("Could not bind SMIC55 technology"))
        stage="drawing"
        cv=dbOpenCellViewByType(library cell "schematic" "schematic" "w")
        unless(cv error("Could not open the new schematic"))
        unwindProtect(
          progn(
            devices=makeTable('ahOpampDevices nil)
            foreach(row deviceRows devices[car(row)]=ahOpampPlace(cv pdk row))
            foreach(row portRows ahOpampPin(cv row))
            ahOpampWiring(cv devices mirror tail ground bias)
            stage="check"
            counts=schCheck(cv)
            unless(listp(counts) && length(counts) >= 2 error("Missing schCheck counts"))
            when(car(counts) == 0 && cadr(counts) == 0
              stage="save"
              unless(dbSave(cv) error("Could not save the checked schematic"))))
          dbClose(cv))
        if(car(counts) == 0 && cadr(counts) == 0
          then list("saved" car(counts) cadr(counts))
          else list("check" car(counts) cadr(counts))))
      t)
    if(result then car(result) else list("error" stage))
  )
)
