let((cv fp fig)
  cv=dbOpenCellViewByType("ZYN_BRIDGE_DAY1" "inv_yn_day2" "layout" "" "r")
  when(cv
    fp=outfile("/home/project/SMIC110MMRF/ZYN/completion_tools/analog_completion_tools/inv_audit.txt")
    fprintf(fp "CELL %L BBOX %L\n" cv~>cellName cv~>bBox)
    foreach(term cv~>terminals
      fprintf(fp "PORT %L\n" term~>name)
      foreach(pin term~>pins
        fig=pin~>fig
        when(fig fprintf(fp "PIN %L %L\n" fig~>lpp fig~>bBox))
      )
    )
    foreach(inst cv~>instances
      fprintf(fp "INSTANCE %L MASTER %L/%L TRANSFORM %L BBOX %L\n"
        inst~>name inst~>libName inst~>cellName inst~>transform inst~>bBox)
      foreach(term inst~>master~>terminals
        fprintf(fp "  TERMINAL %L\n" term~>name)
        foreach(pin term~>pins
          fig=pin~>fig
          when(fig fprintf(fp "  PIN %L LOCAL %L GLOBAL %L\n"
            fig~>lpp fig~>bBox dbTransformBBox(fig~>bBox inst~>transform)))
        )
      )
    )
    foreach(shape cv~>shapes
      when(shape~>objType=="label"
        fprintf(fp "LABEL %L %L XY %L\n" shape~>theLabel shape~>lpp shape~>xy))
    )
    close(fp)
    printf("Read-only audit saved: /home/project/SMIC110MMRF/ZYN/completion_tools/analog_completion_tools/inv_audit.txt\n")
  )
)

exit()
