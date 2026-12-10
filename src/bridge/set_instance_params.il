; cv, instName, and requested come from the structured Rust tool.
let((inst master defs cdfgData cdfgForm pdk params effective before
     param current typ value item entry callback updates verify convert display
     width fingerWidth fingers initialized)
  inst=dbFindAnyInstByName(cv instName)
  unless(inst && inst~>objType=="inst" error("Instance not found or unsupported: %s" instName))
  master=inst~>master
  defs=master~>superMaster~>parameters~>value
  cdfgData=cdfGetInstCDF(inst)
  cdfgForm=cdfgData
  pdk=master~>libName=="smic11mmrf_1233" && master~>viewName=="layout" &&
      member(master~>cellName list("p12" "n12"))
  convert=lambda((name kind input)
    let((parsed)
      case(kind
        ("string" unless(stringp(input) error("Expected a string for %s" name)) input)
        (("float" "int" "integer")
          parsed=if(numberp(input) then input else cdfParseFloatString(input))
          unless(numberp(parsed) error("Expected a numeric value for %s" name))
          if(kind=="float" then float(parsed)
            else unless(parsed==fix(parsed) error("Expected an integer for %s" name)) fix(parsed)))
        ("boolean"
          cond((input==t || input=="t" || input=="true" || input=="TRUE" t)
               ((null(input) || input=="nil" || input=="false" || input=="FALSE") nil)
               (t error("Expected a boolean for %s" name))))
        (t error("Unsupported property type %L for %s" kind name)))))
  display=lambda((input) if(stringp(input) then input else sprintf(nil "%L" input)))

  ; Capture the effective submaster values for all explicitly overridden Pcell parameters.
  foreach(prop inst~>prop
    entry=dbFindProp(master~>parameters prop~>name)
    when(entry
      typ=entry~>valueType
      when(typ=="int" typ="integer")
      params=cons(list(prop~>name typ funcall(convert prop~>name typ entry~>value)) params)))
  foreach(param cdfgData~>parameters
    before=cons(list(param~>name param~>value) before))

  ; Validate every requested property and convert it before changing anything.
  foreach(item requested
    param=when(cdfgData cdfFindParamByName(cdfgData car(item)))
    entry=when(defs dbFindProp(master~>superMaster~>parameters car(item)))
    current=dbFindProp(inst car(item))
    typ=cond((entry entry~>valueType)
      (current current~>valueType)
      (param
        case(param~>type
          ("boolean" "boolean") ("int" "integer") ("float" "float")
          (t cond((numberp(param~>value) if(fix(param~>value)==param~>value then "integer" else "float"))
                  (param~>value==t "boolean")
                  (t "string")))))
      (t error("Unknown instance parameter %s" car(item))))
    when(typ=="int" typ="integer")
    value=funcall(convert car(item) typ cadr(item))
    effective=cons(list(car(item) typ value) effective))

  ; This SMIC layout uses a numeric per-finger width in OA and a separate total
  ; width in CDF. Its form callback requires private PDK form state.
  when(pdk && exists(item requested member(car(item) list("w" "fw" "fingers")))
    fingers=if(assoc("fingers" effective) then caddr(assoc("fingers" effective))
      else dbFindProp(master~>parameters "fingers")~>value)
    unless(fingers>0 && fingers==fix(fingers) error("fingers must be a positive integer"))
    when(assoc("w" requested) width=cdfParseFloatString(cadr(assoc("w" requested))))
    when(assoc("fw" effective) fingerWidth=caddr(assoc("fw" effective)))
    when(assoc("w" requested) unless(numberp(width) error("Expected a numeric w")))
    unless(width || fingerWidth width=cdfParseFloatString(cdfFindParamByName(cdfgData "w")~>value))
    when(width && fingerWidth
      unless(abs(width-fingerWidth*fingers)<1e-15 error("w must equal fw times fingers")))
    unless(fingerWidth fingerWidth=width/fingers)
    unless(fingerWidth>0 error("fw must be positive"))
    unless(assoc("w" effective)
      effective=cons(list("w" "string" sprintf(nil "%.12g" fingerWidth*fingers)) effective))
    unless(assoc("fw" effective) effective=cons(list("fw" "float" fingerWidth) effective)))

  foreach(item effective
    param=when(cdfgData cdfFindParamByName(cdfgData car(item)))
    when(param
      param~>value=if(stringp(param~>value) && numberp(caddr(item))
        then funcall(display caddr(item)) else caddr(item))))
  foreach(item requested
    param=when(cdfgData cdfFindParamByName(cdfgData car(item)))
    callback=param && param~>callback
    when(stringp(callback) && callback!="" &&
         !(pdk && member(car(item) list("w" "fw" "l" "fingers")))
      unless(initialized
        when(stringp(cdfgData~>formInitProc) && cdfgData~>formInitProc!=""
          evalstring(strcat(cdfgData~>formInitProc "(cdfgData)")))
        initialized=t)
      evalstring(callback)))

  foreach(param cdfgData~>parameters
    item=assoc(param~>name effective)
    unless(equal(param~>value cadr(assoc(param~>name before)))
      if(item then
        value=funcall(convert car(item) cadr(item) param~>value)
        unless(equal(value caddr(item)) error("CDF callback changed requested value for %s" car(item)))
      else
        entry=when(defs dbFindProp(master~>superMaster~>parameters param~>name))
        current=dbFindProp(inst param~>name)
        typ=cond((entry entry~>valueType) (current current~>valueType)
                 (stringp(param~>value) "string") (fixp(param~>value) "integer")
                 (numberp(param~>value) "float") (t "boolean"))
        when(typ=="int" typ="integer")
        effective=cons(list(param~>name typ funcall(convert param~>name typ param~>value)) effective))))
  updates=nil
  foreach(item effective
    if(defs && dbFindProp(master~>superMaster~>parameters car(item)) then
      params=cons(item remove(assoc(car(item) params) params))
      updates=t
    else
      unless(dbReplaceProp(inst car(item) cadr(item) caddr(item))
        error("Could not set instance property %s" car(item)))))
  when(updates
    unless(dbReplaceInstParamList(inst params) error("Could not regenerate the Pcell submaster")))

  ; Check both the saved-property representation and the actual submaster inputs.
  verify=lambda((target)
    let((obj sub actual rows)
      obj=dbFindAnyInstByName(target instName)
      unless(obj error("Instance is missing from readback"))
      sub=obj~>master~>parameters
      foreach(change effective
        actual=if(defs && dbFindProp(master~>superMaster~>parameters car(change))
          then dbFindProp(sub car(change)) else dbFindProp(obj car(change)))
        unless(actual && equal(funcall(convert car(change) cadr(change) actual~>value) caddr(change))
          error("PCell/property readback differs for %s" car(change))))
      foreach(prop obj~>prop
        rows=cons(list(prop~>name funcall(display prop~>value)) rows))
      list(instName rows
           foreach(mapcar prop sub~>value list(prop~>name funcall(display prop~>value)))
           sprintf(nil "%L" obj~>bBox))))
  funcall(verify cv)
  unless(dbSave(cv) error("Could not save cellview"))
  dbClose(cv)
  cv=nil
  readCv=apply('dbOpenCellViewByType append(targetNames list(nil "r")))
  unless(readCv error("Could not reopen saved cellview"))
  instanceData=funcall(verify readCv)
  IC_AGENT_OA_READBACK)
