let((cv f tf)
 cv=dbOpenCellViewByType("AnalogHarnessOpamp_G1hXDs0F" "basic_opamp" "layout" "" "r")
 unless(cv error("No saved OTA layout"))
 tf=techGetTechFile(cv)
 f=outfile("/home/RFRL39/smic55_opamp_test/calibre_ota_pex_run/layout-readback.txt")
 fprintf(f "LAYOUT %L INSTANCES %d SHAPES %d VIAS %d LABELS %L PORTS %L\n" cv~>bBox length(cv~>instances) length(cv~>shapes) length(cv~>vias) setof(sh cv~>shapes sh~>objType=="label")~>theLabel cv~>terminals~>name)
 fprintf(f "VIA_DEFS %L\n" foreach(mapcar name list("M1_GT" "M2_M1" "M1_NW" "M1_SUB") techFindViaDefByName(tf name)~>name))
 foreach(inst cv~>instances
  fprintf(f "INST %s %s %s %s %L %L PARAMS %L INSTTERMS %L\n" inst~>name inst~>libName inst~>cellName inst~>orient inst~>xy inst~>bBox
   foreach(mapcar pa inst~>master~>parameters~>value list(pa~>name pa~>value)) inst~>instTerms~>name)
  foreach(term inst~>master~>terminals
   foreach(pin term~>pins
    foreach(fig pin~>figs
     fprintf(f "PIN %s %L %L\n" term~>name fig~>lpp dbTransformBBox(fig~>bBox inst~>transform))
    )
   )
  )
 )
 close(f)
 dbClose(cv)
 t
)
