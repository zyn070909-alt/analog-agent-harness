procedure(otaPlace(cv name cell gateX y orient fw l)
 let((master origin inst)
  master=dbOpenCellViewByType("smic55llrf_121825" cell "layout" "" "r")
  origin=list(gateX + if(orient=="R0" then -0.5 else 0.5)*l*1e6 y)
  inst=dbCreateParamInst(cv master name origin orient 1
   list(list("fw" "float" fw) list("l" "float" l) list("fingers" "float" 1.0)))
  unless(inst error("Failed to place %s" name))
  inst
 )
)

let((lib cv f)
 lib="AnalogHarnessOpamp_G1hXDs0F"

 when(ddGetObj(lib "basic_opamp_auto_pex_cal" "layout") error("Target already exists"))
 cv=dbOpenCellViewByType(lib "basic_opamp_auto_pex_cal" "layout" "maskLayout" "w")
 unless(cv error("Failed to open OTA layout for placement"))
 otaPlace(cv "MP1" "p12ll" -2.0 37.0 "R0" 21.87e-6 0.91e-6)
 otaPlace(cv "MP2" "p12ll"  2.0 37.0 "MY" 21.87e-6 0.91e-6)
 otaPlace(cv "MN1" "n12ll" -2.0 12.0 "R0" 19.685e-6 0.91e-6)
 otaPlace(cv "MN2" "n12ll"  2.0 12.0 "MY" 19.685e-6 0.91e-6)
 otaPlace(cv "MNTAIL" "n12ll" -1.5 0.0 "R0" 8e-6 0.5e-6)
 otaPlace(cv "MNREF" "n12ll"   1.5 0.0 "MY" 8e-6 0.5e-6)
 unless(dbSave(cv) error("Placement dbSave failed"))
 dbClose(cv)
 t
)
