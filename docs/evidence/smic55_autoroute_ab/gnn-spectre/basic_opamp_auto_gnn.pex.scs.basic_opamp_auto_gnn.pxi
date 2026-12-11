// File: basic_opamp_auto_gnn.pex.scs.basic_opamp_auto_gnn.pxi
// Created: Fri Dec 11 19:42:18 2026
// 
simulator lang=spectre
x_PM_basic_opamp_auto_gnn\%tail ( N_tail_c_1_p N_tail_c_2_p N_tail_c_3_p \
 N_tail_c_4_p N_tail_c_5_p N_tail_c_6_p N_tail_c_7_p N_tail_c_8_p N_tail_c_9_p \
 N_tail_c_10_p N_tail_c_11_p N_tail_c_12_p N_tail_c_13_p N_tail_c_14_p \
 N_tail_c_15_p N_tail_MN1_s N_tail_MNTAIL_d N_tail_MN2_s vss )  \
 PM_basic_opamp_auto_gnn\%tail
x_PM_basic_opamp_auto_gnn\%vss ( N_vss_D0_noxref_pos N_vss_c_98_n \
 N_vss_c_100_n N_vss_c_148_p N_vss_c_122_p N_vss_c_123_p N_vss_c_128_p \
 N_vss_c_138_p N_vss_c_104_n N_vss_c_149_p N_vss_c_140_p vss N_vss_c_106_n \
 N_vss_c_108_n N_vss_c_131_p N_vss_c_132_p N_vss_c_200_p N_vss_c_201_p \
 N_vss_c_133_p N_vss_c_125_p N_vss_MNTAIL_s N_vss_MNREF_s vss )  \
 PM_basic_opamp_auto_gnn\%vss
x_PM_basic_opamp_auto_gnn\%mirror ( N_mirror_c_249_p N_mirror_c_229_n \
 N_mirror_c_250_p N_mirror_c_251_p N_mirror_c_252_p N_mirror_c_235_n \
 N_mirror_c_253_p N_mirror_c_254_p N_mirror_c_236_n N_mirror_c_243_n \
 N_mirror_c_244_n N_mirror_c_256_p N_mirror_c_245_n N_mirror_c_246_n \
 N_mirror_c_258_p N_mirror_c_247_n N_mirror_c_259_p N_mirror_c_260_p \
 N_mirror_c_261_p N_mirror_c_262_p N_mirror_c_263_p N_mirror_c_264_p \
 N_mirror_c_265_p N_mirror_MN1_d N_mirror_MP1_d N_mirror_MP1_g N_mirror_MP2_g \
 vss )  PM_basic_opamp_auto_gnn\%mirror
x_PM_basic_opamp_auto_gnn\%vdd ( N_vdd_D0_noxref_neg N_vdd_c_356_n \
 N_vdd_c_362_n N_vdd_c_365_n N_vdd_c_366_n N_vdd_c_369_n N_vdd_c_370_n \
 N_vdd_c_372_n vdd N_vdd_c_373_n N_vdd_c_375_n N_vdd_c_377_n N_vdd_c_378_n \
 N_vdd_c_379_n N_vdd_c_384_n N_vdd_c_385_n N_vdd_c_335_n N_vdd_c_387_n \
 N_vdd_c_388_n N_vdd_c_391_n N_vdd_MP1_s N_vdd_MP2_s vss )  \
 PM_basic_opamp_auto_gnn\%vdd
x_PM_basic_opamp_auto_gnn\%ibias ( N_ibias_c_426_n N_ibias_c_427_n \
 N_ibias_c_433_n N_ibias_c_442_n N_ibias_c_445_n ibias N_ibias_c_450_n \
 N_ibias_c_419_n N_ibias_c_420_n N_ibias_c_461_n N_ibias_c_466_n \
 N_ibias_c_467_n N_ibias_c_469_n N_ibias_c_470_n N_ibias_c_471_n \
 N_ibias_c_475_n N_ibias_c_479_n N_ibias_c_421_n N_ibias_c_482_n \
 N_ibias_c_484_n N_ibias_c_488_n N_ibias_c_489_n N_ibias_MNREF_d \
 N_ibias_MNTAIL_g N_ibias_MNREF_g vss )  PM_basic_opamp_auto_gnn\%ibias
x_PM_basic_opamp_auto_gnn\%vout ( N_vout_c_510_n N_vout_c_532_n N_vout_c_515_n \
 N_vout_c_533_n vout N_vout_c_536_n N_vout_c_541_n N_vout_c_516_n \
 N_vout_c_525_n N_vout_c_546_n N_vout_c_526_n N_vout_c_527_n N_vout_c_528_n \
 N_vout_c_529_n N_vout_c_518_n N_vout_MN2_d N_vout_MP2_d vss )  \
 PM_basic_opamp_auto_gnn\%vout
x_PM_basic_opamp_auto_gnn\%vinp ( N_vinp_c_577_n vinp N_vinp_c_578_n \
 N_vinp_c_580_n N_vinp_c_581_n N_vinp_c_582_n N_vinp_c_593_n N_vinp_MN1_g vss ) \
 PM_basic_opamp_auto_gnn\%vinp
x_PM_basic_opamp_auto_gnn\%vinn ( N_vinn_c_609_n vinn N_vinn_c_602_n \
 N_vinn_c_612_n N_vinn_c_613_n N_vinn_c_603_n N_vinn_c_615_n N_vinn_MN2_g )  \
 PM_basic_opamp_auto_gnn\%vinn
cc_1 ( N_tail_c_1_p N_vss_D0_noxref_pos ) capacitor c=0.205368f
cc_2 ( N_tail_c_2_p N_vss_D0_noxref_pos ) capacitor c=0.203367f
cc_3 ( N_tail_c_3_p N_vss_D0_noxref_pos ) capacitor c=0.16293f
cc_4 ( N_tail_c_4_p N_vss_D0_noxref_pos ) capacitor c=0.205368f
cc_5 ( N_tail_c_5_p N_vss_D0_noxref_pos ) capacitor c=0.199483f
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
cc_17 ( N_tail_MNTAIL_d N_vss_D0_noxref_pos ) capacitor c=0.061116f
cc_18 ( N_tail_MN2_s N_vss_D0_noxref_pos ) capacitor c=0.145398f
cc_19 ( N_tail_c_3_p N_vss_c_98_n ) capacitor c=0.0329587f
cc_20 ( N_tail_MNTAIL_d N_vss_c_98_n ) capacitor c=0.00450832f
cc_21 ( N_tail_c_3_p N_vss_c_100_n ) capacitor c=0.0323747f
cc_22 ( N_tail_c_7_p N_vss_c_100_n ) capacitor c=6.99602e-19
cc_23 ( N_tail_c_13_p N_vss_c_100_n ) capacitor c=0.00183779f
cc_24 ( N_tail_MNTAIL_d N_vss_c_100_n ) capacitor c=0.0049399f
cc_25 ( N_tail_c_3_p N_vss_c_104_n ) capacitor c=5.69689e-19
cc_26 ( N_tail_MNTAIL_d N_vss_c_104_n ) capacitor c=3.65066e-19
cc_27 ( N_tail_c_3_p N_vss_c_106_n ) capacitor c=0.0196151f
cc_28 ( N_tail_MNTAIL_d N_vss_c_106_n ) capacitor c=0.00391227f
cc_29 ( N_tail_c_3_p N_vss_c_108_n ) capacitor c=0.00754146f
cc_30 ( N_tail_c_3_p N_vss_MNTAIL_s ) capacitor c=0.0091221f
cc_31 ( N_tail_c_1_p N_mirror_c_229_n ) capacitor c=0.0227044f
cc_32 ( N_tail_c_2_p N_mirror_c_229_n ) capacitor c=0.0256561f
cc_33 ( N_tail_c_9_p N_mirror_c_229_n ) capacitor c=0.0200724f
cc_34 ( N_tail_c_10_p N_mirror_c_229_n ) capacitor c=0.24264f
cc_35 ( N_tail_c_12_p N_mirror_c_229_n ) capacitor c=0.00137911f
cc_36 ( N_tail_MN1_s N_mirror_c_229_n ) capacitor c=0.00686591f
cc_37 ( N_tail_c_2_p N_mirror_c_235_n ) capacitor c=2.46726e-19
cc_38 ( N_tail_c_2_p N_mirror_c_236_n ) capacitor c=0.00404563f
cc_39 ( N_tail_c_1_p N_mirror_MN1_d ) capacitor c=0.0033269f
cc_40 ( N_tail_c_2_p N_mirror_MN1_d ) capacitor c=0.00353178f
cc_41 ( N_tail_c_9_p N_mirror_MN1_d ) capacitor c=0.00391227f
cc_42 ( N_tail_c_3_p N_ibias_c_419_n ) capacitor c=0.00194614f
cc_43 ( N_tail_c_3_p N_ibias_c_420_n ) capacitor c=0.00124653f
cc_44 ( N_tail_c_3_p N_ibias_c_421_n ) capacitor c=6.19889e-19
cc_45 ( N_tail_c_3_p N_ibias_MNTAIL_g ) capacitor c=0.123725f
cc_46 ( N_tail_c_7_p N_ibias_MNTAIL_g ) capacitor c=0.00274648f
cc_47 ( N_tail_c_10_p N_ibias_MNTAIL_g ) capacitor c=0.00160205f
cc_48 ( N_tail_c_13_p N_ibias_MNTAIL_g ) capacitor c=0.00347668f
cc_49 ( N_tail_c_4_p N_vout_c_510_n ) capacitor c=0.0264486f
cc_50 ( N_tail_c_5_p N_vout_c_510_n ) capacitor c=0.025608f
cc_51 ( N_tail_c_11_p N_vout_c_510_n ) capacitor c=0.0200724f
cc_52 ( N_tail_c_15_p N_vout_c_510_n ) capacitor c=0.00216109f
cc_53 ( N_tail_MN2_s N_vout_c_510_n ) capacitor c=0.00686591f
cc_54 ( N_tail_c_5_p N_vout_c_515_n ) capacitor c=2.46726e-19
cc_55 ( N_tail_c_5_p N_vout_c_516_n ) capacitor c=0.0185756f
cc_56 ( N_tail_MN2_s N_vout_c_516_n ) capacitor c=0.00257127f
cc_57 ( N_tail_c_5_p N_vout_c_518_n ) capacitor c=0.0014863f
cc_58 ( N_tail_c_4_p N_vout_MN2_d ) capacitor c=0.0033269f
cc_59 ( N_tail_c_5_p N_vout_MN2_d ) capacitor c=0.00353178f
cc_60 ( N_tail_c_11_p N_vout_MN2_d ) capacitor c=0.00391227f
cc_61 ( N_tail_c_10_p N_vinp_c_577_n ) capacitor c=9.08292e-19
cc_62 ( N_tail_c_1_p N_vinp_c_578_n ) capacitor c=0.00124653f
cc_63 ( N_tail_c_10_p N_vinp_c_578_n ) capacitor c=0.0305451f
cc_64 ( N_tail_c_1_p N_vinp_c_580_n ) capacitor c=0.00193458f
cc_65 ( N_tail_c_1_p N_vinp_c_581_n ) capacitor c=6.81074e-19
cc_66 ( N_tail_c_10_p N_vinp_c_582_n ) capacitor c=0.00132237f
cc_67 ( N_tail_c_1_p N_vinp_MN1_g ) capacitor c=0.16755f
cc_68 ( N_tail_c_2_p N_vinp_MN1_g ) capacitor c=0.167745f
cc_69 ( N_tail_c_6_p N_vinp_MN1_g ) capacitor c=0.00256573f
cc_70 ( N_tail_c_9_p N_vinp_MN1_g ) capacitor c=0.0613858f
cc_71 ( N_tail_c_12_p N_vinp_MN1_g ) capacitor c=0.00677843f
cc_72 ( N_tail_c_4_p vinn ) capacitor c=0.00124653f
cc_73 ( N_tail_c_4_p N_vinn_c_602_n ) capacitor c=0.00193458f
cc_74 ( N_tail_c_4_p N_vinn_c_603_n ) capacitor c=6.81074e-19
cc_75 ( N_tail_c_4_p N_vinn_MN2_g ) capacitor c=0.16755f
cc_76 ( N_tail_c_5_p N_vinn_MN2_g ) capacitor c=0.168606f
cc_77 ( N_tail_c_8_p N_vinn_MN2_g ) capacitor c=0.00256573f
cc_78 ( N_tail_c_11_p N_vinn_MN2_g ) capacitor c=0.0613858f
cc_79 ( N_tail_c_15_p N_vinn_MN2_g ) capacitor c=0.00678203f
cc_80 ( N_vss_D0_noxref_pos N_mirror_c_229_n ) capacitor c=0.403141f
cc_81 ( N_vss_D0_noxref_pos N_mirror_c_235_n ) capacitor c=0.00430718f
cc_82 ( N_vss_D0_noxref_pos N_mirror_c_236_n ) capacitor c=0.0141899f
cc_83 ( N_vss_D0_noxref_pos N_mirror_c_243_n ) capacitor c=0.24635f
cc_84 ( N_vss_D0_noxref_pos N_mirror_c_244_n ) capacitor c=0.0298218f
cc_85 ( N_vss_D0_noxref_pos N_mirror_c_245_n ) capacitor c=0.197178f
cc_86 ( N_vss_D0_noxref_pos N_mirror_c_246_n ) capacitor c=0.0231447f
cc_87 ( N_vss_D0_noxref_pos N_mirror_c_247_n ) capacitor c=0.00719959f
cc_88 ( N_vss_D0_noxref_pos N_mirror_MN1_d ) capacitor c=0.145063f
cc_89 ( N_vss_D0_noxref_pos N_vdd_c_335_n ) capacitor c=0.104516f
cc_90 ( N_vss_D0_noxref_pos N_ibias_c_426_n ) capacitor c=0.00269693f
cc_91 ( N_vss_D0_noxref_pos N_ibias_c_427_n ) capacitor c=0.0805349f
cc_92 ( N_vss_c_122_p N_ibias_c_427_n ) capacitor c=0.00218098f
cc_93 ( N_vss_c_123_p N_ibias_c_427_n ) capacitor c=0.0287121f
cc_94 ( N_vss_c_106_n N_ibias_c_427_n ) capacitor c=2.62096e-19
cc_95 ( N_vss_c_125_p N_ibias_c_427_n ) capacitor c=2.39837e-19
cc_96 ( N_vss_MNREF_s N_ibias_c_427_n ) capacitor c=0.00450832f
cc_97 ( N_vss_D0_noxref_pos N_ibias_c_433_n ) capacitor c=0.0818115f
cc_98 ( N_vss_c_128_p N_ibias_c_433_n ) capacitor c=0.029854f
cc_99 ( N_vss_c_106_n N_ibias_c_433_n ) capacitor c=2.62096e-19
cc_100 ( N_vss_c_108_n N_ibias_c_433_n ) capacitor c=0.00394919f
cc_101 ( N_vss_c_131_p N_ibias_c_433_n ) capacitor c=0.00776634f
cc_102 ( N_vss_c_132_p N_ibias_c_433_n ) capacitor c=0.0187426f
cc_103 ( N_vss_c_133_p N_ibias_c_433_n ) capacitor c=0.0105239f
cc_104 ( N_vss_c_125_p N_ibias_c_433_n ) capacitor c=2.39837e-19
cc_105 ( N_vss_MNREF_s N_ibias_c_433_n ) capacitor c=0.00450832f
cc_106 ( N_vss_D0_noxref_pos N_ibias_c_442_n ) capacitor c=6.02263e-19
cc_107 ( N_vss_c_122_p N_ibias_c_442_n ) capacitor c=0.00546671f
cc_108 ( N_vss_c_138_p N_ibias_c_442_n ) capacitor c=0.00210375f
cc_109 ( N_vss_D0_noxref_pos N_ibias_c_445_n ) capacitor c=0.00178082f
cc_110 ( N_vss_c_140_p N_ibias_c_445_n ) capacitor c=7.10318e-19
cc_111 ( N_vss_c_106_n N_ibias_c_445_n ) capacitor c=5.61478e-19
cc_112 ( N_vss_c_132_p N_ibias_c_445_n ) capacitor c=4.86579e-19
cc_113 ( N_vss_c_125_p N_ibias_c_445_n ) capacitor c=5.31338e-19
cc_114 ( N_vss_D0_noxref_pos N_ibias_c_450_n ) capacitor c=0.0951232f
cc_115 ( N_vss_c_98_n N_ibias_c_450_n ) capacitor c=0.00124653f
cc_116 ( N_vss_D0_noxref_pos N_ibias_c_419_n ) capacitor c=0.0738919f
cc_117 ( N_vss_c_98_n N_ibias_c_419_n ) capacitor c=0.00194614f
cc_118 ( N_vss_c_148_p N_ibias_c_419_n ) capacitor c=0.00867001f
cc_119 ( N_vss_c_149_p N_ibias_c_419_n ) capacitor c=9.53336e-19
cc_120 ( N_vss_D0_noxref_pos N_ibias_c_420_n ) capacitor c=0.127894f
cc_121 ( N_vss_c_148_p N_ibias_c_420_n ) capacitor c=0.0300769f
cc_122 ( N_vss_c_122_p N_ibias_c_420_n ) capacitor c=0.0112958f
cc_123 ( N_vss_c_149_p N_ibias_c_420_n ) capacitor c=0.00136237f
cc_124 ( vss N_ibias_c_420_n ) capacitor c=0.00136237f
cc_125 ( N_vss_D0_noxref_pos N_ibias_c_461_n ) capacitor c=0.0528795f
cc_126 ( N_vss_c_148_p N_ibias_c_461_n ) capacitor c=0.0128579f
cc_127 ( N_vss_c_122_p N_ibias_c_461_n ) capacitor c=0.0310725f
cc_128 ( N_vss_c_138_p N_ibias_c_461_n ) capacitor c=0.00368128f
cc_129 ( N_vss_c_149_p N_ibias_c_461_n ) capacitor c=0.00116879f
cc_130 ( N_vss_D0_noxref_pos N_ibias_c_466_n ) capacitor c=0.160823f
cc_131 ( N_vss_D0_noxref_pos N_ibias_c_467_n ) capacitor c=0.00642034f
cc_132 ( N_vss_c_122_p N_ibias_c_467_n ) capacitor c=0.00754666f
cc_133 ( N_vss_D0_noxref_pos N_ibias_c_469_n ) capacitor c=0.00681933f
cc_134 ( N_vss_D0_noxref_pos N_ibias_c_470_n ) capacitor c=0.00563644f
cc_135 ( N_vss_D0_noxref_pos N_ibias_c_471_n ) capacitor c=0.00661057f
cc_136 ( N_vss_c_106_n N_ibias_c_471_n ) capacitor c=0.0035344f
cc_137 ( N_vss_c_132_p N_ibias_c_471_n ) capacitor c=0.00602164f
cc_138 ( N_vss_c_125_p N_ibias_c_471_n ) capacitor c=0.0058339f
cc_139 ( N_vss_D0_noxref_pos N_ibias_c_475_n ) capacitor c=0.0101238f
cc_140 ( N_vss_c_122_p N_ibias_c_475_n ) capacitor c=0.00350192f
cc_141 ( N_vss_c_123_p N_ibias_c_475_n ) capacitor c=0.00198957f
cc_142 ( N_vss_c_138_p N_ibias_c_475_n ) capacitor c=0.00350629f
cc_143 ( N_vss_D0_noxref_pos N_ibias_c_479_n ) capacitor c=0.0163399f
cc_144 ( N_vss_c_98_n N_ibias_c_479_n ) capacitor c=6.19889e-19
cc_145 ( N_vss_D0_noxref_pos N_ibias_c_421_n ) capacitor c=0.0163399f
cc_146 ( N_vss_D0_noxref_pos N_ibias_c_482_n ) capacitor c=0.0110114f
cc_147 ( N_vss_c_122_p N_ibias_c_482_n ) capacitor c=0.0055388f
cc_148 ( N_vss_D0_noxref_pos N_ibias_c_484_n ) capacitor c=0.0105721f
cc_149 ( N_vss_c_122_p N_ibias_c_484_n ) capacitor c=0.00627843f
cc_150 ( N_vss_c_123_p N_ibias_c_484_n ) capacitor c=7.85851e-19
cc_151 ( N_vss_c_138_p N_ibias_c_484_n ) capacitor c=0.00337523f
cc_152 ( N_vss_D0_noxref_pos N_ibias_c_488_n ) capacitor c=0.00559799f
cc_153 ( N_vss_D0_noxref_pos N_ibias_c_489_n ) capacitor c=0.00516944f
cc_154 ( N_vss_c_122_p N_ibias_c_489_n ) capacitor c=0.00186147f
cc_155 ( N_vss_D0_noxref_pos N_ibias_MNREF_d ) capacitor c=0.061268f
cc_156 ( N_vss_c_122_p N_ibias_MNREF_d ) capacitor c=0.00367545f
cc_157 ( N_vss_c_123_p N_ibias_MNREF_d ) capacitor c=0.00470351f
cc_158 ( N_vss_c_128_p N_ibias_MNREF_d ) capacitor c=0.00450832f
cc_159 ( N_vss_c_132_p N_ibias_MNREF_d ) capacitor c=0.00300355f
cc_160 ( N_vss_D0_noxref_pos N_ibias_MNTAIL_g ) capacitor c=0.0389725f
cc_161 ( N_vss_c_98_n N_ibias_MNTAIL_g ) capacitor c=0.0611362f
cc_162 ( N_vss_c_100_n N_ibias_MNTAIL_g ) capacitor c=0.0617383f
cc_163 ( N_vss_c_104_n N_ibias_MNTAIL_g ) capacitor c=0.00281837f
cc_164 ( N_vss_c_106_n N_ibias_MNTAIL_g ) capacitor c=0.0357644f
cc_165 ( N_vss_D0_noxref_pos N_ibias_MNREF_g ) capacitor c=0.0407266f
cc_166 ( N_vss_c_123_p N_ibias_MNREF_g ) capacitor c=0.0752838f
cc_167 ( N_vss_c_128_p N_ibias_MNREF_g ) capacitor c=0.0634292f
cc_168 ( N_vss_c_140_p N_ibias_MNREF_g ) capacitor c=0.00318425f
cc_169 ( N_vss_c_132_p N_ibias_MNREF_g ) capacitor c=0.0180567f
cc_170 ( N_vss_c_200_p N_ibias_MNREF_g ) capacitor c=0.0056539f
cc_171 ( N_vss_c_201_p N_ibias_MNREF_g ) capacitor c=0.0113947f
cc_172 ( N_vss_c_133_p N_ibias_MNREF_g ) capacitor c=0.00842497f
cc_173 ( N_vss_c_125_p N_ibias_MNREF_g ) capacitor c=0.00284987f
cc_174 ( N_vss_D0_noxref_pos N_vout_c_510_n ) capacitor c=0.403388f
cc_175 ( N_vss_D0_noxref_pos N_vout_c_515_n ) capacitor c=0.00430718f
cc_176 ( N_vss_D0_noxref_pos N_vout_c_516_n ) capacitor c=0.0587482f
cc_177 ( N_vss_D0_noxref_pos N_vout_c_525_n ) capacitor c=0.013704f
cc_178 ( N_vss_D0_noxref_pos N_vout_c_526_n ) capacitor c=0.203858f
cc_179 ( N_vss_D0_noxref_pos N_vout_c_527_n ) capacitor c=0.0166217f
cc_180 ( N_vss_D0_noxref_pos N_vout_c_528_n ) capacitor c=0.00995945f
cc_181 ( N_vss_D0_noxref_pos N_vout_c_529_n ) capacitor c=0.11653f
cc_182 ( N_vss_D0_noxref_pos N_vout_c_518_n ) capacitor c=0.0179937f
cc_183 ( N_vss_D0_noxref_pos N_vout_MN2_d ) capacitor c=0.145063f
cc_184 ( N_vss_D0_noxref_pos N_vinp_c_577_n ) capacitor c=0.00214653f
cc_185 ( N_vss_D0_noxref_pos N_vinp_c_578_n ) capacitor c=0.104183f
cc_186 ( N_vss_D0_noxref_pos N_vinp_c_580_n ) capacitor c=0.0625457f
cc_187 ( N_vss_D0_noxref_pos N_vinp_c_581_n ) capacitor c=0.0288239f
cc_188 ( N_vss_D0_noxref_pos N_vinp_c_582_n ) capacitor c=0.0270746f
cc_189 ( N_vss_D0_noxref_pos N_vinp_c_593_n ) capacitor c=0.00554389f
cc_190 ( N_vss_D0_noxref_pos N_vinp_MN1_g ) capacitor c=0.0634928f
cc_191 ( N_vss_D0_noxref_pos N_vinn_c_609_n ) capacitor c=0.00214653f
cc_192 ( N_vss_D0_noxref_pos vinn ) capacitor c=0.0946789f
cc_193 ( N_vss_D0_noxref_pos N_vinn_c_602_n ) capacitor c=0.0817442f
cc_194 ( N_vss_D0_noxref_pos N_vinn_c_612_n ) capacitor c=0.0126791f
cc_195 ( N_vss_D0_noxref_pos N_vinn_c_613_n ) capacitor c=0.0288239f
cc_196 ( N_vss_D0_noxref_pos N_vinn_c_603_n ) capacitor c=0.0288239f
cc_197 ( N_vss_D0_noxref_pos N_vinn_c_615_n ) capacitor c=0.00559799f
cc_198 ( N_vss_D0_noxref_pos N_vinn_MN2_g ) capacitor c=0.0651623f
cc_199 ( N_mirror_c_249_p N_vdd_D0_noxref_neg ) capacitor c=0.00281646f
cc_200 ( N_mirror_c_250_p N_vdd_D0_noxref_neg ) capacitor c=0.00176983f
cc_201 ( N_mirror_c_251_p N_vdd_D0_noxref_neg ) capacitor c=0.222239f
cc_202 ( N_mirror_c_252_p N_vdd_D0_noxref_neg ) capacitor c=0.00206547f
cc_203 ( N_mirror_c_253_p N_vdd_D0_noxref_neg ) capacitor c=0.00185872f
cc_204 ( N_mirror_c_254_p N_vdd_D0_noxref_neg ) capacitor c=0.00631936f
cc_205 ( N_mirror_c_244_n N_vdd_D0_noxref_neg ) capacitor c=0.0163786f
cc_206 ( N_mirror_c_256_p N_vdd_D0_noxref_neg ) capacitor c=0.346537f
cc_207 ( N_mirror_c_246_n N_vdd_D0_noxref_neg ) capacitor c=0.0135553f
cc_208 ( N_mirror_c_258_p N_vdd_D0_noxref_neg ) capacitor c=0.0103776f
cc_209 ( N_mirror_c_259_p N_vdd_D0_noxref_neg ) capacitor c=0.00475826f
cc_210 ( N_mirror_c_260_p N_vdd_D0_noxref_neg ) capacitor c=0.0288694f
cc_211 ( N_mirror_c_261_p N_vdd_D0_noxref_neg ) capacitor c=0.0262667f
cc_212 ( N_mirror_c_262_p N_vdd_D0_noxref_neg ) capacitor c=0.0233505f
cc_213 ( N_mirror_c_263_p N_vdd_D0_noxref_neg ) capacitor c=0.0270746f
cc_214 ( N_mirror_c_264_p N_vdd_D0_noxref_neg ) capacitor c=0.00554389f
cc_215 ( N_mirror_c_265_p N_vdd_D0_noxref_neg ) capacitor c=0.00554389f
cc_216 ( N_mirror_MP1_d N_vdd_D0_noxref_neg ) capacitor c=0.160548f
cc_217 ( N_mirror_MP1_g N_vdd_D0_noxref_neg ) capacitor c=0.0656947f
cc_218 ( N_mirror_MP2_g N_vdd_D0_noxref_neg ) capacitor c=0.0656947f
cc_219 ( N_mirror_c_250_p N_vdd_c_356_n ) capacitor c=0.0147487f
cc_220 ( N_mirror_c_256_p N_vdd_c_356_n ) capacitor c=0.148791f
cc_221 ( N_mirror_c_258_p N_vdd_c_356_n ) capacitor c=0.00194278f
cc_222 ( N_mirror_c_260_p N_vdd_c_356_n ) capacitor c=6.81074e-19
cc_223 ( N_mirror_MP1_d N_vdd_c_356_n ) capacitor c=0.00373897f
cc_224 ( N_mirror_MP1_g N_vdd_c_356_n ) capacitor c=0.186201f
cc_225 ( N_mirror_c_251_p N_vdd_c_362_n ) capacitor c=0.0278813f
cc_226 ( N_mirror_MP1_d N_vdd_c_362_n ) capacitor c=0.0038414f
cc_227 ( N_mirror_MP1_g N_vdd_c_362_n ) capacitor c=0.189408f
cc_228 ( N_mirror_c_251_p N_vdd_c_365_n ) capacitor c=2.32325e-19
cc_229 ( N_mirror_c_246_n N_vdd_c_366_n ) capacitor c=0.00188016f
cc_230 ( N_mirror_c_263_p N_vdd_c_366_n ) capacitor c=7.25117e-19
cc_231 ( N_mirror_MP2_g N_vdd_c_366_n ) capacitor c=0.187056f
cc_232 ( N_mirror_MP2_g N_vdd_c_369_n ) capacitor c=0.187335f
cc_233 ( N_mirror_c_256_p N_vdd_c_370_n ) capacitor c=2.29929e-19
cc_234 ( N_mirror_MP1_g N_vdd_c_370_n ) capacitor c=0.00256573f
cc_235 ( N_mirror_MP2_g N_vdd_c_372_n ) capacitor c=0.00256573f
cc_236 ( N_mirror_c_251_p N_vdd_c_373_n ) capacitor c=0.00441065f
cc_237 ( N_mirror_MP1_g N_vdd_c_373_n ) capacitor c=0.00731143f
cc_238 ( N_mirror_c_251_p N_vdd_c_375_n ) capacitor c=0.00876342f
cc_239 ( N_mirror_MP1_g N_vdd_c_375_n ) capacitor c=0.0313171f
cc_240 ( N_mirror_MP1_g N_vdd_c_377_n ) capacitor c=0.0023738f
cc_241 ( N_mirror_MP1_g N_vdd_c_378_n ) capacitor c=0.00777764f
cc_242 ( N_mirror_c_251_p N_vdd_c_379_n ) capacitor c=0.0193397f
cc_243 ( N_mirror_c_253_p N_vdd_c_379_n ) capacitor c=4.59123e-19
cc_244 ( N_mirror_c_256_p N_vdd_c_379_n ) capacitor c=0.00354563f
cc_245 ( N_mirror_MP1_d N_vdd_c_379_n ) capacitor c=0.00296605f
cc_246 ( N_mirror_MP1_g N_vdd_c_379_n ) capacitor c=0.0235043f
cc_247 ( N_mirror_MP1_g N_vdd_c_384_n ) capacitor c=0.00940221f
cc_248 ( N_mirror_c_251_p N_vdd_c_385_n ) capacitor c=0.00929646f
cc_249 ( N_mirror_c_251_p N_vdd_c_335_n ) capacitor c=0.120717f
cc_250 ( N_mirror_MP2_g N_vdd_c_387_n ) capacitor c=0.0663323f
cc_251 ( N_mirror_c_251_p N_vdd_c_388_n ) capacitor c=6.65841e-19
cc_252 ( N_mirror_c_253_p N_vdd_c_388_n ) capacitor c=4.58023e-19
cc_253 ( N_mirror_c_256_p N_vdd_c_388_n ) capacitor c=0.00238886f
cc_254 ( N_mirror_c_250_p N_vdd_c_391_n ) capacitor c=2.3458e-19
cc_255 ( N_mirror_c_251_p N_vdd_c_391_n ) capacitor c=5.72583e-19
cc_256 ( N_mirror_c_253_p N_vdd_c_391_n ) capacitor c=4.76769e-19
cc_257 ( N_mirror_c_256_p N_vdd_c_391_n ) capacitor c=0.00307644f
cc_258 ( N_mirror_MP1_g N_vdd_c_391_n ) capacitor c=0.00544354f
cc_259 ( N_mirror_c_250_p N_vdd_MP1_s ) capacitor c=0.00373897f
cc_260 ( N_mirror_c_251_p N_vdd_MP1_s ) capacitor c=0.0038414f
cc_261 ( N_mirror_MP2_g N_vout_c_532_n ) capacitor c=0.374996f
cc_262 ( N_mirror_c_245_n N_vout_c_533_n ) capacitor c=0.00120861f
cc_263 ( N_mirror_c_262_p N_vout_c_533_n ) capacitor c=9.25398e-19
cc_264 ( N_mirror_MP2_g N_vout_c_533_n ) capacitor c=0.00185303f
cc_265 ( N_mirror_c_252_p N_vout_c_536_n ) capacitor c=6.18363e-19
cc_266 ( N_mirror_c_245_n N_vout_c_536_n ) capacitor c=0.00495639f
cc_267 ( N_mirror_c_246_n N_vout_c_536_n ) capacitor c=0.00615471f
cc_268 ( N_mirror_c_262_p N_vout_c_536_n ) capacitor c=0.00197222f
cc_269 ( N_mirror_MP2_g N_vout_c_536_n ) capacitor c=0.00178631f
cc_270 ( N_mirror_MP2_g N_vout_c_541_n ) capacitor c=0.00560685f
cc_271 ( N_mirror_c_252_p N_vout_c_525_n ) capacitor c=0.00182789f
cc_272 ( N_mirror_c_245_n N_vout_c_525_n ) capacitor c=0.00119911f
cc_273 ( N_mirror_c_246_n N_vout_c_525_n ) capacitor c=0.00814405f
cc_274 ( N_mirror_MP2_g N_vout_c_525_n ) capacitor c=0.0542949f
cc_275 ( N_mirror_MP2_g N_vout_c_546_n ) capacitor c=0.00236469f
cc_276 ( N_mirror_c_252_p N_vout_c_526_n ) capacitor c=9.08292e-19
cc_277 ( N_mirror_c_245_n N_vout_c_526_n ) capacitor c=0.0212664f
cc_278 ( N_mirror_c_263_p N_vout_c_526_n ) capacitor c=0.00130423f
cc_279 ( N_mirror_c_229_n N_vinp_c_580_n ) capacitor c=0.00189067f
cc_280 ( N_mirror_c_229_n N_vinp_c_582_n ) capacitor c=7.29523e-19
cc_281 ( N_mirror_c_229_n N_vinp_MN1_g ) capacitor c=0.335718f
cc_282 ( N_mirror_c_235_n N_vinp_MN1_g ) capacitor c=0.00277842f
cc_283 ( N_mirror_c_236_n N_vinp_MN1_g ) capacitor c=0.00944948f
cc_284 ( N_mirror_c_243_n N_vinp_MN1_g ) capacitor c=0.00346982f
cc_285 ( N_vdd_D0_noxref_neg N_vout_c_532_n ) capacitor c=0.440226f
cc_286 ( N_vdd_c_365_n N_vout_c_532_n ) capacitor c=2.32325e-19
cc_287 ( N_vdd_c_366_n N_vout_c_532_n ) capacitor c=0.0283845f
cc_288 ( N_vdd_c_369_n N_vout_c_532_n ) capacitor c=0.0294419f
cc_289 ( N_vdd_c_385_n N_vout_c_532_n ) capacitor c=0.133157f
cc_290 ( N_vdd_c_387_n N_vout_c_532_n ) capacitor c=0.0209899f
cc_291 ( N_vdd_MP2_s N_vout_c_532_n ) capacitor c=0.00761413f
cc_292 ( N_vdd_D0_noxref_neg N_vout_c_533_n ) capacitor c=0.00410928f
cc_293 ( N_vdd_c_366_n N_vout_c_533_n ) capacitor c=2.21003e-19
cc_294 ( N_vdd_D0_noxref_neg N_vout_c_536_n ) capacitor c=0.00976252f
cc_295 ( N_vdd_c_366_n N_vout_c_536_n ) capacitor c=0.00296126f
cc_296 ( N_vdd_D0_noxref_neg N_vout_c_541_n ) capacitor c=0.00789804f
cc_297 ( N_vdd_D0_noxref_neg N_vout_c_525_n ) capacitor c=0.0165136f
cc_298 ( N_vdd_c_366_n N_vout_c_525_n ) capacitor c=0.0198565f
cc_299 ( N_vdd_MP2_s N_vout_c_525_n ) capacitor c=0.00375224f
cc_300 ( N_vdd_D0_noxref_neg N_vout_c_546_n ) capacitor c=0.00488604f
cc_301 ( N_vdd_c_366_n N_vout_c_526_n ) capacitor c=0.00894588f
cc_302 ( N_vdd_D0_noxref_neg N_vout_MP2_d ) capacitor c=0.159206f
cc_303 ( N_vdd_c_366_n N_vout_MP2_d ) capacitor c=0.00387517f
cc_304 ( N_vdd_c_369_n N_vout_MP2_d ) capacitor c=0.00373897f
cc_305 ( N_vdd_c_387_n N_vout_MP2_d ) capacitor c=0.00391227f
cc_306 ( N_vout_c_510_n N_vinn_c_602_n ) capacitor c=0.00193458f
cc_307 ( N_vout_c_510_n N_vinn_c_613_n ) capacitor c=6.81074e-19
cc_308 ( N_vout_c_510_n N_vinn_MN2_g ) capacitor c=0.335718f
cc_309 ( N_vout_c_515_n N_vinn_MN2_g ) capacitor c=0.00277842f
cc_310 ( N_vout_c_516_n N_vinn_MN2_g ) capacitor c=0.0613981f
cc_311 ( N_vout_c_518_n N_vinn_MN2_g ) capacitor c=0.007456f
