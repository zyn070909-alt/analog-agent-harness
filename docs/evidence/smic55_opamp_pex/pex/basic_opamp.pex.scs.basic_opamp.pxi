// File: basic_opamp.pex.scs.basic_opamp.pxi
// Created: Fri Dec 11 16:11:36 2026
// 
simulator lang=spectre
x_PM_basic_opamp\%tail ( N_tail_c_1_p N_tail_c_2_p N_tail_c_3_p N_tail_c_4_p \
 N_tail_c_5_p N_tail_c_6_p N_tail_c_7_p N_tail_c_8_p N_tail_c_9_p \
 N_tail_c_10_p N_tail_MN1_s N_tail_MNTAIL_d N_tail_MN2_s )  PM_basic_opamp\%tail
x_PM_basic_opamp\%vss ( N_vss_D0_noxref_pos N_vss_c_69_n N_vss_c_70_n \
 N_vss_c_71_n N_vss_c_91_p N_vss_c_95_p N_vss_c_99_p N_vss_c_75_n vss \
 N_vss_c_92_p N_vss_MNTAIL_s N_vss_MNREF_s vss )  PM_basic_opamp\%vss
x_PM_basic_opamp\%mirror ( N_mirror_c_155_n N_mirror_c_150_n N_mirror_c_157_n \
 N_mirror_c_151_n N_mirror_c_164_p N_mirror_c_165_p N_mirror_c_159_n \
 N_mirror_c_160_n N_mirror_c_167_p N_mirror_c_168_p N_mirror_c_169_p \
 N_mirror_c_170_p N_mirror_c_171_p N_mirror_c_172_p N_mirror_MN1_d \
 N_mirror_MP1_d N_mirror_MP1_g N_mirror_MP2_g )  PM_basic_opamp\%mirror
x_PM_basic_opamp\%vdd ( N_vdd_D0_noxref_neg N_vdd_c_223_n N_vdd_c_205_n \
 N_vdd_c_226_n N_vdd_c_206_n N_vdd_c_233_n N_vdd_c_207_n N_vdd_c_235_n vdd \
 N_vdd_c_208_n N_vdd_MP1_s N_vdd_MP2_s vss )  PM_basic_opamp\%vdd
x_PM_basic_opamp\%ibias ( N_ibias_c_249_n N_ibias_c_260_n N_ibias_c_265_n \
 N_ibias_c_250_n N_ibias_c_271_n ibias N_ibias_c_251_n N_ibias_c_280_n \
 N_ibias_c_252_n N_ibias_c_283_n N_ibias_c_284_n N_ibias_c_286_n \
 N_ibias_c_288_n N_ibias_MNREF_d N_ibias_MNTAIL_g N_ibias_MNREF_g vss )  \
 PM_basic_opamp\%ibias
x_PM_basic_opamp\%vout ( N_vout_c_300_n N_vout_c_306_n N_vout_c_301_n \
 N_vout_c_320_n N_vout_c_315_n vout N_vout_MN2_d N_vout_MP2_d )  \
 PM_basic_opamp\%vout
x_PM_basic_opamp\%vinp ( N_vinp_c_333_n vinp N_vinp_c_335_n N_vinp_c_337_n \
 N_vinp_c_344_n N_vinp_c_338_n N_vinp_MN1_g )  PM_basic_opamp\%vinp
x_PM_basic_opamp\%vinn ( N_vinn_c_352_n vinn N_vinn_c_362_n N_vinn_c_356_n \
 N_vinn_c_357_n N_vinn_MN2_g )  PM_basic_opamp\%vinn
cc_1 ( N_tail_c_1_p N_vss_D0_noxref_pos ) capacitor c=0.167659f
cc_2 ( N_tail_c_2_p N_vss_D0_noxref_pos ) capacitor c=0.00402829f
cc_3 ( N_tail_c_3_p N_vss_D0_noxref_pos ) capacitor c=0.409524f
cc_4 ( N_tail_c_4_p N_vss_D0_noxref_pos ) capacitor c=0.00397713f
cc_5 ( N_tail_c_5_p N_vss_D0_noxref_pos ) capacitor c=0.0966574f
cc_6 ( N_tail_c_6_p N_vss_D0_noxref_pos ) capacitor c=0.165302f
cc_7 ( N_tail_c_7_p N_vss_D0_noxref_pos ) capacitor c=0.16778f
cc_8 ( N_tail_c_8_p N_vss_D0_noxref_pos ) capacitor c=0.00402829f
cc_9 ( N_tail_c_9_p N_vss_D0_noxref_pos ) capacitor c=0.409524f
cc_10 ( N_tail_c_10_p N_vss_D0_noxref_pos ) capacitor c=0.281903f
cc_11 ( N_tail_MN1_s N_vss_D0_noxref_pos ) capacitor c=0.145056f
cc_12 ( N_tail_MNTAIL_d N_vss_D0_noxref_pos ) capacitor c=0.061116f
cc_13 ( N_tail_MN2_s N_vss_D0_noxref_pos ) capacitor c=0.145056f
cc_14 ( N_tail_c_6_p N_vss_c_69_n ) capacitor c=0.00205518f
cc_15 ( N_tail_MNTAIL_d N_vss_c_70_n ) capacitor c=3.86203e-19
cc_16 ( N_tail_c_4_p N_vss_c_71_n ) capacitor c=0.00229161f
cc_17 ( N_tail_c_6_p N_vss_c_71_n ) capacitor c=0.0643278f
cc_18 ( N_tail_c_10_p N_vss_c_71_n ) capacitor c=0.00100493f
cc_19 ( N_tail_MNTAIL_d N_vss_c_71_n ) capacitor c=0.00913237f
cc_20 ( N_tail_c_10_p N_vss_c_75_n ) capacitor c=0.00100493f
cc_21 ( N_tail_c_4_p N_vss_MNTAIL_s ) capacitor c=3.86203e-19
cc_22 ( N_tail_c_6_p N_vss_MNTAIL_s ) capacitor c=0.00913237f
cc_23 ( N_tail_c_3_p N_mirror_c_150_n ) capacitor c=8.2225e-19
cc_24 ( N_tail_c_1_p N_mirror_c_151_n ) capacitor c=6.79122e-19
cc_25 ( N_tail_c_3_p N_mirror_c_151_n ) capacitor c=0.0521988f
cc_26 ( N_tail_MN1_s N_mirror_c_151_n ) capacitor c=0.00682828f
cc_27 ( N_tail_c_3_p N_mirror_MN1_d ) capacitor c=0.00682828f
cc_28 ( N_tail_c_6_p N_ibias_c_249_n ) capacitor c=9.02578e-19
cc_29 ( N_tail_c_10_p N_ibias_c_250_n ) capacitor c=0.00100493f
cc_30 ( N_tail_c_6_p N_ibias_c_251_n ) capacitor c=0.00105136f
cc_31 ( N_tail_c_6_p N_ibias_c_252_n ) capacitor c=7.5489e-19
cc_32 ( N_tail_c_4_p N_ibias_MNTAIL_g ) capacitor c=0.00320409f
cc_33 ( N_tail_c_5_p N_ibias_MNTAIL_g ) capacitor c=0.00767491f
cc_34 ( N_tail_c_6_p N_ibias_MNTAIL_g ) capacitor c=0.120215f
cc_35 ( N_tail_c_9_p N_vout_c_300_n ) capacitor c=8.2225e-19
cc_36 ( N_tail_c_7_p N_vout_c_301_n ) capacitor c=6.79122e-19
cc_37 ( N_tail_c_9_p N_vout_c_301_n ) capacitor c=0.0521988f
cc_38 ( N_tail_MN2_s N_vout_c_301_n ) capacitor c=0.00682828f
cc_39 ( N_tail_c_9_p N_vout_MN2_d ) capacitor c=0.00682828f
cc_40 ( N_tail_c_1_p N_vinp_c_333_n ) capacitor c=0.0482255f
cc_41 ( N_tail_c_10_p N_vinp_c_333_n ) capacitor c=0.00124879f
cc_42 ( N_tail_c_1_p N_vinp_c_335_n ) capacitor c=0.0288271f
cc_43 ( N_tail_c_10_p N_vinp_c_335_n ) capacitor c=0.00810417f
cc_44 ( N_tail_c_1_p N_vinp_c_337_n ) capacitor c=0.00681365f
cc_45 ( N_tail_c_1_p N_vinp_c_338_n ) capacitor c=3.08828e-19
cc_46 ( N_tail_c_1_p N_vinp_MN1_g ) capacitor c=0.00357396f
cc_47 ( N_tail_c_3_p N_vinp_MN1_g ) capacitor c=0.33413f
cc_48 ( N_tail_c_7_p N_vinn_c_352_n ) capacitor c=0.0482255f
cc_49 ( N_tail_c_10_p N_vinn_c_352_n ) capacitor c=0.00124879f
cc_50 ( N_tail_c_7_p vinn ) capacitor c=0.0288271f
cc_51 ( N_tail_c_10_p vinn ) capacitor c=0.00810417f
cc_52 ( N_tail_c_7_p N_vinn_c_356_n ) capacitor c=0.00681365f
cc_53 ( N_tail_c_7_p N_vinn_c_357_n ) capacitor c=3.08828e-19
cc_54 ( N_tail_c_7_p N_vinn_MN2_g ) capacitor c=0.00357396f
cc_55 ( N_tail_c_9_p N_vinn_MN2_g ) capacitor c=0.33413f
cc_56 ( N_vss_D0_noxref_pos N_mirror_c_155_n ) capacitor c=0.0978348f
cc_57 ( N_vss_D0_noxref_pos N_mirror_c_150_n ) capacitor c=0.00408992f
cc_58 ( N_vss_D0_noxref_pos N_mirror_c_157_n ) capacitor c=0.309979f
cc_59 ( N_vss_D0_noxref_pos N_mirror_c_151_n ) capacitor c=0.409491f
cc_60 ( N_vss_D0_noxref_pos N_mirror_c_159_n ) capacitor c=0.0989967f
cc_61 ( N_vss_D0_noxref_pos N_mirror_c_160_n ) capacitor c=0.21062f
cc_62 ( N_vss_D0_noxref_pos N_mirror_MN1_d ) capacitor c=0.145063f
cc_63 ( N_vss_D0_noxref_pos N_vdd_c_205_n ) capacitor c=0.115657f
cc_64 ( N_vss_D0_noxref_pos N_vdd_c_206_n ) capacitor c=0.113841f
cc_65 ( N_vss_D0_noxref_pos N_vdd_c_207_n ) capacitor c=0.115657f
cc_66 ( N_vss_D0_noxref_pos N_vdd_c_208_n ) capacitor c=0.348612f
cc_67 ( N_vss_D0_noxref_pos N_ibias_c_249_n ) capacitor c=0.0519333f
cc_68 ( N_vss_c_69_n N_ibias_c_249_n ) capacitor c=0.0852604f
cc_69 ( N_vss_c_91_p N_ibias_c_249_n ) capacitor c=0.00817816f
cc_70 ( N_vss_c_92_p N_ibias_c_249_n ) capacitor c=0.00145446f
cc_71 ( N_vss_D0_noxref_pos N_ibias_c_260_n ) capacitor c=0.0534802f
cc_72 ( N_vss_c_91_p N_ibias_c_260_n ) capacitor c=0.0113011f
cc_73 ( N_vss_c_95_p N_ibias_c_260_n ) capacitor c=0.00295879f
cc_74 ( N_vss_c_92_p N_ibias_c_260_n ) capacitor c=0.00145131f
cc_75 ( N_vss_MNREF_s N_ibias_c_260_n ) capacitor c=3.86203e-19
cc_76 ( N_vss_D0_noxref_pos N_ibias_c_265_n ) capacitor c=0.00397459f
cc_77 ( N_vss_c_99_p N_ibias_c_265_n ) capacitor c=0.00295879f
cc_78 ( N_vss_MNREF_s N_ibias_c_265_n ) capacitor c=3.86203e-19
cc_79 ( N_vss_D0_noxref_pos N_ibias_c_250_n ) capacitor c=0.165354f
cc_80 ( N_vss_c_75_n N_ibias_c_250_n ) capacitor c=0.0661432f
cc_81 ( N_vss_MNREF_s N_ibias_c_250_n ) capacitor c=0.00870078f
cc_82 ( N_vss_D0_noxref_pos N_ibias_c_271_n ) capacitor c=0.0284094f
cc_83 ( N_vss_c_91_p N_ibias_c_271_n ) capacitor c=7.26561e-19
cc_84 ( N_vss_c_95_p N_ibias_c_271_n ) capacitor c=0.0838712f
cc_85 ( N_vss_c_92_p N_ibias_c_271_n ) capacitor c=0.00145446f
cc_86 ( N_vss_D0_noxref_pos N_ibias_c_251_n ) capacitor c=0.182674f
cc_87 ( N_vss_c_69_n N_ibias_c_251_n ) capacitor c=0.0272111f
cc_88 ( N_vss_c_91_p N_ibias_c_251_n ) capacitor c=0.0303628f
cc_89 ( N_vss_c_95_p N_ibias_c_251_n ) capacitor c=0.00497871f
cc_90 ( N_vss_c_92_p N_ibias_c_251_n ) capacitor c=0.0507391f
cc_91 ( N_vss_D0_noxref_pos N_ibias_c_280_n ) capacitor c=0.0139431f
cc_92 ( N_vss_c_69_n N_ibias_c_280_n ) capacitor c=0.00635397f
cc_93 ( N_vss_D0_noxref_pos N_ibias_c_252_n ) capacitor c=0.0160863f
cc_94 ( N_vss_D0_noxref_pos N_ibias_c_283_n ) capacitor c=0.0139431f
cc_95 ( N_vss_D0_noxref_pos N_ibias_c_284_n ) capacitor c=0.0139431f
cc_96 ( N_vss_c_95_p N_ibias_c_284_n ) capacitor c=0.00635157f
cc_97 ( N_vss_D0_noxref_pos N_ibias_c_286_n ) capacitor c=0.00452074f
cc_98 ( N_vss_c_69_n N_ibias_c_286_n ) capacitor c=8.09601e-19
cc_99 ( N_vss_D0_noxref_pos N_ibias_c_288_n ) capacitor c=0.00444423f
cc_100 ( N_vss_c_95_p N_ibias_c_288_n ) capacitor c=8.09601e-19
cc_101 ( N_vss_D0_noxref_pos N_ibias_MNREF_d ) capacitor c=0.0611088f
cc_102 ( N_vss_c_95_p N_ibias_MNREF_d ) capacitor c=3.86203e-19
cc_103 ( N_vss_c_99_p N_ibias_MNREF_d ) capacitor c=3.86203e-19
cc_104 ( N_vss_c_75_n N_ibias_MNREF_d ) capacitor c=0.00870078f
cc_105 ( N_vss_D0_noxref_pos N_ibias_MNTAIL_g ) capacitor c=0.0385834f
cc_106 ( N_vss_c_69_n N_ibias_MNTAIL_g ) capacitor c=0.00320409f
cc_107 ( N_vss_c_71_n N_ibias_MNTAIL_g ) capacitor c=0.121037f
cc_108 ( N_vss_D0_noxref_pos N_ibias_MNREF_g ) capacitor c=0.0407266f
cc_109 ( N_vss_c_95_p N_ibias_MNREF_g ) capacitor c=0.00316617f
cc_110 ( N_vss_c_75_n N_ibias_MNREF_g ) capacitor c=0.12108f
cc_111 ( N_vss_D0_noxref_pos N_vout_c_300_n ) capacitor c=0.00408992f
cc_112 ( N_vss_D0_noxref_pos N_vout_c_306_n ) capacitor c=0.307401f
cc_113 ( N_vss_D0_noxref_pos N_vout_c_301_n ) capacitor c=0.409491f
cc_114 ( N_vss_D0_noxref_pos vout ) capacitor c=0.104463f
cc_115 ( N_vss_D0_noxref_pos N_vout_MN2_d ) capacitor c=0.145063f
cc_116 ( N_vss_D0_noxref_pos N_vinp_c_333_n ) capacitor c=0.0718775f
cc_117 ( N_vss_D0_noxref_pos N_vinp_c_335_n ) capacitor c=0.0631583f
cc_118 ( N_vss_D0_noxref_pos N_vinp_c_337_n ) capacitor c=0.0262737f
cc_119 ( N_vss_D0_noxref_pos N_vinp_c_344_n ) capacitor c=0.0285703f
cc_120 ( N_vss_D0_noxref_pos N_vinp_c_338_n ) capacitor c=0.00452178f
cc_121 ( N_vss_D0_noxref_pos N_vinp_MN1_g ) capacitor c=0.063398f
cc_122 ( N_vss_D0_noxref_pos N_vinn_c_352_n ) capacitor c=0.0718775f
cc_123 ( N_vss_D0_noxref_pos vinn ) capacitor c=0.0631583f
cc_124 ( N_vss_D0_noxref_pos N_vinn_c_362_n ) capacitor c=0.0285703f
cc_125 ( N_vss_D0_noxref_pos N_vinn_c_356_n ) capacitor c=0.0262737f
cc_126 ( N_vss_D0_noxref_pos N_vinn_c_357_n ) capacitor c=0.00452178f
cc_127 ( N_vss_D0_noxref_pos N_vinn_MN2_g ) capacitor c=0.063398f
cc_128 ( N_mirror_c_155_n N_vdd_D0_noxref_neg ) capacitor c=0.0145732f
cc_129 ( N_mirror_c_157_n N_vdd_D0_noxref_neg ) capacitor c=0.021368f
cc_130 ( N_mirror_c_164_p N_vdd_D0_noxref_neg ) capacitor c=0.00408992f
cc_131 ( N_mirror_c_165_p N_vdd_D0_noxref_neg ) capacitor c=0.451421f
cc_132 ( N_mirror_c_159_n N_vdd_D0_noxref_neg ) capacitor c=0.0149695f
cc_133 ( N_mirror_c_167_p N_vdd_D0_noxref_neg ) capacitor c=0.0285703f
cc_134 ( N_mirror_c_168_p N_vdd_D0_noxref_neg ) capacitor c=0.0262737f
cc_135 ( N_mirror_c_169_p N_vdd_D0_noxref_neg ) capacitor c=0.0262737f
cc_136 ( N_mirror_c_170_p N_vdd_D0_noxref_neg ) capacitor c=0.0285703f
cc_137 ( N_mirror_c_171_p N_vdd_D0_noxref_neg ) capacitor c=0.00452178f
cc_138 ( N_mirror_c_172_p N_vdd_D0_noxref_neg ) capacitor c=0.00452178f
cc_139 ( N_mirror_MP1_d N_vdd_D0_noxref_neg ) capacitor c=0.159206f
cc_140 ( N_mirror_MP1_g N_vdd_D0_noxref_neg ) capacitor c=0.063398f
cc_141 ( N_mirror_MP2_g N_vdd_D0_noxref_neg ) capacitor c=0.063398f
cc_142 ( N_mirror_c_165_p N_vdd_c_223_n ) capacitor c=8.2225e-19
cc_143 ( N_mirror_MP1_g N_vdd_c_223_n ) capacitor c=0.00357396f
cc_144 ( N_mirror_MP1_g N_vdd_c_205_n ) capacitor c=0.00754022f
cc_145 ( N_mirror_c_155_n N_vdd_c_226_n ) capacitor c=4.72235e-19
cc_146 ( N_mirror_c_157_n N_vdd_c_226_n ) capacitor c=6.79122e-19
cc_147 ( N_mirror_c_165_p N_vdd_c_226_n ) capacitor c=0.0580949f
cc_148 ( N_mirror_c_167_p N_vdd_c_226_n ) capacitor c=7.8073e-19
cc_149 ( N_mirror_MP1_d N_vdd_c_226_n ) capacitor c=0.00758373f
cc_150 ( N_mirror_MP1_g N_vdd_c_226_n ) capacitor c=0.37059f
cc_151 ( N_mirror_c_165_p N_vdd_c_206_n ) capacitor c=0.00156819f
cc_152 ( N_mirror_MP2_g N_vdd_c_233_n ) capacitor c=0.00357396f
cc_153 ( N_mirror_MP2_g N_vdd_c_207_n ) capacitor c=0.00754022f
cc_154 ( N_mirror_c_159_n N_vdd_c_235_n ) capacitor c=4.72235e-19
cc_155 ( N_mirror_c_170_p N_vdd_c_235_n ) capacitor c=7.8073e-19
cc_156 ( N_mirror_MP2_g N_vdd_c_235_n ) capacitor c=0.37059f
cc_157 ( N_mirror_c_165_p N_vdd_MP1_s ) capacitor c=0.00758373f
cc_158 ( N_mirror_c_159_n N_vout_c_306_n ) capacitor c=0.0754193f
cc_159 ( N_mirror_c_160_n N_vout_c_306_n ) capacitor c=0.029309f
cc_160 ( N_mirror_c_169_p N_vout_c_306_n ) capacitor c=0.00681365f
cc_161 ( N_mirror_c_172_p N_vout_c_306_n ) capacitor c=3.08828e-19
cc_162 ( N_mirror_MP2_g N_vout_c_306_n ) capacitor c=0.00357396f
cc_163 ( N_mirror_MP2_g N_vout_c_315_n ) capacitor c=0.371448f
cc_164 ( N_mirror_c_159_n vout ) capacitor c=0.00114795f
cc_165 ( N_mirror_c_160_n vout ) capacitor c=0.0074223f
cc_166 ( N_mirror_c_151_n N_vinp_c_333_n ) capacitor c=4.72235e-19
cc_167 ( N_mirror_c_151_n N_vinp_c_344_n ) capacitor c=7.8073e-19
cc_168 ( N_mirror_c_150_n N_vinp_MN1_g ) capacitor c=0.00357396f
cc_169 ( N_mirror_c_157_n N_vinp_MN1_g ) capacitor c=0.00754022f
cc_170 ( N_mirror_c_151_n N_vinp_MN1_g ) capacitor c=0.333272f
cc_171 ( N_vdd_D0_noxref_neg N_vout_c_306_n ) capacitor c=0.0217064f
cc_172 ( N_vdd_c_235_n N_vout_c_306_n ) capacitor c=6.79122e-19
cc_173 ( N_vdd_D0_noxref_neg N_vout_c_320_n ) capacitor c=0.00408992f
cc_174 ( N_vdd_D0_noxref_neg N_vout_c_315_n ) capacitor c=0.451421f
cc_175 ( N_vdd_c_206_n N_vout_c_315_n ) capacitor c=0.00156819f
cc_176 ( N_vdd_c_233_n N_vout_c_315_n ) capacitor c=8.2225e-19
cc_177 ( N_vdd_c_235_n N_vout_c_315_n ) capacitor c=0.0580949f
cc_178 ( N_vdd_MP2_s N_vout_c_315_n ) capacitor c=0.00758373f
cc_179 ( N_vdd_D0_noxref_neg N_vout_MP2_d ) capacitor c=0.159206f
cc_180 ( N_vdd_c_235_n N_vout_MP2_d ) capacitor c=0.00758373f
cc_181 ( N_vout_c_301_n N_vinn_c_352_n ) capacitor c=4.72235e-19
cc_182 ( N_vout_c_301_n N_vinn_c_362_n ) capacitor c=7.8073e-19
cc_183 ( N_vout_c_300_n N_vinn_MN2_g ) capacitor c=0.00357396f
cc_184 ( N_vout_c_306_n N_vinn_MN2_g ) capacitor c=0.00754022f
cc_185 ( N_vout_c_301_n N_vinn_MN2_g ) capacitor c=0.333272f
