
procedure(zRect(cv layer box)
  dbCreateRect(cv list(layer "drawing") box)
)
procedure(zM1(cv points)
  dbCreatePath(cv list("M1" "drawing") points 0.20)
)
procedure(zGate(cv x y gateY)
  dbCreatePath(cv list("GT" "drawing")
    list(list(x gateY) list(x y)) 0.13)
  zRect(cv "GT" list(list(x-0.16 y-0.16) list(x+0.16 y+0.16)))
  zRect(cv "CT" list(list(x-0.08 y-0.08) list(x+0.08 y+0.08)))
  zRect(cv "M1" list(list(x-0.16 y-0.16) list(x+0.16 y+0.16)))
)
procedure(zTap(cv implant x y)
  zRect(cv "AA" list(list(x-0.20 y-0.20) list(x+0.20 y+0.20)))
  zRect(cv implant list(list(x-0.40 y-0.40) list(x+0.40 y+0.40)))
  zRect(cv "CT" list(list(x-0.08 y-0.08) list(x+0.08 y+0.08)))
  zRect(cv "M1" list(list(x-0.16 y-0.16) list(x+0.16 y+0.16)))
)
procedure(zPort(cv name x y)
  let((net fig)
    net=dbCreateNet(cv name)
    dbCreateTerm(net name "inputOutput")
    fig=zRect(cv "M1" list(list(x-0.12 y-0.12) list(x+0.12 y+0.12)))
    dbCreatePin(net fig)
    dbCreateLabel(cv list("M1TXT" "drawing")
      list(x y) name "centerCenter" "R0" "roman" 0.12)
  )
)
let((src dst marker)
  src=dbOpenCellViewByType("ZYN_BRIDGE_DAY1" "inv_yn_day2" "layout" "" "r")
  unless(src error("Cannot open original layout"))
  dst=dbOpenCellViewByType("ZYN_BRIDGE_DAY1" "inv_fix_KMHIBp" "layout" "maskLayout" "w")
  unless(dst error("Cannot create repair view"))


  unless(dbCreateParamInstByMasterName(
    dst "smic11mmrf_1233" "n12" "layout" "NM0"
    list(1.1 -10.3) "R0" 1
    list(list("w" "string" "280n")
         list("fw" "string" "280n")
         list("l" "string" "130n")))
    error("NMOS creation failed"))
  unless(dbCreateParamInstByMasterName(
    dst "smic11mmrf_1233" "p12" "layout" "PM0"
    list(1.2 -8.2) "R0" 1
    list(list("w" "string" "280n")
         list("fw" "string" "280n")
         list("l" "string" "130n")))
    error("PMOS creation failed"))
  unless(length(dst~>instances)==2
    error("Expected exactly two transistor instances"))
  ; Separate source supply routes.
  zM1(dst list(list(-1.0 -10.16) list(0.91 -10.16)))
  zM1(dst list(list(-1.0 -8.06) list(1.01 -8.06)))

  ; Drain-to-drain output, to the right of both devices.
  zM1(dst list(list(1.42 -10.16) list(3.0 -10.16)
    list(3.0 -8.06) list(1.52 -8.06)))

  ; Extend each gate below its device and add GT/CT/M1 contact.
  zGate(dst 1.165 -11.10 -10.42)
  zGate(dst 1.265 -8.80 -8.32)

  ; Common input trunk, left of the supply and body contacts.
  zM1(dst list(list(1.165 -11.10) list(-2.0 -11.10)
    list(-2.0 -8.80) list(1.265 -8.80)))

  ; Substrate pickup for NMOS, n-well pickup for PMOS.
  zTap(dst "SP" -1.0 -10.16)
  zRect(dst "NW" list(list(-1.60 -8.65) list(1.96 -7.62)))
  zTap(dst "SN" -1.0 -8.06)

  ; Ports are on connected M1, labels on the mapped M1TXT layer.
  zPort(dst "gnd" -1.0 -10.16)
  zPort(dst "vdd" -1.0 -8.06)
  zPort(dst "in" -2.0 -9.50)
  zPort(dst "out" 3.0 -9.50)

  unless(dbSave(dst) error("Failed to save repair view"))
  marker=outfile("/home/project/SMIC110MMRF/ZYN/inv_fixed_KMHIBp/saved.ok")
  fprintf(marker "Saved layout_fix_pa4iVG\n")
  close(marker)
)
exit()
