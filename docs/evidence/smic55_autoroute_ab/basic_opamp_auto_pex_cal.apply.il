load("/home/RFRL39/smic55_opamp_test/batch3_pex_cal/basic_opamp_auto_pex_cal.generated.il")
let((cv)
 cv=dbOpenCellViewByType("AnalogHarnessOpamp_G1hXDs0F" "basic_opamp_auto_pex_cal" "layout" "maskLayout" "a")
 unless(cv error("Cannot open candidate"))
 unwindProtect(
  progn(
   unless(length(cv~>instances)==6 && null(cv~>shapes) && null(cv~>vias)
    error("Expected a fresh six-device candidate"))
   icAgentDrawAnalogRoute(cv)
   unless(dbSave(cv) error("dbSave failed")))
  dbClose(cv))
)
let((cv f pa)
 cv=dbOpenCellViewByType("AnalogHarnessOpamp_G1hXDs0F" "basic_opamp_auto_pex_cal" "layout" "" "r")
 unless(cv error("Cannot reopen candidate"))
 unwindProtect(
  progn(
   f=outfile("/home/RFRL39/smic55_opamp_test/batch3_pex_cal/pex_cal-oa-readback.txt")
   fprintf(f "CELL %s INSTANCES %d NETS %d SHAPES %d VIAS %d LABELS %L PORTS %L\n"
    cv~>cellName length(cv~>instances) length(cv~>nets) length(cv~>shapes) length(cv~>vias)
    setof(sh cv~>shapes sh~>objType=="label")~>theLabel cv~>terminals~>name)
   foreach(inst cv~>instances
    pa=inst~>master~>parameters~>value
    fprintf(f "INSTANCE %s %s %s %L %L\n" inst~>name inst~>cellName inst~>orient inst~>xy
     foreach(mapcar p setof(p pa member(p~>name list("l" "fw" "fingers"))) list(p~>name p~>value)))
   )
   foreach(v cv~>vias fprintf(f "VIA %s %L\n" v~>viaHeader~>viaDefName v~>origin))
   close(f))
  dbClose(cv))
 t
)
