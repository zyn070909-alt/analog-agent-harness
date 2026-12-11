load("/home/RFRL39/smic55_opamp_test/miller_ota_2stage_pex_fix/generated.il")
let((cv)
 cv=dbOpenCellViewByType("AnalogHarnessOpamp_G1hXDs0F" "miller_ota_2stage_pex_fix" "layout" "maskLayout" "a")
 unless(cv error("Cannot open Miller OTA layout"))
 unwindProtect(
  progn(
   unless(length(cv~>instances)==9 && null(cv~>shapes) && null(cv~>vias) && null(cv~>nets)
    error("Expected nine fresh instances and no routing"))
   icAgentDrawAnalogRoute(cv)
   unless(dbSave(cv) error("Cannot save Miller OTA layout")))
  dbClose(cv)))
let((cv file)
 cv=dbOpenCellViewByType("AnalogHarnessOpamp_G1hXDs0F" "miller_ota_2stage_pex_fix" "layout" "" "r")
 unless(cv error("Cannot reopen Miller OTA layout"))
 unwindProtect(
  progn(
   file=outfile("/home/RFRL39/smic55_opamp_test/miller_ota_2stage_pex_fix/oa-readback.txt")
   fprintf(file "CELL %s INSTANCES %d NETS %d SHAPES %d VIAS %d PORTS %L\n"
     cv~>cellName length(cv~>instances) length(cv~>nets) length(cv~>shapes) length(cv~>vias) cv~>terminals~>name)
   foreach(inst cv~>instances
    fprintf(file "%s %s %s %L %L\n" inst~>name inst~>cellName inst~>orient inst~>xy
      foreach(mapcar param setof(p inst~>master~>parameters~>value member(p~>name list("fw" "l" "fingers" "lr" "nf" "bm" "tm" "ground")))
        list(param~>name param~>value))))
   close(file))
  dbClose(cv)))
t
