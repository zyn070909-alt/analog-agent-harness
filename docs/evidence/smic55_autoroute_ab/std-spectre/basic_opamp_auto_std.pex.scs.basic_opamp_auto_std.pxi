// File: basic_opamp_auto_std.pex.scs.basic_opamp_auto_std.pxi
// Created: Fri Dec 11 19:42:17 2026
// 
simulator lang=spectre
x_PM_basic_opamp_auto_std\%tail ( N_tail_c_1_p N_tail_c_2_p N_tail_c_3_p \
 N_tail_c_4_p N_tail_c_5_p N_tail_c_6_p N_tail_c_7_p N_tail_c_8_p N_tail_c_9_p \
 N_tail_c_10_p N_tail_c_11_p N_tail_c_12_p N_tail_c_13_p N_tail_c_14_p \
 N_tail_c_15_p N_tail_MN1_s N_tail_MNTAIL_d N_tail_MN2_s vss )  \
 PM_basic_opamp_auto_std\%tail
x_PM_basic_opamp_auto_std\%vss ( N_vss_D0_noxref_pos N_vss_c_99_n \
 N_vss_c_101_n N_vss_c_123_p N_vss_c_142_p N_vss_c_152_p N_vss_c_105_n \
 N_vss_c_148_p vss N_vss_c_107_n N_vss_c_136_p N_vss_c_129_p N_vss_c_137_p \
 N_vss_c_109_n N_vss_c_125_p N_vss_c_138_p N_vss_c_139_p N_vss_c_144_p \
 N_vss_c_140_p N_vss_c_141_p N_vss_MNTAIL_s N_vss_MNREF_s vss )  \
 PM_basic_opamp_auto_std\%vss
x_PM_basic_opamp_auto_std\%mirror ( N_mirror_c_232_p N_mirror_c_214_n \
 N_mirror_c_233_p N_mirror_c_234_p N_mirror_c_235_p N_mirror_c_220_n \
 N_mirror_c_236_p N_mirror_c_237_p N_mirror_c_221_n N_mirror_c_228_n \
 N_mirror_c_238_p N_mirror_c_239_p N_mirror_c_229_n N_mirror_c_241_p \
 N_mirror_c_242_p N_mirror_c_230_n N_mirror_c_243_p N_mirror_c_244_p \
 N_mirror_c_245_p N_mirror_c_246_p N_mirror_c_247_p N_mirror_c_248_p \
 N_mirror_c_249_p N_mirror_MN1_d N_mirror_MP1_d N_mirror_MP1_g N_mirror_MP2_g \
 vss )  PM_basic_opamp_auto_std\%mirror
x_PM_basic_opamp_auto_std\%vdd ( N_vdd_D0_noxref_neg N_vdd_c_336_n \
 N_vdd_c_342_n N_vdd_c_345_n N_vdd_c_346_n N_vdd_c_349_n N_vdd_c_350_n \
 N_vdd_c_352_n vdd N_vdd_c_353_n N_vdd_c_355_n N_vdd_c_357_n N_vdd_c_358_n \
 N_vdd_c_359_n N_vdd_c_364_n N_vdd_c_365_n N_vdd_c_314_n N_vdd_c_367_n \
 N_vdd_c_368_n N_vdd_c_371_n N_vdd_MP1_s N_vdd_MP2_s vss )  \
 PM_basic_opamp_auto_std\%vdd
x_PM_basic_opamp_auto_std\%ibias ( N_ibias_c_401_n N_ibias_c_394_n \
 N_ibias_c_395_n N_ibias_c_412_n N_ibias_c_416_n N_ibias_c_424_n \
 N_ibias_c_429_n N_ibias_c_433_n N_ibias_c_437_n N_ibias_c_439_n \
 N_ibias_c_441_n N_ibias_c_442_n ibias N_ibias_c_447_n N_ibias_c_448_n \
 N_ibias_c_396_n N_ibias_c_451_n N_ibias_c_452_n N_ibias_c_454_n \
 N_ibias_c_455_n N_ibias_MNREF_d N_ibias_MNTAIL_g N_ibias_MNREF_g vss )  \
 PM_basic_opamp_auto_std\%ibias
x_PM_basic_opamp_auto_std\%vout ( N_vout_c_473_n N_vout_c_494_n N_vout_c_497_n \
 N_vout_c_487_n N_vout_c_478_n vout N_vout_c_480_n N_vout_c_491_n \
 N_vout_c_481_n N_vout_c_502_n N_vout_MN2_d N_vout_MP2_d vss )  \
 PM_basic_opamp_auto_std\%vout
x_PM_basic_opamp_auto_std\%vinp ( N_vinp_c_530_n vinp N_vinp_c_531_n \
 N_vinp_c_533_n N_vinp_c_534_n N_vinp_c_535_n N_vinp_c_546_n N_vinp_MN1_g vss ) \
 PM_basic_opamp_auto_std\%vinp
x_PM_basic_opamp_auto_std\%vinn ( N_vinn_c_562_n vinn N_vinn_c_555_n \
 N_vinn_c_565_n N_vinn_c_566_n N_vinn_c_556_n N_vinn_c_568_n N_vinn_MN2_g )  \
 PM_basic_opamp_auto_std\%vinn
cc_1 ( N_tail_c_1_p N_vss_D0_noxref_pos ) capacitor c=0.205368f
cc_2 ( N_tail_c_2_p N_vss_D0_noxref_pos ) capacitor c=0.203367f
cc_3 ( N_tail_c_3_p N_vss_D0_noxref_pos ) capacitor c=0.163074f
cc_4 ( N_tail_c_4_p N_vss_D0_noxref_pos ) capacitor c=0.205368f
cc_5 ( N_tail_c_5_p N_vss_D0_noxref_pos ) capacitor c=0.199435f
cc_6 ( N_tail_c_6_p N_vss_D0_noxref_pos ) capacitor c=0.00197556f
cc_7 ( N_tail_c_7_p N_vss_D0_noxref_pos ) capacitor c=0.00419482f
cc_8 ( N_tail_c_8_p N_vss_D0_noxref_pos ) capacitor c=0.00197556f
cc_9 ( N_tail_c_9_p N_vss_D0_noxref_pos ) capacitor c=0.0170696f
cc_10 ( N_tail_c_10_p N_vss_D0_noxref_pos ) capacitor c=0.648129f
cc_11 ( N_tail_c_11_p N_vss_D0_noxref_pos ) capacitor c=0.136596f
cc_12 ( N_tail_c_12_p N_vss_D0_noxref_pos ) capacitor c=0.0122438f
cc_13 ( N_tail_c_13_p N_vss_D0_noxref_pos ) capacitor c=0.0199159f
cc_14 ( N_tail_c_14_p N_vss_D0_noxref_pos ) capacitor c=0.00746388f
cc_15 ( N_tail_c_15_p N_vss_D0_noxref_pos ) capacitor c=0.0131027f
cc_16 ( N_tail_MN1_s N_vss_D0_noxref_pos ) capacitor c=0.145398f
cc_17 ( N_tail_MNTAIL_d N_vss_D0_noxref_pos ) capacitor c=0.0364126f
cc_18 ( N_tail_MN2_s N_vss_D0_noxref_pos ) capacitor c=0.145398f
cc_19 ( N_tail_c_3_p N_vss_c_99_n ) capacitor c=0.0324039f
cc_20 ( N_tail_MNTAIL_d N_vss_c_99_n ) capacitor c=0.00450832f
cc_21 ( N_tail_c_3_p N_vss_c_101_n ) capacitor c=0.0323747f
cc_22 ( N_tail_c_7_p N_vss_c_101_n ) capacitor c=6.99602e-19
cc_23 ( N_tail_c_13_p N_vss_c_101_n ) capacitor c=0.00183779f
cc_24 ( N_tail_MNTAIL_d N_vss_c_101_n ) capacitor c=0.0049399f
cc_25 ( N_tail_c_3_p N_vss_c_105_n ) capacitor c=5.69689e-19
cc_26 ( N_tail_MNTAIL_d N_vss_c_105_n ) capacitor c=3.65066e-19
cc_27 ( N_tail_c_3_p N_vss_c_107_n ) capacitor c=0.0196151f
cc_28 ( N_tail_MNTAIL_d N_vss_c_107_n ) capacitor c=0.00391227f
cc_29 ( N_tail_c_3_p N_vss_c_109_n ) capacitor c=0.00755492f
cc_30 ( N_tail_c_3_p N_vss_MNTAIL_s ) capacitor c=0.0091221f
cc_31 ( N_tail_c_1_p N_mirror_c_214_n ) capacitor c=0.0227044f
cc_32 ( N_tail_c_2_p N_mirror_c_214_n ) capacitor c=0.0256561f
cc_33 ( N_tail_c_9_p N_mirror_c_214_n ) capacitor c=0.0200724f
cc_34 ( N_tail_c_10_p N_mirror_c_214_n ) capacitor c=0.24264f
cc_35 ( N_tail_c_12_p N_mirror_c_214_n ) capacitor c=0.00137911f
cc_36 ( N_tail_MN1_s N_mirror_c_214_n ) capacitor c=0.00686591f
cc_37 ( N_tail_c_2_p N_mirror_c_220_n ) capacitor c=2.46726e-19
cc_38 ( N_tail_c_2_p N_mirror_c_221_n ) capacitor c=0.00404563f
cc_39 ( N_tail_c_1_p N_mirror_MN1_d ) capacitor c=0.0033269f
cc_40 ( N_tail_c_2_p N_mirror_MN1_d ) capacitor c=0.00353178f
cc_41 ( N_tail_c_9_p N_mirror_MN1_d ) capacitor c=0.00391227f
cc_42 ( N_tail_c_3_p N_ibias_c_394_n ) capacitor c=0.00461667f
cc_43 ( N_tail_c_3_p N_ibias_c_395_n ) capacitor c=8.99145e-19
cc_44 ( N_tail_c_3_p N_ibias_c_396_n ) capacitor c=4.82326e-19
cc_45 ( N_tail_c_3_p N_ibias_MNTAIL_g ) capacitor c=0.123528f
cc_46 ( N_tail_c_7_p N_ibias_MNTAIL_g ) capacitor c=0.00274648f
cc_47 ( N_tail_c_10_p N_ibias_MNTAIL_g ) capacitor c=0.00160205f
cc_48 ( N_tail_c_13_p N_ibias_MNTAIL_g ) capacitor c=0.00347668f
cc_49 ( N_tail_c_4_p N_vout_c_473_n ) capacitor c=0.0264486f
cc_50 ( N_tail_c_5_p N_vout_c_473_n ) capacitor c=0.025608f
cc_51 ( N_tail_c_11_p N_vout_c_473_n ) capacitor c=0.0200724f
cc_52 ( N_tail_c_15_p N_vout_c_473_n ) capacitor c=0.00216109f
cc_53 ( N_tail_MN2_s N_vout_c_473_n ) capacitor c=0.00686591f
cc_54 ( N_tail_c_5_p N_vout_c_478_n ) capacitor c=2.46726e-19
cc_55 ( N_tail_c_5_p vout ) capacitor c=0.00161781f
cc_56 ( N_tail_c_5_p N_vout_c_480_n ) capacitor c=0.00100161f
cc_57 ( N_tail_c_5_p N_vout_c_481_n ) capacitor c=0.0185756f
cc_58 ( N_tail_MN2_s N_vout_c_481_n ) capacitor c=0.00257127f
cc_59 ( N_tail_c_4_p N_vout_MN2_d ) capacitor c=0.0033269f
cc_60 ( N_tail_c_5_p N_vout_MN2_d ) capacitor c=0.00353178f
cc_61 ( N_tail_c_11_p N_vout_MN2_d ) capacitor c=0.00391227f
cc_62 ( N_tail_c_10_p N_vinp_c_530_n ) capacitor c=9.08292e-19
cc_63 ( N_tail_c_1_p N_vinp_c_531_n ) capacitor c=0.00124653f
cc_64 ( N_tail_c_10_p N_vinp_c_531_n ) capacitor c=0.0305451f
cc_65 ( N_tail_c_1_p N_vinp_c_533_n ) capacitor c=0.00193458f
cc_66 ( N_tail_c_1_p N_vinp_c_534_n ) capacitor c=6.81074e-19
cc_67 ( N_tail_c_10_p N_vinp_c_535_n ) capacitor c=0.00132237f
cc_68 ( N_tail_c_1_p N_vinp_MN1_g ) capacitor c=0.16755f
cc_69 ( N_tail_c_2_p N_vinp_MN1_g ) capacitor c=0.167745f
cc_70 ( N_tail_c_6_p N_vinp_MN1_g ) capacitor c=0.00256573f
cc_71 ( N_tail_c_9_p N_vinp_MN1_g ) capacitor c=0.0613858f
cc_72 ( N_tail_c_12_p N_vinp_MN1_g ) capacitor c=0.00677843f
cc_73 ( N_tail_c_4_p vinn ) capacitor c=0.00124653f
cc_74 ( N_tail_c_4_p N_vinn_c_555_n ) capacitor c=0.00193458f
cc_75 ( N_tail_c_4_p N_vinn_c_556_n ) capacitor c=6.81074e-19
cc_76 ( N_tail_c_4_p N_vinn_MN2_g ) capacitor c=0.16755f
cc_77 ( N_tail_c_5_p N_vinn_MN2_g ) capacitor c=0.168606f
cc_78 ( N_tail_c_8_p N_vinn_MN2_g ) capacitor c=0.00256573f
cc_79 ( N_tail_c_11_p N_vinn_MN2_g ) capacitor c=0.0613858f
cc_80 ( N_tail_c_15_p N_vinn_MN2_g ) capacitor c=0.00678203f
cc_81 ( N_vss_D0_noxref_pos N_mirror_c_214_n ) capacitor c=0.403141f
cc_82 ( N_vss_D0_noxref_pos N_mirror_c_220_n ) capacitor c=0.00430718f
cc_83 ( N_vss_D0_noxref_pos N_mirror_c_221_n ) capacitor c=0.0141899f
cc_84 ( N_vss_D0_noxref_pos N_mirror_c_228_n ) capacitor c=0.276231f
cc_85 ( N_vss_D0_noxref_pos N_mirror_c_229_n ) capacitor c=0.114789f
cc_86 ( N_vss_D0_noxref_pos N_mirror_c_230_n ) capacitor c=0.00719959f
cc_87 ( N_vss_D0_noxref_pos N_mirror_MN1_d ) capacitor c=0.145063f
cc_88 ( N_vss_D0_noxref_pos N_vdd_c_314_n ) capacitor c=0.104516f
cc_89 ( N_vss_D0_noxref_pos N_ibias_c_401_n ) capacitor c=0.115179f
cc_90 ( N_vss_c_99_n N_ibias_c_401_n ) capacitor c=8.99145e-19
cc_91 ( N_vss_D0_noxref_pos N_ibias_c_394_n ) capacitor c=0.0885751f
cc_92 ( N_vss_c_99_n N_ibias_c_394_n ) capacitor c=0.00532822f
cc_93 ( N_vss_c_123_p N_ibias_c_394_n ) capacitor c=5.14297e-19
cc_94 ( vss N_ibias_c_394_n ) capacitor c=0.00940658f
cc_95 ( N_vss_c_125_p N_ibias_c_394_n ) capacitor c=0.00153116f
cc_96 ( N_vss_D0_noxref_pos N_ibias_c_395_n ) capacitor c=0.167137f
cc_97 ( N_vss_c_123_p N_ibias_c_395_n ) capacitor c=5.47198e-19
cc_98 ( vss N_ibias_c_395_n ) capacitor c=0.0314891f
cc_99 ( N_vss_c_129_p N_ibias_c_395_n ) capacitor c=0.0080122f
cc_100 ( N_vss_D0_noxref_pos N_ibias_c_412_n ) capacitor c=0.0767918f
cc_101 ( N_vss_c_123_p N_ibias_c_412_n ) capacitor c=8.73882e-19
cc_102 ( vss N_ibias_c_412_n ) capacitor c=0.0128579f
cc_103 ( N_vss_c_129_p N_ibias_c_412_n ) capacitor c=0.0147918f
cc_104 ( N_vss_D0_noxref_pos N_ibias_c_416_n ) capacitor c=0.116682f
cc_105 ( N_vss_c_107_n N_ibias_c_416_n ) capacitor c=0.00434091f
cc_106 ( N_vss_c_136_p N_ibias_c_416_n ) capacitor c=0.0042735f
cc_107 ( N_vss_c_137_p N_ibias_c_416_n ) capacitor c=0.0337407f
cc_108 ( N_vss_c_138_p N_ibias_c_416_n ) capacitor c=0.0217558f
cc_109 ( N_vss_c_139_p N_ibias_c_416_n ) capacitor c=0.0219492f
cc_110 ( N_vss_c_140_p N_ibias_c_416_n ) capacitor c=0.0167582f
cc_111 ( N_vss_c_141_p N_ibias_c_416_n ) capacitor c=0.0058339f
cc_112 ( N_vss_c_142_p N_ibias_c_424_n ) capacitor c=0.0277318f
cc_113 ( N_vss_c_137_p N_ibias_c_424_n ) capacitor c=0.0128551f
cc_114 ( N_vss_c_144_p N_ibias_c_424_n ) capacitor c=0.0145419f
cc_115 ( N_vss_c_141_p N_ibias_c_424_n ) capacitor c=2.33466e-19
cc_116 ( N_vss_MNREF_s N_ibias_c_424_n ) capacitor c=0.00481354f
cc_117 ( N_vss_D0_noxref_pos N_ibias_c_429_n ) capacitor c=0.00654417f
cc_118 ( N_vss_c_148_p N_ibias_c_429_n ) capacitor c=7.10318e-19
cc_119 ( N_vss_c_137_p N_ibias_c_429_n ) capacitor c=5.25969e-19
cc_120 ( N_vss_c_141_p N_ibias_c_429_n ) capacitor c=5.22989e-19
cc_121 ( N_vss_D0_noxref_pos N_ibias_c_433_n ) capacitor c=0.0855484f
cc_122 ( N_vss_c_152_p N_ibias_c_433_n ) capacitor c=0.0334545f
cc_123 ( N_vss_c_141_p N_ibias_c_433_n ) capacitor c=2.39837e-19
cc_124 ( N_vss_MNREF_s N_ibias_c_433_n ) capacitor c=0.00450832f
cc_125 ( N_vss_D0_noxref_pos N_ibias_c_437_n ) capacitor c=0.00481705f
cc_126 ( N_vss_c_144_p N_ibias_c_437_n ) capacitor c=0.00624461f
cc_127 ( N_vss_D0_noxref_pos N_ibias_c_439_n ) capacitor c=0.0082793f
cc_128 ( N_vss_c_125_p N_ibias_c_439_n ) capacitor c=0.0147918f
cc_129 ( N_vss_D0_noxref_pos N_ibias_c_441_n ) capacitor c=0.00827313f
cc_130 ( N_vss_D0_noxref_pos N_ibias_c_442_n ) capacitor c=0.0128668f
cc_131 ( N_vss_c_142_p N_ibias_c_442_n ) capacitor c=0.00623074f
cc_132 ( N_vss_c_137_p N_ibias_c_442_n ) capacitor c=0.00149372f
cc_133 ( N_vss_c_125_p N_ibias_c_442_n ) capacitor c=0.00423428f
cc_134 ( N_vss_c_144_p N_ibias_c_442_n ) capacitor c=0.0040624f
cc_135 ( N_vss_D0_noxref_pos N_ibias_c_447_n ) capacitor c=0.00553722f
cc_136 ( N_vss_D0_noxref_pos N_ibias_c_448_n ) capacitor c=0.0160863f
cc_137 ( N_vss_c_99_n N_ibias_c_448_n ) capacitor c=4.82326e-19
cc_138 ( N_vss_D0_noxref_pos N_ibias_c_396_n ) capacitor c=0.0160863f
cc_139 ( N_vss_D0_noxref_pos N_ibias_c_451_n ) capacitor c=0.013905f
cc_140 ( N_vss_D0_noxref_pos N_ibias_c_452_n ) capacitor c=0.0163399f
cc_141 ( N_vss_c_142_p N_ibias_c_452_n ) capacitor c=4.82326e-19
cc_142 ( N_vss_D0_noxref_pos N_ibias_c_454_n ) capacitor c=0.00459724f
cc_143 ( N_vss_D0_noxref_pos N_ibias_c_455_n ) capacitor c=0.0054898f
cc_144 ( N_vss_D0_noxref_pos N_ibias_MNREF_d ) capacitor c=0.0448581f
cc_145 ( N_vss_c_142_p N_ibias_MNREF_d ) capacitor c=0.0049399f
cc_146 ( N_vss_c_152_p N_ibias_MNREF_d ) capacitor c=0.00450832f
cc_147 ( N_vss_c_137_p N_ibias_MNREF_d ) capacitor c=0.0019967f
cc_148 ( N_vss_c_144_p N_ibias_MNREF_d ) capacitor c=0.0021027f
cc_149 ( N_vss_D0_noxref_pos N_ibias_MNTAIL_g ) capacitor c=0.0389725f
cc_150 ( N_vss_c_99_n N_ibias_MNTAIL_g ) capacitor c=0.0609396f
cc_151 ( N_vss_c_101_n N_ibias_MNTAIL_g ) capacitor c=0.0617383f
cc_152 ( N_vss_c_105_n N_ibias_MNTAIL_g ) capacitor c=0.00281837f
cc_153 ( N_vss_c_107_n N_ibias_MNTAIL_g ) capacitor c=0.0357644f
cc_154 ( N_vss_D0_noxref_pos N_ibias_MNREF_g ) capacitor c=0.0407266f
cc_155 ( N_vss_c_142_p N_ibias_MNREF_g ) capacitor c=0.0640199f
cc_156 ( N_vss_c_152_p N_ibias_MNREF_g ) capacitor c=0.0618122f
cc_157 ( N_vss_c_148_p N_ibias_MNREF_g ) capacitor c=0.00246511f
cc_158 ( N_vss_c_137_p N_ibias_MNREF_g ) capacitor c=0.0360411f
cc_159 ( N_vss_c_144_p N_ibias_MNREF_g ) capacitor c=0.0303285f
cc_160 ( N_vss_c_141_p N_ibias_MNREF_g ) capacitor c=0.00284987f
cc_161 ( N_vss_D0_noxref_pos N_vout_c_473_n ) capacitor c=0.403388f
cc_162 ( N_vss_D0_noxref_pos N_vout_c_487_n ) capacitor c=0.223095f
cc_163 ( N_vss_D0_noxref_pos N_vout_c_478_n ) capacitor c=0.00430718f
cc_164 ( N_vss_D0_noxref_pos vout ) capacitor c=0.109545f
cc_165 ( N_vss_D0_noxref_pos N_vout_c_480_n ) capacitor c=0.012741f
cc_166 ( N_vss_D0_noxref_pos N_vout_c_491_n ) capacitor c=0.0886994f
cc_167 ( N_vss_D0_noxref_pos N_vout_c_481_n ) capacitor c=0.0606762f
cc_168 ( N_vss_D0_noxref_pos N_vout_MN2_d ) capacitor c=0.145063f
cc_169 ( N_vss_D0_noxref_pos N_vinp_c_530_n ) capacitor c=0.00214653f
cc_170 ( N_vss_D0_noxref_pos N_vinp_c_531_n ) capacitor c=0.104183f
cc_171 ( N_vss_D0_noxref_pos N_vinp_c_533_n ) capacitor c=0.0625457f
cc_172 ( N_vss_D0_noxref_pos N_vinp_c_534_n ) capacitor c=0.0288239f
cc_173 ( N_vss_D0_noxref_pos N_vinp_c_535_n ) capacitor c=0.0270746f
cc_174 ( N_vss_D0_noxref_pos N_vinp_c_546_n ) capacitor c=0.00554389f
cc_175 ( N_vss_D0_noxref_pos N_vinp_MN1_g ) capacitor c=0.0634928f
cc_176 ( N_vss_D0_noxref_pos N_vinn_c_562_n ) capacitor c=0.00214653f
cc_177 ( N_vss_D0_noxref_pos vinn ) capacitor c=0.0946789f
cc_178 ( N_vss_D0_noxref_pos N_vinn_c_555_n ) capacitor c=0.0817442f
cc_179 ( N_vss_D0_noxref_pos N_vinn_c_565_n ) capacitor c=0.0126791f
cc_180 ( N_vss_D0_noxref_pos N_vinn_c_566_n ) capacitor c=0.0288239f
cc_181 ( N_vss_D0_noxref_pos N_vinn_c_556_n ) capacitor c=0.0288239f
cc_182 ( N_vss_D0_noxref_pos N_vinn_c_568_n ) capacitor c=0.00559799f
cc_183 ( N_vss_D0_noxref_pos N_vinn_MN2_g ) capacitor c=0.0634928f
cc_184 ( N_mirror_c_232_p N_vdd_D0_noxref_neg ) capacitor c=0.00281646f
cc_185 ( N_mirror_c_233_p N_vdd_D0_noxref_neg ) capacitor c=0.00176983f
cc_186 ( N_mirror_c_234_p N_vdd_D0_noxref_neg ) capacitor c=0.222239f
cc_187 ( N_mirror_c_235_p N_vdd_D0_noxref_neg ) capacitor c=0.00162792f
cc_188 ( N_mirror_c_236_p N_vdd_D0_noxref_neg ) capacitor c=0.00185872f
cc_189 ( N_mirror_c_237_p N_vdd_D0_noxref_neg ) capacitor c=0.00631936f
cc_190 ( N_mirror_c_238_p N_vdd_D0_noxref_neg ) capacitor c=0.0163188f
cc_191 ( N_mirror_c_239_p N_vdd_D0_noxref_neg ) capacitor c=0.346537f
cc_192 ( N_mirror_c_229_n N_vdd_D0_noxref_neg ) capacitor c=0.0760024f
cc_193 ( N_mirror_c_241_p N_vdd_D0_noxref_neg ) capacitor c=0.0151676f
cc_194 ( N_mirror_c_242_p N_vdd_D0_noxref_neg ) capacitor c=0.0103776f
cc_195 ( N_mirror_c_243_p N_vdd_D0_noxref_neg ) capacitor c=0.00475826f
cc_196 ( N_mirror_c_244_p N_vdd_D0_noxref_neg ) capacitor c=0.0288694f
cc_197 ( N_mirror_c_245_p N_vdd_D0_noxref_neg ) capacitor c=0.0262667f
cc_198 ( N_mirror_c_246_p N_vdd_D0_noxref_neg ) capacitor c=0.0212086f
cc_199 ( N_mirror_c_247_p N_vdd_D0_noxref_neg ) capacitor c=0.0288188f
cc_200 ( N_mirror_c_248_p N_vdd_D0_noxref_neg ) capacitor c=0.00554389f
cc_201 ( N_mirror_c_249_p N_vdd_D0_noxref_neg ) capacitor c=0.0054898f
cc_202 ( N_mirror_MP1_d N_vdd_D0_noxref_neg ) capacitor c=0.160548f
cc_203 ( N_mirror_MP1_g N_vdd_D0_noxref_neg ) capacitor c=0.0656947f
cc_204 ( N_mirror_MP2_g N_vdd_D0_noxref_neg ) capacitor c=0.0656947f
cc_205 ( N_mirror_c_233_p N_vdd_c_336_n ) capacitor c=0.0147487f
cc_206 ( N_mirror_c_239_p N_vdd_c_336_n ) capacitor c=0.148791f
cc_207 ( N_mirror_c_242_p N_vdd_c_336_n ) capacitor c=0.00194278f
cc_208 ( N_mirror_c_244_p N_vdd_c_336_n ) capacitor c=6.81074e-19
cc_209 ( N_mirror_MP1_d N_vdd_c_336_n ) capacitor c=0.00373897f
cc_210 ( N_mirror_MP1_g N_vdd_c_336_n ) capacitor c=0.186201f
cc_211 ( N_mirror_c_234_p N_vdd_c_342_n ) capacitor c=0.0278813f
cc_212 ( N_mirror_MP1_d N_vdd_c_342_n ) capacitor c=0.0038414f
cc_213 ( N_mirror_MP1_g N_vdd_c_342_n ) capacitor c=0.189408f
cc_214 ( N_mirror_c_234_p N_vdd_c_345_n ) capacitor c=2.32325e-19
cc_215 ( N_mirror_c_241_p N_vdd_c_346_n ) capacitor c=0.00189043f
cc_216 ( N_mirror_c_247_p N_vdd_c_346_n ) capacitor c=6.66512e-19
cc_217 ( N_mirror_MP2_g N_vdd_c_346_n ) capacitor c=0.186175f
cc_218 ( N_mirror_MP2_g N_vdd_c_349_n ) capacitor c=0.187335f
cc_219 ( N_mirror_c_239_p N_vdd_c_350_n ) capacitor c=2.29929e-19
cc_220 ( N_mirror_MP1_g N_vdd_c_350_n ) capacitor c=0.00256573f
cc_221 ( N_mirror_MP2_g N_vdd_c_352_n ) capacitor c=0.00256573f
cc_222 ( N_mirror_c_234_p N_vdd_c_353_n ) capacitor c=0.00441065f
cc_223 ( N_mirror_MP1_g N_vdd_c_353_n ) capacitor c=0.00731143f
cc_224 ( N_mirror_c_234_p N_vdd_c_355_n ) capacitor c=0.00876342f
cc_225 ( N_mirror_MP1_g N_vdd_c_355_n ) capacitor c=0.0313171f
cc_226 ( N_mirror_MP1_g N_vdd_c_357_n ) capacitor c=0.0023738f
cc_227 ( N_mirror_MP1_g N_vdd_c_358_n ) capacitor c=0.00777764f
cc_228 ( N_mirror_c_234_p N_vdd_c_359_n ) capacitor c=0.0193397f
cc_229 ( N_mirror_c_236_p N_vdd_c_359_n ) capacitor c=4.59123e-19
cc_230 ( N_mirror_c_239_p N_vdd_c_359_n ) capacitor c=0.00354563f
cc_231 ( N_mirror_MP1_d N_vdd_c_359_n ) capacitor c=0.00296605f
cc_232 ( N_mirror_MP1_g N_vdd_c_359_n ) capacitor c=0.0235043f
cc_233 ( N_mirror_MP1_g N_vdd_c_364_n ) capacitor c=0.00940221f
cc_234 ( N_mirror_c_234_p N_vdd_c_365_n ) capacitor c=0.00929646f
cc_235 ( N_mirror_c_234_p N_vdd_c_314_n ) capacitor c=0.120717f
cc_236 ( N_mirror_MP2_g N_vdd_c_367_n ) capacitor c=0.0663323f
cc_237 ( N_mirror_c_234_p N_vdd_c_368_n ) capacitor c=6.65841e-19
cc_238 ( N_mirror_c_236_p N_vdd_c_368_n ) capacitor c=4.58023e-19
cc_239 ( N_mirror_c_239_p N_vdd_c_368_n ) capacitor c=0.00238886f
cc_240 ( N_mirror_c_233_p N_vdd_c_371_n ) capacitor c=2.3458e-19
cc_241 ( N_mirror_c_234_p N_vdd_c_371_n ) capacitor c=5.72583e-19
cc_242 ( N_mirror_c_236_p N_vdd_c_371_n ) capacitor c=4.76769e-19
cc_243 ( N_mirror_c_239_p N_vdd_c_371_n ) capacitor c=0.00307644f
cc_244 ( N_mirror_MP1_g N_vdd_c_371_n ) capacitor c=0.00544354f
cc_245 ( N_mirror_c_233_p N_vdd_MP1_s ) capacitor c=0.00373897f
cc_246 ( N_mirror_c_234_p N_vdd_MP1_s ) capacitor c=0.0038414f
cc_247 ( N_mirror_c_229_n N_vout_c_494_n ) capacitor c=8.48894e-19
cc_248 ( N_mirror_c_246_p N_vout_c_494_n ) capacitor c=0.00141145f
cc_249 ( N_mirror_MP2_g N_vout_c_494_n ) capacitor c=0.00518186f
cc_250 ( N_mirror_MP2_g N_vout_c_497_n ) capacitor c=0.373662f
cc_251 ( N_mirror_c_235_p N_vout_c_487_n ) capacitor c=0.00163777f
cc_252 ( N_mirror_c_229_n N_vout_c_487_n ) capacitor c=0.0282373f
cc_253 ( N_mirror_c_241_p N_vout_c_487_n ) capacitor c=0.0105932f
cc_254 ( N_mirror_c_246_p N_vout_c_487_n ) capacitor c=0.00730859f
cc_255 ( N_mirror_c_235_p N_vout_c_502_n ) capacitor c=3.00371e-19
cc_256 ( N_mirror_c_229_n N_vout_c_502_n ) capacitor c=0.00800242f
cc_257 ( N_mirror_c_241_p N_vout_c_502_n ) capacitor c=0.00600155f
cc_258 ( N_mirror_c_246_p N_vout_c_502_n ) capacitor c=5.50401e-19
cc_259 ( N_mirror_MP2_g N_vout_c_502_n ) capacitor c=0.00275213f
cc_260 ( N_mirror_c_214_n N_vinp_c_533_n ) capacitor c=0.00189067f
cc_261 ( N_mirror_c_214_n N_vinp_c_535_n ) capacitor c=7.29523e-19
cc_262 ( N_mirror_c_214_n N_vinp_MN1_g ) capacitor c=0.335718f
cc_263 ( N_mirror_c_220_n N_vinp_MN1_g ) capacitor c=0.00277842f
cc_264 ( N_mirror_c_221_n N_vinp_MN1_g ) capacitor c=0.00944948f
cc_265 ( N_mirror_c_228_n N_vinp_MN1_g ) capacitor c=0.00346982f
cc_266 ( N_vdd_D0_noxref_neg N_vout_c_494_n ) capacitor c=0.00228683f
cc_267 ( N_vdd_c_346_n N_vout_c_494_n ) capacitor c=2.5215e-19
cc_268 ( N_vdd_D0_noxref_neg N_vout_c_497_n ) capacitor c=0.450399f
cc_269 ( N_vdd_c_345_n N_vout_c_497_n ) capacitor c=2.32325e-19
cc_270 ( N_vdd_c_346_n N_vout_c_497_n ) capacitor c=0.0290542f
cc_271 ( N_vdd_c_349_n N_vout_c_497_n ) capacitor c=0.0294419f
cc_272 ( N_vdd_c_365_n N_vout_c_497_n ) capacitor c=0.133157f
cc_273 ( N_vdd_c_367_n N_vout_c_497_n ) capacitor c=0.0209899f
cc_274 ( N_vdd_MP2_s N_vout_c_497_n ) capacitor c=0.00761413f
cc_275 ( N_vdd_D0_noxref_neg N_vout_c_487_n ) capacitor c=0.0176339f
cc_276 ( N_vdd_D0_noxref_neg N_vout_c_502_n ) capacitor c=0.00739428f
cc_277 ( N_vdd_c_346_n N_vout_c_502_n ) capacitor c=2.76292e-19
cc_278 ( N_vdd_D0_noxref_neg N_vout_MP2_d ) capacitor c=0.159206f
cc_279 ( N_vdd_c_346_n N_vout_MP2_d ) capacitor c=0.00387517f
cc_280 ( N_vdd_c_349_n N_vout_MP2_d ) capacitor c=0.00373897f
cc_281 ( N_vdd_c_367_n N_vout_MP2_d ) capacitor c=0.00391227f
cc_282 ( N_vout_c_473_n N_vinn_c_555_n ) capacitor c=0.00193458f
cc_283 ( N_vout_c_473_n N_vinn_c_566_n ) capacitor c=6.81074e-19
cc_284 ( N_vout_c_473_n N_vinn_MN2_g ) capacitor c=0.335718f
cc_285 ( N_vout_c_478_n N_vinn_MN2_g ) capacitor c=0.00277842f
cc_286 ( N_vout_c_480_n N_vinn_MN2_g ) capacitor c=0.00633433f
cc_287 ( N_vout_c_491_n N_vinn_MN2_g ) capacitor c=0.00279292f
cc_288 ( N_vout_c_481_n N_vinn_MN2_g ) capacitor c=0.059104f
