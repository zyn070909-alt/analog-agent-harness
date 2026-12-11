// File: basic_opamp_auto_pex_cal.pex.scs.basic_opamp_auto_pex_cal.pxi
// Created: Fri Dec 11 20:16:00 2026
// 
simulator lang=spectre
x_PM_basic_opamp_auto_pex_cal\%tail ( N_tail_c_1_p N_tail_c_2_p N_tail_c_3_p \
 N_tail_c_4_p N_tail_c_5_p N_tail_c_6_p N_tail_c_7_p N_tail_c_8_p N_tail_c_9_p \
 N_tail_c_10_p N_tail_c_11_p N_tail_c_12_p N_tail_c_13_p N_tail_c_14_p \
 N_tail_c_15_p N_tail_MN1_s N_tail_MNTAIL_d N_tail_MN2_s vss )  \
 PM_basic_opamp_auto_pex_cal\%tail
x_PM_basic_opamp_auto_pex_cal\%vss ( N_vss_D0_noxref_pos N_vss_c_98_n \
 N_vss_c_100_n N_vss_c_120_p N_vss_c_136_p N_vss_c_146_p N_vss_c_104_n \
 N_vss_c_142_p vss N_vss_c_106_n N_vss_c_130_p N_vss_c_122_p N_vss_c_131_p \
 N_vss_c_108_n N_vss_c_152_p N_vss_c_123_p N_vss_c_133_p N_vss_c_138_p \
 N_vss_c_134_p N_vss_c_135_p N_vss_MNTAIL_s N_vss_MNREF_s vss )  \
 PM_basic_opamp_auto_pex_cal\%vss
x_PM_basic_opamp_auto_pex_cal\%mirror ( N_mirror_c_235_p N_mirror_c_217_n \
 N_mirror_c_236_p N_mirror_c_237_p N_mirror_c_238_p N_mirror_c_223_n \
 N_mirror_c_239_p N_mirror_c_240_p N_mirror_c_224_n N_mirror_c_231_n \
 N_mirror_c_241_p N_mirror_c_242_p N_mirror_c_232_n N_mirror_c_244_p \
 N_mirror_c_245_p N_mirror_c_233_n N_mirror_c_246_p N_mirror_c_247_p \
 N_mirror_c_248_p N_mirror_c_249_p N_mirror_c_250_p N_mirror_c_251_p \
 N_mirror_c_252_p N_mirror_MN1_d N_mirror_MP1_d N_mirror_MP1_g N_mirror_MP2_g \
 vss )  PM_basic_opamp_auto_pex_cal\%mirror
x_PM_basic_opamp_auto_pex_cal\%vdd ( N_vdd_D0_noxref_neg N_vdd_c_339_n \
 N_vdd_c_345_n N_vdd_c_348_n N_vdd_c_349_n N_vdd_c_352_n N_vdd_c_353_n \
 N_vdd_c_355_n vdd N_vdd_c_356_n N_vdd_c_358_n N_vdd_c_360_n N_vdd_c_361_n \
 N_vdd_c_362_n N_vdd_c_367_n N_vdd_c_368_n N_vdd_c_317_n N_vdd_c_370_n \
 N_vdd_c_371_n N_vdd_c_374_n N_vdd_MP1_s N_vdd_MP2_s vss )  \
 PM_basic_opamp_auto_pex_cal\%vdd
x_PM_basic_opamp_auto_pex_cal\%ibias ( N_ibias_c_403_n N_ibias_c_404_n \
 N_ibias_c_409_n N_ibias_c_413_n N_ibias_c_421_n N_ibias_c_426_n \
 N_ibias_c_430_n N_ibias_c_434_n N_ibias_c_436_n N_ibias_c_438_n ibias \
 N_ibias_c_443_n N_ibias_c_397_n N_ibias_c_450_n N_ibias_c_452_n \
 N_ibias_c_453_n N_ibias_c_454_n N_ibias_c_398_n N_ibias_c_457_n \
 N_ibias_c_458_n N_ibias_c_460_n N_ibias_c_461_n N_ibias_MNREF_d \
 N_ibias_MNTAIL_g N_ibias_MNREF_g vss )  PM_basic_opamp_auto_pex_cal\%ibias
x_PM_basic_opamp_auto_pex_cal\%vout ( N_vout_c_479_n N_vout_c_500_n \
 N_vout_c_503_n N_vout_c_493_n N_vout_c_484_n vout N_vout_c_486_n \
 N_vout_c_497_n N_vout_c_487_n N_vout_c_508_n N_vout_MN2_d N_vout_MP2_d vss )  \
 PM_basic_opamp_auto_pex_cal\%vout
x_PM_basic_opamp_auto_pex_cal\%vinp ( N_vinp_c_536_n vinp N_vinp_c_537_n \
 N_vinp_c_539_n N_vinp_c_540_n N_vinp_c_541_n N_vinp_c_552_n N_vinp_MN1_g vss ) \
 PM_basic_opamp_auto_pex_cal\%vinp
x_PM_basic_opamp_auto_pex_cal\%vinn ( N_vinn_c_568_n vinn N_vinn_c_561_n \
 N_vinn_c_571_n N_vinn_c_572_n N_vinn_c_562_n N_vinn_c_574_n N_vinn_MN2_g )  \
 PM_basic_opamp_auto_pex_cal\%vinn
cc_1 ( N_tail_c_1_p N_vss_D0_noxref_pos ) capacitor c=0.205368f
cc_2 ( N_tail_c_2_p N_vss_D0_noxref_pos ) capacitor c=0.203367f
cc_3 ( N_tail_c_3_p N_vss_D0_noxref_pos ) capacitor c=0.164244f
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
cc_29 ( N_tail_c_3_p N_vss_c_108_n ) capacitor c=0.0150311f
cc_30 ( N_tail_c_3_p N_vss_MNTAIL_s ) capacitor c=0.0091221f
cc_31 ( N_tail_c_1_p N_mirror_c_217_n ) capacitor c=0.0227044f
cc_32 ( N_tail_c_2_p N_mirror_c_217_n ) capacitor c=0.0256561f
cc_33 ( N_tail_c_9_p N_mirror_c_217_n ) capacitor c=0.0200724f
cc_34 ( N_tail_c_10_p N_mirror_c_217_n ) capacitor c=0.24264f
cc_35 ( N_tail_c_12_p N_mirror_c_217_n ) capacitor c=0.00137911f
cc_36 ( N_tail_MN1_s N_mirror_c_217_n ) capacitor c=0.00686591f
cc_37 ( N_tail_c_2_p N_mirror_c_223_n ) capacitor c=2.46726e-19
cc_38 ( N_tail_c_2_p N_mirror_c_224_n ) capacitor c=0.00404563f
cc_39 ( N_tail_c_1_p N_mirror_MN1_d ) capacitor c=0.0033269f
cc_40 ( N_tail_c_2_p N_mirror_MN1_d ) capacitor c=0.00353178f
cc_41 ( N_tail_c_9_p N_mirror_MN1_d ) capacitor c=0.00391227f
cc_42 ( N_tail_c_3_p N_ibias_c_397_n ) capacitor c=0.00233167f
cc_43 ( N_tail_c_3_p N_ibias_c_398_n ) capacitor c=6.19889e-19
cc_44 ( N_tail_c_3_p N_ibias_MNTAIL_g ) capacitor c=0.123725f
cc_45 ( N_tail_c_7_p N_ibias_MNTAIL_g ) capacitor c=0.00274648f
cc_46 ( N_tail_c_10_p N_ibias_MNTAIL_g ) capacitor c=0.00160205f
cc_47 ( N_tail_c_13_p N_ibias_MNTAIL_g ) capacitor c=0.00347668f
cc_48 ( N_tail_c_4_p N_vout_c_479_n ) capacitor c=0.0264486f
cc_49 ( N_tail_c_5_p N_vout_c_479_n ) capacitor c=0.025608f
cc_50 ( N_tail_c_11_p N_vout_c_479_n ) capacitor c=0.0200724f
cc_51 ( N_tail_c_15_p N_vout_c_479_n ) capacitor c=0.00216109f
cc_52 ( N_tail_MN2_s N_vout_c_479_n ) capacitor c=0.00686591f
cc_53 ( N_tail_c_5_p N_vout_c_484_n ) capacitor c=2.46726e-19
cc_54 ( N_tail_c_5_p vout ) capacitor c=0.00161781f
cc_55 ( N_tail_c_5_p N_vout_c_486_n ) capacitor c=0.00100161f
cc_56 ( N_tail_c_5_p N_vout_c_487_n ) capacitor c=0.0185756f
cc_57 ( N_tail_MN2_s N_vout_c_487_n ) capacitor c=0.00257127f
cc_58 ( N_tail_c_4_p N_vout_MN2_d ) capacitor c=0.0033269f
cc_59 ( N_tail_c_5_p N_vout_MN2_d ) capacitor c=0.00353178f
cc_60 ( N_tail_c_11_p N_vout_MN2_d ) capacitor c=0.00391227f
cc_61 ( N_tail_c_10_p N_vinp_c_536_n ) capacitor c=9.08292e-19
cc_62 ( N_tail_c_1_p N_vinp_c_537_n ) capacitor c=0.00124653f
cc_63 ( N_tail_c_10_p N_vinp_c_537_n ) capacitor c=0.0305451f
cc_64 ( N_tail_c_1_p N_vinp_c_539_n ) capacitor c=0.00193458f
cc_65 ( N_tail_c_1_p N_vinp_c_540_n ) capacitor c=6.81074e-19
cc_66 ( N_tail_c_10_p N_vinp_c_541_n ) capacitor c=0.00132237f
cc_67 ( N_tail_c_1_p N_vinp_MN1_g ) capacitor c=0.16755f
cc_68 ( N_tail_c_2_p N_vinp_MN1_g ) capacitor c=0.167745f
cc_69 ( N_tail_c_6_p N_vinp_MN1_g ) capacitor c=0.00256573f
cc_70 ( N_tail_c_9_p N_vinp_MN1_g ) capacitor c=0.0613858f
cc_71 ( N_tail_c_12_p N_vinp_MN1_g ) capacitor c=0.00677843f
cc_72 ( N_tail_c_4_p vinn ) capacitor c=0.00124653f
cc_73 ( N_tail_c_4_p N_vinn_c_561_n ) capacitor c=0.00193458f
cc_74 ( N_tail_c_4_p N_vinn_c_562_n ) capacitor c=6.81074e-19
cc_75 ( N_tail_c_4_p N_vinn_MN2_g ) capacitor c=0.16755f
cc_76 ( N_tail_c_5_p N_vinn_MN2_g ) capacitor c=0.168606f
cc_77 ( N_tail_c_8_p N_vinn_MN2_g ) capacitor c=0.00256573f
cc_78 ( N_tail_c_11_p N_vinn_MN2_g ) capacitor c=0.0613858f
cc_79 ( N_tail_c_15_p N_vinn_MN2_g ) capacitor c=0.00678203f
cc_80 ( N_vss_D0_noxref_pos N_mirror_c_217_n ) capacitor c=0.403141f
cc_81 ( N_vss_D0_noxref_pos N_mirror_c_223_n ) capacitor c=0.00430718f
cc_82 ( N_vss_D0_noxref_pos N_mirror_c_224_n ) capacitor c=0.0141899f
cc_83 ( N_vss_D0_noxref_pos N_mirror_c_231_n ) capacitor c=0.276231f
cc_84 ( N_vss_D0_noxref_pos N_mirror_c_232_n ) capacitor c=0.114789f
cc_85 ( N_vss_D0_noxref_pos N_mirror_c_233_n ) capacitor c=0.00719959f
cc_86 ( N_vss_D0_noxref_pos N_mirror_MN1_d ) capacitor c=0.145063f
cc_87 ( N_vss_D0_noxref_pos N_vdd_c_317_n ) capacitor c=0.104516f
cc_88 ( N_vss_D0_noxref_pos N_ibias_c_403_n ) capacitor c=0.00269693f
cc_89 ( N_vss_D0_noxref_pos N_ibias_c_404_n ) capacitor c=0.142391f
cc_90 ( N_vss_c_120_p N_ibias_c_404_n ) capacitor c=0.00356932f
cc_91 ( vss N_ibias_c_404_n ) capacitor c=0.0287041f
cc_92 ( N_vss_c_122_p N_ibias_c_404_n ) capacitor c=0.015926f
cc_93 ( N_vss_c_123_p N_ibias_c_404_n ) capacitor c=0.00300024f
cc_94 ( N_vss_D0_noxref_pos N_ibias_c_409_n ) capacitor c=0.04613f
cc_95 ( N_vss_c_120_p N_ibias_c_409_n ) capacitor c=8.73882e-19
cc_96 ( vss N_ibias_c_409_n ) capacitor c=0.00500814f
cc_97 ( N_vss_c_122_p N_ibias_c_409_n ) capacitor c=0.0147918f
cc_98 ( N_vss_D0_noxref_pos N_ibias_c_413_n ) capacitor c=0.110672f
cc_99 ( N_vss_c_106_n N_ibias_c_413_n ) capacitor c=0.00434091f
cc_100 ( N_vss_c_130_p N_ibias_c_413_n ) capacitor c=0.010967f
cc_101 ( N_vss_c_131_p N_ibias_c_413_n ) capacitor c=0.0281393f
cc_102 ( N_vss_c_123_p N_ibias_c_413_n ) capacitor c=0.0217558f
cc_103 ( N_vss_c_133_p N_ibias_c_413_n ) capacitor c=0.0219492f
cc_104 ( N_vss_c_134_p N_ibias_c_413_n ) capacitor c=0.0157325f
cc_105 ( N_vss_c_135_p N_ibias_c_413_n ) capacitor c=0.0058339f
cc_106 ( N_vss_c_136_p N_ibias_c_421_n ) capacitor c=0.0277318f
cc_107 ( N_vss_c_131_p N_ibias_c_421_n ) capacitor c=0.0137187f
cc_108 ( N_vss_c_138_p N_ibias_c_421_n ) capacitor c=0.0143353f
cc_109 ( N_vss_c_135_p N_ibias_c_421_n ) capacitor c=2.33466e-19
cc_110 ( N_vss_MNREF_s N_ibias_c_421_n ) capacitor c=0.00481354f
cc_111 ( N_vss_D0_noxref_pos N_ibias_c_426_n ) capacitor c=0.00654467f
cc_112 ( N_vss_c_142_p N_ibias_c_426_n ) capacitor c=7.10318e-19
cc_113 ( N_vss_c_131_p N_ibias_c_426_n ) capacitor c=2.36543e-19
cc_114 ( N_vss_c_135_p N_ibias_c_426_n ) capacitor c=5.22989e-19
cc_115 ( N_vss_D0_noxref_pos N_ibias_c_430_n ) capacitor c=0.0855484f
cc_116 ( N_vss_c_146_p N_ibias_c_430_n ) capacitor c=0.0334545f
cc_117 ( N_vss_c_135_p N_ibias_c_430_n ) capacitor c=2.39837e-19
cc_118 ( N_vss_MNREF_s N_ibias_c_430_n ) capacitor c=0.00450832f
cc_119 ( N_vss_D0_noxref_pos N_ibias_c_434_n ) capacitor c=0.00481705f
cc_120 ( N_vss_c_138_p N_ibias_c_434_n ) capacitor c=0.00624461f
cc_121 ( N_vss_D0_noxref_pos N_ibias_c_436_n ) capacitor c=0.0082793f
cc_122 ( N_vss_c_152_p N_ibias_c_436_n ) capacitor c=0.0147918f
cc_123 ( N_vss_D0_noxref_pos N_ibias_c_438_n ) capacitor c=0.0128668f
cc_124 ( N_vss_c_136_p N_ibias_c_438_n ) capacitor c=0.00623074f
cc_125 ( N_vss_c_131_p N_ibias_c_438_n ) capacitor c=0.00164723f
cc_126 ( N_vss_c_152_p N_ibias_c_438_n ) capacitor c=0.00423428f
cc_127 ( N_vss_c_138_p N_ibias_c_438_n ) capacitor c=0.00402566f
cc_128 ( N_vss_D0_noxref_pos N_ibias_c_443_n ) capacitor c=0.0948026f
cc_129 ( N_vss_c_98_n N_ibias_c_443_n ) capacitor c=0.00124653f
cc_130 ( N_vss_D0_noxref_pos N_ibias_c_397_n ) capacitor c=0.0634228f
cc_131 ( N_vss_c_98_n N_ibias_c_397_n ) capacitor c=0.00194614f
cc_132 ( N_vss_c_120_p N_ibias_c_397_n ) capacitor c=5.37417e-19
cc_133 ( vss N_ibias_c_397_n ) capacitor c=0.00687598f
cc_134 ( N_vss_c_152_p N_ibias_c_397_n ) capacitor c=0.00372064f
cc_135 ( N_vss_D0_noxref_pos N_ibias_c_450_n ) capacitor c=0.0244142f
cc_136 ( vss N_ibias_c_450_n ) capacitor c=0.0114869f
cc_137 ( N_vss_D0_noxref_pos N_ibias_c_452_n ) capacitor c=0.0116694f
cc_138 ( N_vss_D0_noxref_pos N_ibias_c_453_n ) capacitor c=0.00681933f
cc_139 ( N_vss_D0_noxref_pos N_ibias_c_454_n ) capacitor c=0.0163399f
cc_140 ( N_vss_c_98_n N_ibias_c_454_n ) capacitor c=6.19889e-19
cc_141 ( N_vss_D0_noxref_pos N_ibias_c_398_n ) capacitor c=0.0163399f
cc_142 ( N_vss_D0_noxref_pos N_ibias_c_457_n ) capacitor c=0.013905f
cc_143 ( N_vss_D0_noxref_pos N_ibias_c_458_n ) capacitor c=0.0163399f
cc_144 ( N_vss_c_136_p N_ibias_c_458_n ) capacitor c=4.82326e-19
cc_145 ( N_vss_D0_noxref_pos N_ibias_c_460_n ) capacitor c=0.00559799f
cc_146 ( N_vss_D0_noxref_pos N_ibias_c_461_n ) capacitor c=0.0054898f
cc_147 ( N_vss_D0_noxref_pos N_ibias_MNREF_d ) capacitor c=0.0448581f
cc_148 ( N_vss_c_136_p N_ibias_MNREF_d ) capacitor c=0.0049399f
cc_149 ( N_vss_c_146_p N_ibias_MNREF_d ) capacitor c=0.00450832f
cc_150 ( N_vss_c_131_p N_ibias_MNREF_d ) capacitor c=0.00204439f
cc_151 ( N_vss_c_138_p N_ibias_MNREF_d ) capacitor c=0.00180555f
cc_152 ( N_vss_D0_noxref_pos N_ibias_MNTAIL_g ) capacitor c=0.0389725f
cc_153 ( N_vss_c_98_n N_ibias_MNTAIL_g ) capacitor c=0.0611362f
cc_154 ( N_vss_c_100_n N_ibias_MNTAIL_g ) capacitor c=0.0617383f
cc_155 ( N_vss_c_104_n N_ibias_MNTAIL_g ) capacitor c=0.00281837f
cc_156 ( N_vss_c_106_n N_ibias_MNTAIL_g ) capacitor c=0.0357644f
cc_157 ( N_vss_D0_noxref_pos N_ibias_MNREF_g ) capacitor c=0.0407266f
cc_158 ( N_vss_c_136_p N_ibias_MNREF_g ) capacitor c=0.0640199f
cc_159 ( N_vss_c_146_p N_ibias_MNREF_g ) capacitor c=0.0618122f
cc_160 ( N_vss_c_142_p N_ibias_MNREF_g ) capacitor c=0.00246511f
cc_161 ( N_vss_c_131_p N_ibias_MNREF_g ) capacitor c=0.0334413f
cc_162 ( N_vss_c_138_p N_ibias_MNREF_g ) capacitor c=0.0277288f
cc_163 ( N_vss_c_135_p N_ibias_MNREF_g ) capacitor c=0.00284987f
cc_164 ( N_vss_D0_noxref_pos N_vout_c_479_n ) capacitor c=0.403388f
cc_165 ( N_vss_D0_noxref_pos N_vout_c_493_n ) capacitor c=0.223095f
cc_166 ( N_vss_D0_noxref_pos N_vout_c_484_n ) capacitor c=0.00430718f
cc_167 ( N_vss_D0_noxref_pos vout ) capacitor c=0.109545f
cc_168 ( N_vss_D0_noxref_pos N_vout_c_486_n ) capacitor c=0.012741f
cc_169 ( N_vss_D0_noxref_pos N_vout_c_497_n ) capacitor c=0.0886994f
cc_170 ( N_vss_D0_noxref_pos N_vout_c_487_n ) capacitor c=0.0606762f
cc_171 ( N_vss_D0_noxref_pos N_vout_MN2_d ) capacitor c=0.145063f
cc_172 ( N_vss_D0_noxref_pos N_vinp_c_536_n ) capacitor c=0.00214653f
cc_173 ( N_vss_D0_noxref_pos N_vinp_c_537_n ) capacitor c=0.104183f
cc_174 ( N_vss_D0_noxref_pos N_vinp_c_539_n ) capacitor c=0.0625457f
cc_175 ( N_vss_D0_noxref_pos N_vinp_c_540_n ) capacitor c=0.0288239f
cc_176 ( N_vss_D0_noxref_pos N_vinp_c_541_n ) capacitor c=0.0270746f
cc_177 ( N_vss_D0_noxref_pos N_vinp_c_552_n ) capacitor c=0.00554389f
cc_178 ( N_vss_D0_noxref_pos N_vinp_MN1_g ) capacitor c=0.0634928f
cc_179 ( N_vss_D0_noxref_pos N_vinn_c_568_n ) capacitor c=0.00214653f
cc_180 ( N_vss_D0_noxref_pos vinn ) capacitor c=0.0946789f
cc_181 ( N_vss_D0_noxref_pos N_vinn_c_561_n ) capacitor c=0.0817442f
cc_182 ( N_vss_D0_noxref_pos N_vinn_c_571_n ) capacitor c=0.0126791f
cc_183 ( N_vss_D0_noxref_pos N_vinn_c_572_n ) capacitor c=0.0288239f
cc_184 ( N_vss_D0_noxref_pos N_vinn_c_562_n ) capacitor c=0.0288239f
cc_185 ( N_vss_D0_noxref_pos N_vinn_c_574_n ) capacitor c=0.00559799f
cc_186 ( N_vss_D0_noxref_pos N_vinn_MN2_g ) capacitor c=0.0634928f
cc_187 ( N_mirror_c_235_p N_vdd_D0_noxref_neg ) capacitor c=0.00281646f
cc_188 ( N_mirror_c_236_p N_vdd_D0_noxref_neg ) capacitor c=0.00176983f
cc_189 ( N_mirror_c_237_p N_vdd_D0_noxref_neg ) capacitor c=0.222239f
cc_190 ( N_mirror_c_238_p N_vdd_D0_noxref_neg ) capacitor c=0.00162792f
cc_191 ( N_mirror_c_239_p N_vdd_D0_noxref_neg ) capacitor c=0.00185872f
cc_192 ( N_mirror_c_240_p N_vdd_D0_noxref_neg ) capacitor c=0.00631936f
cc_193 ( N_mirror_c_241_p N_vdd_D0_noxref_neg ) capacitor c=0.0163188f
cc_194 ( N_mirror_c_242_p N_vdd_D0_noxref_neg ) capacitor c=0.346537f
cc_195 ( N_mirror_c_232_n N_vdd_D0_noxref_neg ) capacitor c=0.0760024f
cc_196 ( N_mirror_c_244_p N_vdd_D0_noxref_neg ) capacitor c=0.0151676f
cc_197 ( N_mirror_c_245_p N_vdd_D0_noxref_neg ) capacitor c=0.0103776f
cc_198 ( N_mirror_c_246_p N_vdd_D0_noxref_neg ) capacitor c=0.00475826f
cc_199 ( N_mirror_c_247_p N_vdd_D0_noxref_neg ) capacitor c=0.0288694f
cc_200 ( N_mirror_c_248_p N_vdd_D0_noxref_neg ) capacitor c=0.0262667f
cc_201 ( N_mirror_c_249_p N_vdd_D0_noxref_neg ) capacitor c=0.0212086f
cc_202 ( N_mirror_c_250_p N_vdd_D0_noxref_neg ) capacitor c=0.0288188f
cc_203 ( N_mirror_c_251_p N_vdd_D0_noxref_neg ) capacitor c=0.00554389f
cc_204 ( N_mirror_c_252_p N_vdd_D0_noxref_neg ) capacitor c=0.0054898f
cc_205 ( N_mirror_MP1_d N_vdd_D0_noxref_neg ) capacitor c=0.160548f
cc_206 ( N_mirror_MP1_g N_vdd_D0_noxref_neg ) capacitor c=0.0656947f
cc_207 ( N_mirror_MP2_g N_vdd_D0_noxref_neg ) capacitor c=0.0656947f
cc_208 ( N_mirror_c_236_p N_vdd_c_339_n ) capacitor c=0.0147487f
cc_209 ( N_mirror_c_242_p N_vdd_c_339_n ) capacitor c=0.148791f
cc_210 ( N_mirror_c_245_p N_vdd_c_339_n ) capacitor c=0.00194278f
cc_211 ( N_mirror_c_247_p N_vdd_c_339_n ) capacitor c=6.81074e-19
cc_212 ( N_mirror_MP1_d N_vdd_c_339_n ) capacitor c=0.00373897f
cc_213 ( N_mirror_MP1_g N_vdd_c_339_n ) capacitor c=0.186201f
cc_214 ( N_mirror_c_237_p N_vdd_c_345_n ) capacitor c=0.0278813f
cc_215 ( N_mirror_MP1_d N_vdd_c_345_n ) capacitor c=0.0038414f
cc_216 ( N_mirror_MP1_g N_vdd_c_345_n ) capacitor c=0.189408f
cc_217 ( N_mirror_c_237_p N_vdd_c_348_n ) capacitor c=2.32325e-19
cc_218 ( N_mirror_c_244_p N_vdd_c_349_n ) capacitor c=0.00189043f
cc_219 ( N_mirror_c_250_p N_vdd_c_349_n ) capacitor c=6.66512e-19
cc_220 ( N_mirror_MP2_g N_vdd_c_349_n ) capacitor c=0.186175f
cc_221 ( N_mirror_MP2_g N_vdd_c_352_n ) capacitor c=0.187335f
cc_222 ( N_mirror_c_242_p N_vdd_c_353_n ) capacitor c=2.29929e-19
cc_223 ( N_mirror_MP1_g N_vdd_c_353_n ) capacitor c=0.00256573f
cc_224 ( N_mirror_MP2_g N_vdd_c_355_n ) capacitor c=0.00256573f
cc_225 ( N_mirror_c_237_p N_vdd_c_356_n ) capacitor c=0.00441065f
cc_226 ( N_mirror_MP1_g N_vdd_c_356_n ) capacitor c=0.00731143f
cc_227 ( N_mirror_c_237_p N_vdd_c_358_n ) capacitor c=0.00876342f
cc_228 ( N_mirror_MP1_g N_vdd_c_358_n ) capacitor c=0.0313171f
cc_229 ( N_mirror_MP1_g N_vdd_c_360_n ) capacitor c=0.0023738f
cc_230 ( N_mirror_MP1_g N_vdd_c_361_n ) capacitor c=0.00777764f
cc_231 ( N_mirror_c_237_p N_vdd_c_362_n ) capacitor c=0.0193397f
cc_232 ( N_mirror_c_239_p N_vdd_c_362_n ) capacitor c=4.59123e-19
cc_233 ( N_mirror_c_242_p N_vdd_c_362_n ) capacitor c=0.00354563f
cc_234 ( N_mirror_MP1_d N_vdd_c_362_n ) capacitor c=0.00296605f
cc_235 ( N_mirror_MP1_g N_vdd_c_362_n ) capacitor c=0.0235043f
cc_236 ( N_mirror_MP1_g N_vdd_c_367_n ) capacitor c=0.00940221f
cc_237 ( N_mirror_c_237_p N_vdd_c_368_n ) capacitor c=0.00929646f
cc_238 ( N_mirror_c_237_p N_vdd_c_317_n ) capacitor c=0.120717f
cc_239 ( N_mirror_MP2_g N_vdd_c_370_n ) capacitor c=0.0663323f
cc_240 ( N_mirror_c_237_p N_vdd_c_371_n ) capacitor c=6.65841e-19
cc_241 ( N_mirror_c_239_p N_vdd_c_371_n ) capacitor c=4.58023e-19
cc_242 ( N_mirror_c_242_p N_vdd_c_371_n ) capacitor c=0.00238886f
cc_243 ( N_mirror_c_236_p N_vdd_c_374_n ) capacitor c=2.3458e-19
cc_244 ( N_mirror_c_237_p N_vdd_c_374_n ) capacitor c=5.72583e-19
cc_245 ( N_mirror_c_239_p N_vdd_c_374_n ) capacitor c=4.76769e-19
cc_246 ( N_mirror_c_242_p N_vdd_c_374_n ) capacitor c=0.00307644f
cc_247 ( N_mirror_MP1_g N_vdd_c_374_n ) capacitor c=0.00544354f
cc_248 ( N_mirror_c_236_p N_vdd_MP1_s ) capacitor c=0.00373897f
cc_249 ( N_mirror_c_237_p N_vdd_MP1_s ) capacitor c=0.0038414f
cc_250 ( N_mirror_c_232_n N_vout_c_500_n ) capacitor c=8.48894e-19
cc_251 ( N_mirror_c_249_p N_vout_c_500_n ) capacitor c=0.00141145f
cc_252 ( N_mirror_MP2_g N_vout_c_500_n ) capacitor c=0.00518186f
cc_253 ( N_mirror_MP2_g N_vout_c_503_n ) capacitor c=0.373662f
cc_254 ( N_mirror_c_238_p N_vout_c_493_n ) capacitor c=0.00163777f
cc_255 ( N_mirror_c_232_n N_vout_c_493_n ) capacitor c=0.0282373f
cc_256 ( N_mirror_c_244_p N_vout_c_493_n ) capacitor c=0.0105932f
cc_257 ( N_mirror_c_249_p N_vout_c_493_n ) capacitor c=0.00730859f
cc_258 ( N_mirror_c_238_p N_vout_c_508_n ) capacitor c=3.00371e-19
cc_259 ( N_mirror_c_232_n N_vout_c_508_n ) capacitor c=0.00800242f
cc_260 ( N_mirror_c_244_p N_vout_c_508_n ) capacitor c=0.00600155f
cc_261 ( N_mirror_c_249_p N_vout_c_508_n ) capacitor c=5.50401e-19
cc_262 ( N_mirror_MP2_g N_vout_c_508_n ) capacitor c=0.00275213f
cc_263 ( N_mirror_c_217_n N_vinp_c_539_n ) capacitor c=0.00189067f
cc_264 ( N_mirror_c_217_n N_vinp_c_541_n ) capacitor c=7.29523e-19
cc_265 ( N_mirror_c_217_n N_vinp_MN1_g ) capacitor c=0.335718f
cc_266 ( N_mirror_c_223_n N_vinp_MN1_g ) capacitor c=0.00277842f
cc_267 ( N_mirror_c_224_n N_vinp_MN1_g ) capacitor c=0.00944948f
cc_268 ( N_mirror_c_231_n N_vinp_MN1_g ) capacitor c=0.00346982f
cc_269 ( N_vdd_D0_noxref_neg N_vout_c_500_n ) capacitor c=0.00228683f
cc_270 ( N_vdd_c_349_n N_vout_c_500_n ) capacitor c=2.5215e-19
cc_271 ( N_vdd_D0_noxref_neg N_vout_c_503_n ) capacitor c=0.450399f
cc_272 ( N_vdd_c_348_n N_vout_c_503_n ) capacitor c=2.32325e-19
cc_273 ( N_vdd_c_349_n N_vout_c_503_n ) capacitor c=0.0290542f
cc_274 ( N_vdd_c_352_n N_vout_c_503_n ) capacitor c=0.0294419f
cc_275 ( N_vdd_c_368_n N_vout_c_503_n ) capacitor c=0.133157f
cc_276 ( N_vdd_c_370_n N_vout_c_503_n ) capacitor c=0.0209899f
cc_277 ( N_vdd_MP2_s N_vout_c_503_n ) capacitor c=0.00761413f
cc_278 ( N_vdd_D0_noxref_neg N_vout_c_493_n ) capacitor c=0.0176339f
cc_279 ( N_vdd_D0_noxref_neg N_vout_c_508_n ) capacitor c=0.00739428f
cc_280 ( N_vdd_c_349_n N_vout_c_508_n ) capacitor c=2.76292e-19
cc_281 ( N_vdd_D0_noxref_neg N_vout_MP2_d ) capacitor c=0.159206f
cc_282 ( N_vdd_c_349_n N_vout_MP2_d ) capacitor c=0.00387517f
cc_283 ( N_vdd_c_352_n N_vout_MP2_d ) capacitor c=0.00373897f
cc_284 ( N_vdd_c_370_n N_vout_MP2_d ) capacitor c=0.00391227f
cc_285 ( N_vout_c_479_n N_vinn_c_561_n ) capacitor c=0.00193458f
cc_286 ( N_vout_c_479_n N_vinn_c_572_n ) capacitor c=6.81074e-19
cc_287 ( N_vout_c_479_n N_vinn_MN2_g ) capacitor c=0.335718f
cc_288 ( N_vout_c_484_n N_vinn_MN2_g ) capacitor c=0.00277842f
cc_289 ( N_vout_c_486_n N_vinn_MN2_g ) capacitor c=0.00633433f
cc_290 ( N_vout_c_497_n N_vinn_MN2_g ) capacitor c=0.00279292f
cc_291 ( N_vout_c_487_n N_vinn_MN2_g ) capacitor c=0.059104f
