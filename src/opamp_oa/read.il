let((cv lib)
  lib=ddGetObj(library)
  unless(lib && lib~>readPath == libraryPath && techGetTechLibName(lib) == pdk
    error("Saved library path or technology changed"))
  cv=dbOpenCellViewByType(library cell "schematic" nil "r")
  unless(cv error("Could not reopen the saved schematic"))
  unwindProtect(
    list(cv~>libName cv~>cellName cv~>viewName
      mapcar(lambda((port)
        list(port~>name port~>direction port~>net~>name)) cv~>terminals)
      foreach(mapcan inst cv~>instances
        unless(inst~>libName == "basic" && member(inst~>cellName '("ipin" "opin" "iopin"))
          let((cdf)
            cdf=cdfGetInstCDF(inst)
            list(list(inst~>name inst~>libName inst~>cellName
              mapcar(lambda((terminal)
                list(terminal~>name terminal~>net~>name)) inst~>instTerms)
              mapcar(lambda((key)
                let((param value)
                  param=car(setof(p cdf~>parameters p~>name == key))
                  value=when(param param~>value)
                  if(stringp(value) then value else sprintf(nil "%L" value))))
                '("model" "w" "fw" "l" "fingers" "m"))))))))
    dbClose(cv))
)
