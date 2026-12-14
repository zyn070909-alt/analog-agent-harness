// File: miller_ota_2stage.pex.scs.miller_ota_2stage.pxi
// Created: Fri Dec 11 20:51:00 2026
// 
simulator lang=spectre
x_PM_miller_ota_2stage\%tail ( N_tail_c_1_p N_tail_c_2_p N_tail_c_3_p \
 N_tail_c_4_p N_tail_c_5_p N_tail_c_6_p N_tail_c_7_p N_tail_c_8_p N_tail_c_9_p \
 N_tail_c_10_p N_tail_c_11_p N_tail_c_12_p N_tail_c_13_p N_tail_c_14_p \
 N_tail_c_15_p N_tail_MN1_s N_tail_MNTAIL_d N_tail_MN2_s vss )  \
 PM_miller_ota_2stage\%tail
x_PM_miller_ota_2stage\%vss ( N_vss_D1_noxref_pos N_vss_c_95_n N_vss_c_97_n \
 N_vss_c_170_p N_vss_c_147_p N_vss_c_123_p N_vss_c_119_p N_vss_c_158_p \
 N_vss_c_260_p N_vss_c_101_n N_vss_c_125_p N_vss_c_219_p vss N_vss_c_103_n \
 N_vss_c_105_n N_vss_c_167_p N_vss_c_140_p N_vss_c_116_p N_vss_c_159_p \
 N_vss_c_237_p N_vss_c_160_p N_vss_c_126_p N_vss_c_161_p N_vss_MNTAIL_s \
 N_vss_MNREF_s N_vss_MN3_s vss )  PM_miller_ota_2stage\%vss
x_PM_miller_ota_2stage\%mirror ( N_mirror_c_491_p N_mirror_c_471_n \
 N_mirror_c_492_p N_mirror_c_493_p N_mirror_c_494_p N_mirror_c_477_n \
 N_mirror_c_495_p N_mirror_c_496_p N_mirror_c_478_n N_mirror_c_485_n \
 N_mirror_c_486_n N_mirror_c_498_p N_mirror_c_487_n N_mirror_c_488_n \
 N_mirror_c_500_p N_mirror_c_489_n N_mirror_c_501_p N_mirror_c_502_p \
 N_mirror_c_503_p N_mirror_c_504_p N_mirror_c_505_p N_mirror_c_506_p \
 N_mirror_c_507_p N_mirror_MN1_d N_mirror_MP1_d N_mirror_MP1_g N_mirror_MP2_g \
 vss )  PM_miller_ota_2stage\%mirror
x_PM_miller_ota_2stage\%vdd ( N_vdd_D1_noxref_neg N_vdd_D2_noxref_neg \
 N_vdd_c_636_n N_vdd_c_642_n N_vdd_c_585_n N_vdd_c_589_n N_vdd_c_586_n \
 N_vdd_c_593_n N_vdd_c_654_n N_vdd_c_657_n N_vdd_c_599_n N_vdd_c_658_n \
 N_vdd_c_732_p N_vdd_c_743_p N_vdd_c_693_p N_vdd_c_734_p N_vdd_c_600_n \
 N_vdd_c_659_n vdd N_vdd_c_661_n N_vdd_c_602_n N_vdd_c_668_n N_vdd_c_603_n \
 N_vdd_c_604_n N_vdd_c_605_n N_vdd_c_606_n N_vdd_c_609_n N_vdd_c_610_n \
 N_vdd_c_613_n N_vdd_c_676_n N_vdd_c_614_n N_vdd_c_615_n N_vdd_c_683_n \
 N_vdd_MP1_s N_vdd_MP2_s N_vdd_MP3_s vss )  PM_miller_ota_2stage\%vdd
x_PM_miller_ota_2stage\%ibias ( N_ibias_c_790_n N_ibias_c_791_n \
 N_ibias_c_796_n N_ibias_c_800_n N_ibias_c_802_n N_ibias_c_807_n ibias \
 N_ibias_c_784_n N_ibias_c_817_n N_ibias_c_822_n N_ibias_c_823_n \
 N_ibias_c_828_n N_ibias_c_831_n N_ibias_c_832_n N_ibias_c_834_n \
 N_ibias_c_836_n N_ibias_c_837_n N_ibias_c_838_n N_ibias_c_844_n \
 N_ibias_c_845_n N_ibias_c_848_n N_ibias_c_850_n N_ibias_c_851_n \
 N_ibias_c_852_n N_ibias_c_853_n N_ibias_c_854_n N_ibias_c_855_n \
 N_ibias_c_856_n N_ibias_c_858_n N_ibias_c_863_n N_ibias_c_868_n \
 N_ibias_c_785_n N_ibias_c_871_n N_ibias_c_873_n N_ibias_c_877_n \
 N_ibias_c_879_n N_ibias_c_885_n N_ibias_c_886_n N_ibias_c_888_n \
 N_ibias_MNREF_d N_ibias_MNTAIL_g N_ibias_MNREF_g N_ibias_MN3_g vss )  \
 PM_miller_ota_2stage\%ibias
x_PM_miller_ota_2stage\%out1 ( N_out1_c_946_n N_out1_c_947_n N_out1_c_948_n \
 N_out1_c_949_n N_out1_c_950_n N_out1_c_951_n N_out1_c_952_n N_out1_c_953_n \
 N_out1_c_954_n N_out1_c_955_n N_out1_c_956_n N_out1_c_957_n N_out1_c_958_n \
 N_out1_c_959_n N_out1_c_960_n N_out1_c_961_n N_out1_c_962_n N_out1_c_963_n \
 N_out1_c_964_n N_out1_c_965_n N_out1_c_966_n N_out1_c_967_n N_out1_c_968_n \
 N_out1_c_969_n N_out1_c_970_n N_out1_c_971_n N_out1_c_972_n N_out1_c_973_n \
 N_out1_c_974_n N_out1_c_975_n N_out1_c_976_n N_out1_c_1486_p N_out1_c_977_n \
 N_out1_c_978_n N_out1_c_979_n N_out1_c_980_n N_out1_c_981_n N_out1_c_982_n \
 N_out1_c_983_n N_out1_c_984_n N_out1_c_985_n N_out1_c_986_n N_out1_c_987_n \
 N_out1_c_988_n N_out1_c_989_n N_out1_c_990_n N_out1_c_991_n N_out1_c_992_n \
 N_out1_c_993_n N_out1_c_994_n N_out1_c_995_n N_out1_c_996_n N_out1_c_997_n \
 N_out1_c_998_n N_out1_c_999_n N_out1_c_1000_n N_out1_c_1001_n N_out1_c_1002_n \
 N_out1_c_1003_n N_out1_c_1004_n N_out1_c_1005_n N_out1_c_1006_n \
 N_out1_c_1007_n N_out1_c_1008_n N_out1_c_1009_n N_out1_c_1010_n \
 N_out1_c_1011_n N_out1_XCC_plus N_out1_c_1455_p N_out1_c_936_n \
 N_out1_c_1035_n N_out1_c_1038_n N_out1_c_1014_n N_out1_c_1068_n \
 N_out1_c_1487_p N_out1_c_1015_n N_out1_c_1016_n N_out1_c_1017_n \
 N_out1_c_941_n N_out1_c_942_n N_out1_c_1043_n N_out1_c_1047_n N_out1_c_1019_n \
 N_out1_c_1052_n N_out1_c_1020_n N_out1_c_1021_n N_out1_c_1022_n \
 N_out1_c_1023_n N_out1_c_1024_n N_out1_c_1025_n N_out1_c_1026_n \
 N_out1_c_1027_n N_out1_c_1028_n N_out1_c_1099_n N_out1_c_1029_n \
 N_out1_c_1030_n N_out1_c_1031_n N_out1_c_1124_p N_out1_c_1128_p \
 N_out1_c_1132_p N_out1_c_1136_p N_out1_c_1140_p N_out1_c_1144_p \
 N_out1_c_1148_p N_out1_c_1152_p N_out1_c_1156_p N_out1_c_1160_p \
 N_out1_c_1164_p N_out1_c_1168_p N_out1_c_1172_p N_out1_c_1176_p \
 N_out1_c_1180_p N_out1_c_1184_p N_out1_c_1188_p N_out1_c_1192_p \
 N_out1_c_1196_p N_out1_c_1200_p N_out1_c_1204_p N_out1_c_1208_p \
 N_out1_c_1121_p N_out1_c_1212_p N_out1_c_1216_p N_out1_c_1220_p \
 N_out1_c_1224_p N_out1_c_1228_p N_out1_c_1232_p N_out1_c_1236_p \
 N_out1_c_1240_p N_out1_c_1244_p N_out1_c_1248_p N_out1_c_1252_p \
 N_out1_c_1256_p N_out1_c_1260_p N_out1_c_1264_p N_out1_c_1268_p \
 N_out1_c_1272_p N_out1_c_1276_p N_out1_c_1280_p N_out1_c_1284_p \
 N_out1_c_1288_p N_out1_c_1292_p N_out1_c_1296_p N_out1_c_1300_p \
 N_out1_c_1304_p N_out1_c_1308_p N_out1_c_1312_p N_out1_c_1316_p \
 N_out1_c_1320_p N_out1_c_1324_p N_out1_c_1328_p N_out1_c_1332_p \
 N_out1_c_1336_p N_out1_c_1340_p N_out1_c_1344_p N_out1_c_1348_p \
 N_out1_c_1352_p N_out1_c_1356_p N_out1_c_1360_p N_out1_c_1364_p \
 N_out1_c_1368_p N_out1_c_1372_p N_out1_c_1376_p N_out1_c_1380_p \
 N_out1_c_1384_p N_out1_c_1032_n N_out1_c_1488_p N_out1_c_1836_p \
 N_out1_c_1840_p N_out1_c_1844_p N_out1_c_1848_p N_out1_c_1485_p \
 N_out1_c_1856_p N_out1_c_1860_p N_out1_c_1864_p N_out1_c_1868_p \
 N_out1_c_1872_p N_out1_c_1876_p N_out1_c_1880_p N_out1_c_1884_p \
 N_out1_c_1888_p N_out1_c_1892_p N_out1_c_1896_p N_out1_c_1900_p \
 N_out1_c_1904_p N_out1_c_1908_p N_out1_c_1912_p N_out1_c_1916_p \
 N_out1_c_1920_p N_out1_c_1924_p N_out1_c_1928_p N_out1_c_1932_p \
 N_out1_c_1936_p N_out1_c_1940_p N_out1_c_1944_p N_out1_c_1948_p \
 N_out1_c_1952_p N_out1_c_1956_p N_out1_c_1960_p N_out1_c_1964_p \
 N_out1_c_1968_p N_out1_c_1972_p N_out1_c_1976_p N_out1_c_1980_p \
 N_out1_c_1984_p N_out1_c_1988_p N_out1_c_1992_p N_out1_c_1996_p \
 N_out1_c_2000_p N_out1_c_2004_p N_out1_c_2008_p N_out1_c_2012_p \
 N_out1_c_2016_p N_out1_c_2020_p N_out1_c_2024_p N_out1_c_2028_p \
 N_out1_c_2032_p N_out1_c_2036_p N_out1_c_2040_p N_out1_c_2044_p \
 N_out1_c_2048_p N_out1_c_2052_p N_out1_c_2056_p N_out1_c_2060_p \
 N_out1_c_2064_p N_out1_c_2068_p N_out1_c_2072_p N_out1_c_2076_p \
 N_out1_c_2080_p N_out1_c_2084_p N_out1_c_2088_p N_out1_c_2092_p \
 N_out1_c_1830_p N_out1_c_1501_p N_out1_c_1505_p N_out1_c_1509_p \
 N_out1_c_1513_p N_out1_c_1517_p N_out1_c_1521_p N_out1_c_1525_p \
 N_out1_c_1529_p N_out1_c_1533_p N_out1_c_1537_p N_out1_c_1541_p \
 N_out1_c_1545_p N_out1_c_1549_p N_out1_c_1553_p N_out1_c_1557_p \
 N_out1_c_1561_p N_out1_c_1565_p N_out1_c_1569_p N_out1_c_1573_p \
 N_out1_c_1577_p N_out1_c_1581_p N_out1_c_1585_p N_out1_c_1589_p \
 N_out1_c_1593_p N_out1_c_1597_p N_out1_c_1601_p N_out1_c_1605_p \
 N_out1_c_1609_p N_out1_c_1613_p N_out1_c_1617_p N_out1_c_1621_p \
 N_out1_c_1625_p N_out1_c_1629_p N_out1_c_1633_p N_out1_c_1637_p \
 N_out1_c_1641_p N_out1_c_1645_p N_out1_c_1649_p N_out1_c_1653_p \
 N_out1_c_1657_p N_out1_c_1661_p N_out1_c_1665_p N_out1_c_1669_p \
 N_out1_c_1673_p N_out1_c_1677_p N_out1_c_1681_p N_out1_c_1685_p \
 N_out1_c_1689_p N_out1_c_1693_p N_out1_c_1697_p N_out1_c_1701_p \
 N_out1_c_1705_p N_out1_c_1709_p N_out1_c_1713_p N_out1_c_1717_p \
 N_out1_c_1721_p N_out1_c_1725_p N_out1_c_1729_p N_out1_c_1733_p \
 N_out1_c_1737_p N_out1_c_1741_p N_out1_c_1745_p N_out1_c_1749_p \
 N_out1_c_1753_p N_out1_c_1757_p N_out1_c_1761_p N_out1_c_1101_n \
 N_out1_c_1103_n N_out1_c_1104_n N_out1_MN2_d N_out1_MP2_d N_out1_MP3_g vss )  \
 PM_miller_ota_2stage\%out1
x_PM_miller_ota_2stage\%vout ( N_vout_c_2104_n N_vout_c_2105_n N_vout_c_2106_n \
 N_vout_c_2107_n N_vout_c_2108_n N_vout_c_2109_n N_vout_c_2110_n \
 N_vout_c_2111_n N_vout_c_2112_n N_vout_c_2113_n N_vout_c_2114_n \
 N_vout_c_2115_n N_vout_c_2116_n N_vout_c_2117_n N_vout_c_2118_n \
 N_vout_c_2119_n N_vout_c_2120_n N_vout_c_2121_n N_vout_c_2122_n \
 N_vout_c_2123_n N_vout_c_2124_n N_vout_c_2125_n N_vout_c_2126_n \
 N_vout_c_2127_n N_vout_c_2128_n N_vout_c_2129_n N_vout_c_2130_n \
 N_vout_c_2131_n N_vout_c_2132_n N_vout_c_2133_n N_vout_c_2134_n \
 N_vout_c_2135_n N_vout_c_2136_n N_vout_c_2137_n N_vout_c_2138_n \
 N_vout_c_2139_n N_vout_c_2140_n N_vout_c_2141_n N_vout_c_2142_n \
 N_vout_c_2143_n N_vout_c_2144_n N_vout_c_2145_n N_vout_c_2146_n \
 N_vout_c_2147_n N_vout_c_2148_n N_vout_c_2149_n N_vout_c_2150_n \
 N_vout_c_2151_n N_vout_c_2152_n N_vout_c_2153_n N_vout_c_2154_n \
 N_vout_c_2155_n N_vout_c_2156_n N_vout_c_2157_n N_vout_c_2158_n \
 N_vout_c_2159_n N_vout_c_2160_n N_vout_c_2161_n N_vout_c_2162_n \
 N_vout_c_2163_n N_vout_c_2164_n N_vout_c_2165_n N_vout_c_2166_n \
 N_vout_c_2167_n N_vout_c_2168_n N_vout_c_2169_n N_vout_c_2170_n \
 N_vout_c_2171_n N_vout_XCC_minus N_vout_c_2173_n N_vout_c_2174_n \
 N_vout_c_2211_n N_vout_c_2175_n N_vout_c_2176_n N_vout_c_2181_n \
 N_vout_c_2217_n N_vout_c_2184_n vout N_vout_c_2219_n N_vout_c_2186_n \
 N_vout_c_2221_n N_vout_c_2187_n N_vout_c_2188_n N_vout_c_2193_n \
 N_vout_c_2194_n N_vout_c_2195_n N_vout_c_2196_n N_vout_c_2197_n \
 N_vout_c_2200_n N_vout_c_2201_n N_vout_c_2222_n N_vout_c_2202_n \
 N_vout_c_2616_n N_vout_c_2620_n N_vout_c_2624_n N_vout_c_2628_n \
 N_vout_c_2632_n N_vout_c_2636_n N_vout_c_2640_n N_vout_c_2644_n \
 N_vout_c_2648_n N_vout_c_2652_n N_vout_c_2656_n N_vout_c_2660_n \
 N_vout_c_2664_n N_vout_c_2668_n N_vout_c_2672_n N_vout_c_2676_n \
 N_vout_c_2680_n N_vout_c_2684_n N_vout_c_2688_n N_vout_c_2692_n \
 N_vout_c_2696_n N_vout_c_2700_n N_vout_c_2704_n N_vout_c_2708_n \
 N_vout_c_2712_n N_vout_c_2716_n N_vout_c_2720_n N_vout_c_2724_n \
 N_vout_c_2728_n N_vout_c_2732_n N_vout_c_2736_n N_vout_c_2740_n \
 N_vout_c_2744_n N_vout_c_2748_n N_vout_c_2752_n N_vout_c_2756_n \
 N_vout_c_2760_n N_vout_c_2764_n N_vout_c_2768_n N_vout_c_2772_n \
 N_vout_c_2776_n N_vout_c_2780_n N_vout_c_2784_n N_vout_c_2788_n \
 N_vout_c_2792_n N_vout_c_2796_n N_vout_c_2800_n N_vout_c_2804_n \
 N_vout_c_2808_n N_vout_c_2812_n N_vout_c_2816_n N_vout_c_2820_n \
 N_vout_c_2824_n N_vout_c_2828_n N_vout_c_2832_n N_vout_c_2836_n \
 N_vout_c_2840_n N_vout_c_2844_n N_vout_c_2848_n N_vout_c_2852_n \
 N_vout_c_2856_n N_vout_c_2860_n N_vout_c_2864_n N_vout_c_2868_n \
 N_vout_c_2872_n N_vout_c_2876_n N_vout_c_2880_n N_vout_c_2884_n \
 N_vout_c_2886_n N_vout_c_2887_n N_vout_c_2888_n N_vout_c_2889_n \
 N_vout_c_2890_n N_vout_c_2891_n N_vout_c_2892_n N_vout_c_2893_n \
 N_vout_c_2894_n N_vout_c_2895_n N_vout_c_2896_n N_vout_c_2897_n \
 N_vout_c_2898_n N_vout_c_2899_n N_vout_c_2900_n N_vout_c_2901_n \
 N_vout_c_2902_n N_vout_c_2903_n N_vout_c_2904_n N_vout_c_2905_n \
 N_vout_c_2906_n N_vout_c_2907_n N_vout_c_2908_n N_vout_c_2909_n \
 N_vout_c_2910_n N_vout_c_2911_n N_vout_c_2912_n N_vout_c_2913_n \
 N_vout_c_2914_n N_vout_c_2915_n N_vout_c_2916_n N_vout_c_2917_n \
 N_vout_c_2918_n N_vout_c_2919_n N_vout_c_2920_n N_vout_c_2921_n \
 N_vout_c_2922_n N_vout_c_2923_n N_vout_c_2924_n N_vout_c_2925_n \
 N_vout_c_2926_n N_vout_c_2927_n N_vout_c_2928_n N_vout_c_2929_n \
 N_vout_c_2930_n N_vout_c_2931_n N_vout_c_2932_n N_vout_c_2933_n \
 N_vout_c_2934_n N_vout_c_2935_n N_vout_c_2936_n N_vout_c_2937_n \
 N_vout_c_2938_n N_vout_c_2939_n N_vout_c_2940_n N_vout_c_2941_n \
 N_vout_c_2942_n N_vout_c_2943_n N_vout_c_2944_n N_vout_c_2945_n \
 N_vout_c_2946_n N_vout_c_2947_n N_vout_c_2948_n N_vout_c_2949_n \
 N_vout_c_2950_n N_vout_c_2204_n N_vout_c_2954_n N_vout_c_2957_n \
 N_vout_c_2961_n N_vout_c_2965_n N_vout_c_2969_n N_vout_c_2973_n \
 N_vout_c_2977_n N_vout_c_2981_n N_vout_c_2985_n N_vout_c_2989_n \
 N_vout_c_2993_n N_vout_c_2997_n N_vout_c_3001_n N_vout_c_3005_n \
 N_vout_c_3009_n N_vout_c_3013_n N_vout_c_3017_n N_vout_c_3021_n \
 N_vout_c_3025_n N_vout_c_3029_n N_vout_c_3033_n N_vout_c_2205_n \
 N_vout_c_3041_n N_vout_c_3045_n N_vout_c_3049_n N_vout_c_3053_n \
 N_vout_c_3057_n N_vout_c_3061_n N_vout_c_3065_n N_vout_c_3069_n \
 N_vout_c_3073_n N_vout_c_3077_n N_vout_c_3081_n N_vout_c_3085_n \
 N_vout_c_3089_n N_vout_c_3093_n N_vout_c_3097_n N_vout_c_3101_n \
 N_vout_c_3105_n N_vout_c_3109_n N_vout_c_3113_n N_vout_c_3117_n \
 N_vout_c_3121_n N_vout_c_3125_n N_vout_c_3129_n N_vout_c_3133_n \
 N_vout_c_3137_n N_vout_c_3141_n N_vout_c_3145_n N_vout_c_3149_n \
 N_vout_c_3153_n N_vout_c_3157_n N_vout_c_3161_n N_vout_c_3165_n \
 N_vout_c_3169_n N_vout_c_3173_n N_vout_c_3177_n N_vout_c_3181_n \
 N_vout_c_3185_n N_vout_c_3189_n N_vout_c_3193_n N_vout_c_3197_n \
 N_vout_c_3201_n N_vout_c_3205_n N_vout_c_3209_n N_vout_c_3213_n N_vout_MN3_d \
 N_vout_MP3_d vss )  PM_miller_ota_2stage\%vout
x_PM_miller_ota_2stage\%vinn ( N_vinn_c_3218_n vinn N_vinn_c_3219_n \
 N_vinn_c_3220_n N_vinn_c_3221_n N_vinn_c_3222_n N_vinn_c_3233_n N_vinn_MN1_g \
 vss )  PM_miller_ota_2stage\%vinn
x_PM_miller_ota_2stage\%vinp ( N_vinp_c_3248_n vinp N_vinp_c_3241_n \
 N_vinp_c_3251_n N_vinp_c_3252_n N_vinp_c_3242_n N_vinp_c_3254_n N_vinp_MN2_g ) \
 PM_miller_ota_2stage\%vinp
cc_1 ( N_tail_c_1_p N_vss_D1_noxref_pos ) capacitor c=0.206847f
cc_2 ( N_tail_c_2_p N_vss_D1_noxref_pos ) capacitor c=0.203367f
cc_3 ( N_tail_c_3_p N_vss_D1_noxref_pos ) capacitor c=0.164232f
cc_4 ( N_tail_c_4_p N_vss_D1_noxref_pos ) capacitor c=0.206847f
cc_5 ( N_tail_c_5_p N_vss_D1_noxref_pos ) capacitor c=0.203364f
cc_6 ( N_tail_c_6_p N_vss_D1_noxref_pos ) capacitor c=0.00197556f
cc_7 ( N_tail_c_7_p N_vss_D1_noxref_pos ) capacitor c=0.00419482f
cc_8 ( N_tail_c_8_p N_vss_D1_noxref_pos ) capacitor c=0.00197556f
cc_9 ( N_tail_c_9_p N_vss_D1_noxref_pos ) capacitor c=0.0170696f
cc_10 ( N_tail_c_10_p N_vss_D1_noxref_pos ) capacitor c=0.482593f
cc_11 ( N_tail_c_11_p N_vss_D1_noxref_pos ) capacitor c=0.124079f
cc_12 ( N_tail_c_12_p N_vss_D1_noxref_pos ) capacitor c=0.0122438f
cc_13 ( N_tail_c_13_p N_vss_D1_noxref_pos ) capacitor c=0.0199159f
cc_14 ( N_tail_c_14_p N_vss_D1_noxref_pos ) capacitor c=0.00746388f
cc_15 ( N_tail_c_15_p N_vss_D1_noxref_pos ) capacitor c=0.0131027f
cc_16 ( N_tail_MN1_s N_vss_D1_noxref_pos ) capacitor c=0.145398f
cc_17 ( N_tail_MNTAIL_d N_vss_D1_noxref_pos ) capacitor c=0.061116f
cc_18 ( N_tail_MN2_s N_vss_D1_noxref_pos ) capacitor c=0.145398f
cc_19 ( N_tail_c_3_p N_vss_c_95_n ) capacitor c=0.0329587f
cc_20 ( N_tail_MNTAIL_d N_vss_c_95_n ) capacitor c=0.00450832f
cc_21 ( N_tail_c_3_p N_vss_c_97_n ) capacitor c=0.0323747f
cc_22 ( N_tail_c_7_p N_vss_c_97_n ) capacitor c=6.99602e-19
cc_23 ( N_tail_c_13_p N_vss_c_97_n ) capacitor c=0.00183779f
cc_24 ( N_tail_MNTAIL_d N_vss_c_97_n ) capacitor c=0.0049399f
cc_25 ( N_tail_c_3_p N_vss_c_101_n ) capacitor c=5.69689e-19
cc_26 ( N_tail_MNTAIL_d N_vss_c_101_n ) capacitor c=3.65066e-19
cc_27 ( N_tail_c_3_p N_vss_c_103_n ) capacitor c=0.0196151f
cc_28 ( N_tail_MNTAIL_d N_vss_c_103_n ) capacitor c=0.00391227f
cc_29 ( N_tail_c_3_p N_vss_c_105_n ) capacitor c=0.0583952f
cc_30 ( N_tail_c_3_p N_vss_MNTAIL_s ) capacitor c=0.0091221f
cc_31 ( N_tail_c_1_p N_mirror_c_471_n ) capacitor c=0.0227044f
cc_32 ( N_tail_c_2_p N_mirror_c_471_n ) capacitor c=0.0256561f
cc_33 ( N_tail_c_9_p N_mirror_c_471_n ) capacitor c=0.0200435f
cc_34 ( N_tail_c_10_p N_mirror_c_471_n ) capacitor c=0.218999f
cc_35 ( N_tail_c_12_p N_mirror_c_471_n ) capacitor c=0.00137911f
cc_36 ( N_tail_MN1_s N_mirror_c_471_n ) capacitor c=0.00686591f
cc_37 ( N_tail_c_2_p N_mirror_c_477_n ) capacitor c=2.46726e-19
cc_38 ( N_tail_c_2_p N_mirror_c_478_n ) capacitor c=0.00404563f
cc_39 ( N_tail_c_1_p N_mirror_MN1_d ) capacitor c=0.0033269f
cc_40 ( N_tail_c_2_p N_mirror_MN1_d ) capacitor c=0.00353178f
cc_41 ( N_tail_c_9_p N_mirror_MN1_d ) capacitor c=0.00391227f
cc_42 ( N_tail_c_11_p N_vdd_c_585_n ) capacitor c=0.0319036f
cc_43 ( N_tail_c_10_p N_vdd_c_586_n ) capacitor c=0.184991f
cc_44 ( N_tail_c_3_p N_ibias_c_784_n ) capacitor c=0.00233153f
cc_45 ( N_tail_c_3_p N_ibias_c_785_n ) capacitor c=6.19889e-19
cc_46 ( N_tail_c_3_p N_ibias_MNTAIL_g ) capacitor c=0.123725f
cc_47 ( N_tail_c_7_p N_ibias_MNTAIL_g ) capacitor c=0.00274648f
cc_48 ( N_tail_c_10_p N_ibias_MNTAIL_g ) capacitor c=0.00160205f
cc_49 ( N_tail_c_13_p N_ibias_MNTAIL_g ) capacitor c=0.00347668f
cc_50 ( N_tail_c_4_p N_out1_c_936_n ) capacitor c=0.0264486f
cc_51 ( N_tail_c_5_p N_out1_c_936_n ) capacitor c=0.0253727f
cc_52 ( N_tail_c_11_p N_out1_c_936_n ) capacitor c=0.0200435f
cc_53 ( N_tail_c_15_p N_out1_c_936_n ) capacitor c=0.00216109f
cc_54 ( N_tail_MN2_s N_out1_c_936_n ) capacitor c=0.00679723f
cc_55 ( N_tail_c_5_p N_out1_c_941_n ) capacitor c=5.70114e-19
cc_56 ( N_tail_c_5_p N_out1_c_942_n ) capacitor c=0.00226375f
cc_57 ( N_tail_c_4_p N_out1_MN2_d ) capacitor c=0.0033269f
cc_58 ( N_tail_c_5_p N_out1_MN2_d ) capacitor c=0.00366798f
cc_59 ( N_tail_c_11_p N_out1_MN2_d ) capacitor c=0.00391227f
cc_60 ( N_tail_c_10_p N_vinn_c_3218_n ) capacitor c=9.08292e-19
cc_61 ( N_tail_c_10_p N_vinn_c_3219_n ) capacitor c=0.0396899f
cc_62 ( N_tail_c_1_p N_vinn_c_3220_n ) capacitor c=0.00193458f
cc_63 ( N_tail_c_1_p N_vinn_c_3221_n ) capacitor c=6.81074e-19
cc_64 ( N_tail_c_10_p N_vinn_c_3222_n ) capacitor c=0.00121351f
cc_65 ( N_tail_c_1_p N_vinn_MN1_g ) capacitor c=0.16755f
cc_66 ( N_tail_c_2_p N_vinn_MN1_g ) capacitor c=0.167745f
cc_67 ( N_tail_c_6_p N_vinn_MN1_g ) capacitor c=0.00256573f
cc_68 ( N_tail_c_9_p N_vinn_MN1_g ) capacitor c=0.0613858f
cc_69 ( N_tail_c_12_p N_vinn_MN1_g ) capacitor c=0.00677843f
cc_70 ( N_tail_c_4_p N_vinp_c_3241_n ) capacitor c=0.00193458f
cc_71 ( N_tail_c_4_p N_vinp_c_3242_n ) capacitor c=6.81074e-19
cc_72 ( N_tail_c_4_p N_vinp_MN2_g ) capacitor c=0.16755f
cc_73 ( N_tail_c_5_p N_vinp_MN2_g ) capacitor c=0.167657f
cc_74 ( N_tail_c_8_p N_vinp_MN2_g ) capacitor c=0.00256573f
cc_75 ( N_tail_c_11_p N_vinp_MN2_g ) capacitor c=0.0613858f
cc_76 ( N_tail_c_15_p N_vinp_MN2_g ) capacitor c=0.00678203f
cc_77 ( N_vss_D1_noxref_pos N_mirror_c_471_n ) capacitor c=0.00408188f
cc_78 ( N_vss_D1_noxref_pos N_mirror_c_477_n ) capacitor c=0.0042709f
cc_79 ( N_vss_D1_noxref_pos N_mirror_c_478_n ) capacitor c=0.0137554f
cc_80 ( N_vss_D1_noxref_pos N_mirror_c_485_n ) capacitor c=0.209564f
cc_81 ( N_vss_D1_noxref_pos N_mirror_c_486_n ) capacitor c=0.0254018f
cc_82 ( N_vss_D1_noxref_pos N_mirror_c_487_n ) capacitor c=0.178994f
cc_83 ( N_vss_D1_noxref_pos N_mirror_c_488_n ) capacitor c=0.0221074f
cc_84 ( N_vss_D1_noxref_pos N_mirror_c_489_n ) capacitor c=0.00719959f
cc_85 ( N_vss_D1_noxref_pos N_mirror_MN1_d ) capacitor c=0.143702f
cc_86 ( N_vss_c_116_p N_vdd_D2_noxref_neg ) capacitor c=0.0142581f
cc_87 ( N_vss_D1_noxref_pos N_vdd_c_585_n ) capacitor c=1.50421f
cc_88 ( N_vss_D1_noxref_pos N_vdd_c_589_n ) capacitor c=0.161834f
cc_89 ( N_vss_c_119_p N_vdd_c_589_n ) capacitor c=0.00293793f
cc_90 ( N_vss_MNREF_s N_vdd_c_589_n ) capacitor c=0.00436675f
cc_91 ( N_vss_D1_noxref_pos N_vdd_c_586_n ) capacitor c=0.0127917f
cc_92 ( N_vss_D1_noxref_pos N_vdd_c_593_n ) capacitor c=0.228196f
cc_93 ( N_vss_c_123_p N_vdd_c_593_n ) capacitor c=4.28408e-19
cc_94 ( N_vss_c_119_p N_vdd_c_593_n ) capacitor c=0.0785979f
cc_95 ( N_vss_c_125_p N_vdd_c_593_n ) capacitor c=0.00146805f
cc_96 ( N_vss_c_126_p N_vdd_c_593_n ) capacitor c=0.00133614f
cc_97 ( N_vss_MNREF_s N_vdd_c_593_n ) capacitor c=0.00598274f
cc_98 ( N_vss_D1_noxref_pos N_vdd_c_599_n ) capacitor c=0.304019f
cc_99 ( N_vss_c_116_p N_vdd_c_600_n ) capacitor c=0.00305907f
cc_100 ( N_vss_D1_noxref_pos vdd ) capacitor c=0.749743f
cc_101 ( N_vss_D1_noxref_pos N_vdd_c_602_n ) capacitor c=0.0587884f
cc_102 ( N_vss_D1_noxref_pos N_vdd_c_603_n ) capacitor c=0.391573f
cc_103 ( N_vss_D1_noxref_pos N_vdd_c_604_n ) capacitor c=0.0133534f
cc_104 ( N_vss_D1_noxref_pos N_vdd_c_605_n ) capacitor c=0.0605999f
cc_105 ( N_vss_D1_noxref_pos N_vdd_c_606_n ) capacitor c=0.16236f
cc_106 ( N_vss_c_125_p N_vdd_c_606_n ) capacitor c=4.2864e-19
cc_107 ( N_vss_c_126_p N_vdd_c_606_n ) capacitor c=0.085787f
cc_108 ( N_vss_D1_noxref_pos N_vdd_c_609_n ) capacitor c=0.197024f
cc_109 ( N_vss_D1_noxref_pos N_vdd_c_610_n ) capacitor c=0.004418f
cc_110 ( N_vss_c_140_p N_vdd_c_610_n ) capacitor c=0.085787f
cc_111 ( N_vss_c_116_p N_vdd_c_610_n ) capacitor c=0.213365f
cc_112 ( N_vss_c_116_p N_vdd_c_613_n ) capacitor c=0.0178128f
cc_113 ( N_vss_D1_noxref_pos N_vdd_c_614_n ) capacitor c=0.00367162f
cc_114 ( N_vss_D1_noxref_pos N_vdd_c_615_n ) capacitor c=0.004259f
cc_115 ( N_vss_D1_noxref_pos N_ibias_c_790_n ) capacitor c=0.00269693f
cc_116 ( N_vss_D1_noxref_pos N_ibias_c_791_n ) capacitor c=0.0808952f
cc_117 ( N_vss_c_147_p N_ibias_c_791_n ) capacitor c=8.12602e-19
cc_118 ( N_vss_c_123_p N_ibias_c_791_n ) capacitor c=0.0225986f
cc_119 ( N_vss_c_103_n N_ibias_c_791_n ) capacitor c=2.62096e-19
cc_120 ( N_vss_MNREF_s N_ibias_c_791_n ) capacitor c=0.00450832f
cc_121 ( N_vss_D1_noxref_pos N_ibias_c_796_n ) capacitor c=0.0793027f
cc_122 ( N_vss_c_119_p N_ibias_c_796_n ) capacitor c=0.0298345f
cc_123 ( N_vss_c_103_n N_ibias_c_796_n ) capacitor c=2.62096e-19
cc_124 ( N_vss_MNREF_s N_ibias_c_796_n ) capacitor c=0.00450832f
cc_125 ( N_vss_D1_noxref_pos N_ibias_c_800_n ) capacitor c=0.00150111f
cc_126 ( N_vss_c_147_p N_ibias_c_800_n ) capacitor c=0.00141359f
cc_127 ( N_vss_D1_noxref_pos N_ibias_c_802_n ) capacitor c=0.00168795f
cc_128 ( N_vss_c_158_p N_ibias_c_802_n ) capacitor c=8.7644e-19
cc_129 ( N_vss_c_159_p N_ibias_c_802_n ) capacitor c=9.34114e-19
cc_130 ( N_vss_c_160_p N_ibias_c_802_n ) capacitor c=0.00106473f
cc_131 ( N_vss_c_161_p N_ibias_c_802_n ) capacitor c=5.37991e-19
cc_132 ( N_vss_D1_noxref_pos N_ibias_c_807_n ) capacitor c=0.00179735f
cc_133 ( N_vss_c_125_p N_ibias_c_807_n ) capacitor c=7.04725e-19
cc_134 ( N_vss_c_103_n N_ibias_c_807_n ) capacitor c=5.61478e-19
cc_135 ( N_vss_D1_noxref_pos ibias ) capacitor c=0.156741f
cc_136 ( N_vss_c_147_p ibias ) capacitor c=0.00812475f
cc_137 ( N_vss_c_167_p ibias ) capacitor c=0.0254975f
cc_138 ( N_vss_D1_noxref_pos N_ibias_c_784_n ) capacitor c=0.116978f
cc_139 ( N_vss_c_95_n N_ibias_c_784_n ) capacitor c=0.00194614f
cc_140 ( N_vss_c_170_p N_ibias_c_784_n ) capacitor c=0.0106275f
cc_141 ( N_vss_c_105_n N_ibias_c_784_n ) capacitor c=0.0166963f
cc_142 ( N_vss_D1_noxref_pos N_ibias_c_817_n ) capacitor c=0.116359f
cc_143 ( N_vss_c_170_p N_ibias_c_817_n ) capacitor c=0.0302169f
cc_144 ( N_vss_c_147_p N_ibias_c_817_n ) capacitor c=0.00677762f
cc_145 ( vss N_ibias_c_817_n ) capacitor c=6.96957e-19
cc_146 ( N_vss_c_105_n N_ibias_c_817_n ) capacitor c=0.00203418f
cc_147 ( N_vss_D1_noxref_pos N_ibias_c_822_n ) capacitor c=0.0135473f
cc_148 ( N_vss_D1_noxref_pos N_ibias_c_823_n ) capacitor c=0.0808345f
cc_149 ( N_vss_c_170_p N_ibias_c_823_n ) capacitor c=0.0177408f
cc_150 ( N_vss_c_147_p N_ibias_c_823_n ) capacitor c=0.0293204f
cc_151 ( N_vss_c_105_n N_ibias_c_823_n ) capacitor c=0.0482797f
cc_152 ( N_vss_c_167_p N_ibias_c_823_n ) capacitor c=0.0147088f
cc_153 ( N_vss_D1_noxref_pos N_ibias_c_828_n ) capacitor c=0.0830508f
cc_154 ( N_vss_c_103_n N_ibias_c_828_n ) capacitor c=0.0482797f
cc_155 ( N_vss_c_140_p N_ibias_c_828_n ) capacitor c=0.055778f
cc_156 ( N_vss_D1_noxref_pos N_ibias_c_831_n ) capacitor c=0.0120497f
cc_157 ( N_vss_D1_noxref_pos N_ibias_c_832_n ) capacitor c=0.00667512f
cc_158 ( N_vss_c_147_p N_ibias_c_832_n ) capacitor c=0.0047266f
cc_159 ( N_vss_D1_noxref_pos N_ibias_c_834_n ) capacitor c=0.00365682f
cc_160 ( N_vss_c_119_p N_ibias_c_834_n ) capacitor c=0.00863804f
cc_161 ( N_vss_D1_noxref_pos N_ibias_c_836_n ) capacitor c=0.0121408f
cc_162 ( N_vss_D1_noxref_pos N_ibias_c_837_n ) capacitor c=0.0113587f
cc_163 ( N_vss_D1_noxref_pos N_ibias_c_838_n ) capacitor c=3.13938f
cc_164 ( N_vss_c_119_p N_ibias_c_838_n ) capacitor c=0.01802f
cc_165 ( N_vss_c_125_p N_ibias_c_838_n ) capacitor c=4.86579e-19
cc_166 ( N_vss_c_159_p N_ibias_c_838_n ) capacitor c=0.225388f
cc_167 ( N_vss_c_126_p N_ibias_c_838_n ) capacitor c=0.0060203f
cc_168 ( N_vss_MNREF_s N_ibias_c_838_n ) capacitor c=0.00300355f
cc_169 ( N_vss_D1_noxref_pos N_ibias_c_844_n ) capacitor c=0.00452872f
cc_170 ( N_vss_D1_noxref_pos N_ibias_c_845_n ) capacitor c=0.571513f
cc_171 ( N_vss_c_158_p N_ibias_c_845_n ) capacitor c=8.36545e-19
cc_172 ( N_vss_c_160_p N_ibias_c_845_n ) capacitor c=0.00232174f
cc_173 ( N_vss_D1_noxref_pos N_ibias_c_848_n ) capacitor c=0.0257832f
cc_174 ( N_vss_c_160_p N_ibias_c_848_n ) capacitor c=0.00774835f
cc_175 ( N_vss_D1_noxref_pos N_ibias_c_850_n ) capacitor c=0.010573f
cc_176 ( N_vss_D1_noxref_pos N_ibias_c_851_n ) capacitor c=0.0134661f
cc_177 ( N_vss_D1_noxref_pos N_ibias_c_852_n ) capacitor c=0.00748706f
cc_178 ( N_vss_D1_noxref_pos N_ibias_c_853_n ) capacitor c=0.00894974f
cc_179 ( N_vss_D1_noxref_pos N_ibias_c_854_n ) capacitor c=0.00746388f
cc_180 ( N_vss_D1_noxref_pos N_ibias_c_855_n ) capacitor c=0.00279067f
cc_181 ( N_vss_D1_noxref_pos N_ibias_c_856_n ) capacitor c=0.00377082f
cc_182 ( N_vss_c_126_p N_ibias_c_856_n ) capacitor c=0.0058339f
cc_183 ( N_vss_D1_noxref_pos N_ibias_c_858_n ) capacitor c=0.00711572f
cc_184 ( N_vss_c_147_p N_ibias_c_858_n ) capacitor c=0.00192059f
cc_185 ( N_vss_c_123_p N_ibias_c_858_n ) capacitor c=0.0022533f
cc_186 ( N_vss_c_105_n N_ibias_c_858_n ) capacitor c=5.75465e-19
cc_187 ( N_vss_c_140_p N_ibias_c_858_n ) capacitor c=0.0105573f
cc_188 ( N_vss_D1_noxref_pos N_ibias_c_863_n ) capacitor c=0.0037415f
cc_189 ( N_vss_c_219_p N_ibias_c_863_n ) capacitor c=8.77312e-19
cc_190 ( N_vss_c_159_p N_ibias_c_863_n ) capacitor c=0.00720093f
cc_191 ( N_vss_c_160_p N_ibias_c_863_n ) capacitor c=0.00496363f
cc_192 ( N_vss_c_161_p N_ibias_c_863_n ) capacitor c=0.013756f
cc_193 ( N_vss_D1_noxref_pos N_ibias_c_868_n ) capacitor c=0.0163399f
cc_194 ( N_vss_c_95_n N_ibias_c_868_n ) capacitor c=6.19889e-19
cc_195 ( N_vss_D1_noxref_pos N_ibias_c_785_n ) capacitor c=0.0163399f
cc_196 ( N_vss_D1_noxref_pos N_ibias_c_871_n ) capacitor c=0.0124202f
cc_197 ( N_vss_c_147_p N_ibias_c_871_n ) capacitor c=0.00410861f
cc_198 ( N_vss_D1_noxref_pos N_ibias_c_873_n ) capacitor c=0.0115417f
cc_199 ( N_vss_c_147_p N_ibias_c_873_n ) capacitor c=0.00406374f
cc_200 ( N_vss_c_123_p N_ibias_c_873_n ) capacitor c=6.72284e-19
cc_201 ( N_vss_c_140_p N_ibias_c_873_n ) capacitor c=0.00193054f
cc_202 ( N_vss_D1_noxref_pos N_ibias_c_877_n ) capacitor c=0.0146296f
cc_203 ( N_vss_c_159_p N_ibias_c_877_n ) capacitor c=3.2142e-19
cc_204 ( N_vss_D1_noxref_pos N_ibias_c_879_n ) capacitor c=0.0116958f
cc_205 ( N_vss_c_219_p N_ibias_c_879_n ) capacitor c=9.72937e-19
cc_206 ( N_vss_c_159_p N_ibias_c_879_n ) capacitor c=3.2142e-19
cc_207 ( N_vss_c_237_p N_ibias_c_879_n ) capacitor c=0.00376004f
cc_208 ( N_vss_c_160_p N_ibias_c_879_n ) capacitor c=5.96698e-19
cc_209 ( N_vss_c_161_p N_ibias_c_879_n ) capacitor c=0.00115f
cc_210 ( N_vss_D1_noxref_pos N_ibias_c_885_n ) capacitor c=0.00559799f
cc_211 ( N_vss_D1_noxref_pos N_ibias_c_886_n ) capacitor c=0.00554389f
cc_212 ( N_vss_c_147_p N_ibias_c_886_n ) capacitor c=0.0011787f
cc_213 ( N_vss_D1_noxref_pos N_ibias_c_888_n ) capacitor c=0.0054898f
cc_214 ( N_vss_c_158_p N_ibias_c_888_n ) capacitor c=6.52483e-19
cc_215 ( N_vss_c_159_p N_ibias_c_888_n ) capacitor c=0.0011798f
cc_216 ( N_vss_D1_noxref_pos N_ibias_MNREF_d ) capacitor c=0.0612642f
cc_217 ( N_vss_c_123_p N_ibias_MNREF_d ) capacitor c=0.00450832f
cc_218 ( N_vss_c_119_p N_ibias_MNREF_d ) capacitor c=0.00450832f
cc_219 ( N_vss_D1_noxref_pos N_ibias_MNTAIL_g ) capacitor c=0.0389725f
cc_220 ( N_vss_c_95_n N_ibias_MNTAIL_g ) capacitor c=0.0611362f
cc_221 ( N_vss_c_97_n N_ibias_MNTAIL_g ) capacitor c=0.0617383f
cc_222 ( N_vss_c_101_n N_ibias_MNTAIL_g ) capacitor c=0.00281837f
cc_223 ( N_vss_c_103_n N_ibias_MNTAIL_g ) capacitor c=0.0357644f
cc_224 ( N_vss_D1_noxref_pos N_ibias_MNREF_g ) capacitor c=0.0279693f
cc_225 ( N_vss_c_123_p N_ibias_MNREF_g ) capacitor c=0.0609824f
cc_226 ( N_vss_c_119_p N_ibias_MNREF_g ) capacitor c=0.0634816f
cc_227 ( N_vss_c_125_p N_ibias_MNREF_g ) capacitor c=0.00246511f
cc_228 ( N_vss_c_126_p N_ibias_MNREF_g ) capacitor c=0.00284987f
cc_229 ( N_vss_D1_noxref_pos N_ibias_MN3_g ) capacitor c=0.0407266f
cc_230 ( N_vss_c_260_p N_ibias_MN3_g ) capacitor c=0.249024f
cc_231 ( N_vss_c_219_p N_ibias_MN3_g ) capacitor c=0.00178036f
cc_232 ( N_vss_c_161_p N_ibias_MN3_g ) capacitor c=0.00170142f
cc_233 ( N_vss_D1_noxref_pos N_out1_c_946_n ) capacitor c=0.0012126f
cc_234 ( N_vss_D1_noxref_pos N_out1_c_947_n ) capacitor c=8.98893e-19
cc_235 ( N_vss_D1_noxref_pos N_out1_c_948_n ) capacitor c=8.98893e-19
cc_236 ( N_vss_D1_noxref_pos N_out1_c_949_n ) capacitor c=8.98893e-19
cc_237 ( N_vss_D1_noxref_pos N_out1_c_950_n ) capacitor c=8.98893e-19
cc_238 ( N_vss_D1_noxref_pos N_out1_c_951_n ) capacitor c=8.98893e-19
cc_239 ( N_vss_D1_noxref_pos N_out1_c_952_n ) capacitor c=8.98893e-19
cc_240 ( N_vss_D1_noxref_pos N_out1_c_953_n ) capacitor c=8.98893e-19
cc_241 ( N_vss_D1_noxref_pos N_out1_c_954_n ) capacitor c=8.98893e-19
cc_242 ( N_vss_D1_noxref_pos N_out1_c_955_n ) capacitor c=8.98893e-19
cc_243 ( N_vss_D1_noxref_pos N_out1_c_956_n ) capacitor c=8.98893e-19
cc_244 ( N_vss_D1_noxref_pos N_out1_c_957_n ) capacitor c=8.98893e-19
cc_245 ( N_vss_D1_noxref_pos N_out1_c_958_n ) capacitor c=8.98893e-19
cc_246 ( N_vss_D1_noxref_pos N_out1_c_959_n ) capacitor c=8.98893e-19
cc_247 ( N_vss_D1_noxref_pos N_out1_c_960_n ) capacitor c=8.98893e-19
cc_248 ( N_vss_D1_noxref_pos N_out1_c_961_n ) capacitor c=8.98893e-19
cc_249 ( N_vss_D1_noxref_pos N_out1_c_962_n ) capacitor c=8.98893e-19
cc_250 ( N_vss_D1_noxref_pos N_out1_c_963_n ) capacitor c=8.98893e-19
cc_251 ( N_vss_D1_noxref_pos N_out1_c_964_n ) capacitor c=8.98893e-19
cc_252 ( N_vss_D1_noxref_pos N_out1_c_965_n ) capacitor c=8.98893e-19
cc_253 ( N_vss_D1_noxref_pos N_out1_c_966_n ) capacitor c=8.98893e-19
cc_254 ( N_vss_D1_noxref_pos N_out1_c_967_n ) capacitor c=8.98893e-19
cc_255 ( N_vss_D1_noxref_pos N_out1_c_968_n ) capacitor c=8.98893e-19
cc_256 ( N_vss_D1_noxref_pos N_out1_c_969_n ) capacitor c=8.98893e-19
cc_257 ( N_vss_D1_noxref_pos N_out1_c_970_n ) capacitor c=8.98893e-19
cc_258 ( N_vss_D1_noxref_pos N_out1_c_971_n ) capacitor c=8.98893e-19
cc_259 ( N_vss_D1_noxref_pos N_out1_c_972_n ) capacitor c=8.98893e-19
cc_260 ( N_vss_D1_noxref_pos N_out1_c_973_n ) capacitor c=8.98893e-19
cc_261 ( N_vss_D1_noxref_pos N_out1_c_974_n ) capacitor c=8.98893e-19
cc_262 ( N_vss_D1_noxref_pos N_out1_c_975_n ) capacitor c=8.98893e-19
cc_263 ( N_vss_D1_noxref_pos N_out1_c_976_n ) capacitor c=0.00104508f
cc_264 ( N_vss_D1_noxref_pos N_out1_c_977_n ) capacitor c=8.98893e-19
cc_265 ( N_vss_D1_noxref_pos N_out1_c_978_n ) capacitor c=8.98893e-19
cc_266 ( N_vss_D1_noxref_pos N_out1_c_979_n ) capacitor c=8.98893e-19
cc_267 ( N_vss_D1_noxref_pos N_out1_c_980_n ) capacitor c=8.98893e-19
cc_268 ( N_vss_D1_noxref_pos N_out1_c_981_n ) capacitor c=8.98893e-19
cc_269 ( N_vss_D1_noxref_pos N_out1_c_982_n ) capacitor c=8.98893e-19
cc_270 ( N_vss_D1_noxref_pos N_out1_c_983_n ) capacitor c=8.98893e-19
cc_271 ( N_vss_D1_noxref_pos N_out1_c_984_n ) capacitor c=8.98893e-19
cc_272 ( N_vss_D1_noxref_pos N_out1_c_985_n ) capacitor c=8.98893e-19
cc_273 ( N_vss_D1_noxref_pos N_out1_c_986_n ) capacitor c=8.98893e-19
cc_274 ( N_vss_D1_noxref_pos N_out1_c_987_n ) capacitor c=8.98893e-19
cc_275 ( N_vss_D1_noxref_pos N_out1_c_988_n ) capacitor c=8.98893e-19
cc_276 ( N_vss_D1_noxref_pos N_out1_c_989_n ) capacitor c=8.98893e-19
cc_277 ( N_vss_D1_noxref_pos N_out1_c_990_n ) capacitor c=8.98893e-19
cc_278 ( N_vss_D1_noxref_pos N_out1_c_991_n ) capacitor c=8.98893e-19
cc_279 ( N_vss_D1_noxref_pos N_out1_c_992_n ) capacitor c=8.98893e-19
cc_280 ( N_vss_D1_noxref_pos N_out1_c_993_n ) capacitor c=8.98893e-19
cc_281 ( N_vss_D1_noxref_pos N_out1_c_994_n ) capacitor c=8.98893e-19
cc_282 ( N_vss_D1_noxref_pos N_out1_c_995_n ) capacitor c=8.98893e-19
cc_283 ( N_vss_D1_noxref_pos N_out1_c_996_n ) capacitor c=8.98893e-19
cc_284 ( N_vss_D1_noxref_pos N_out1_c_997_n ) capacitor c=8.98893e-19
cc_285 ( N_vss_D1_noxref_pos N_out1_c_998_n ) capacitor c=8.98893e-19
cc_286 ( N_vss_D1_noxref_pos N_out1_c_999_n ) capacitor c=8.98893e-19
cc_287 ( N_vss_D1_noxref_pos N_out1_c_1000_n ) capacitor c=8.98893e-19
cc_288 ( N_vss_D1_noxref_pos N_out1_c_1001_n ) capacitor c=8.98893e-19
cc_289 ( N_vss_D1_noxref_pos N_out1_c_1002_n ) capacitor c=8.98893e-19
cc_290 ( N_vss_D1_noxref_pos N_out1_c_1003_n ) capacitor c=8.98893e-19
cc_291 ( N_vss_D1_noxref_pos N_out1_c_1004_n ) capacitor c=8.98893e-19
cc_292 ( N_vss_D1_noxref_pos N_out1_c_1005_n ) capacitor c=8.98893e-19
cc_293 ( N_vss_D1_noxref_pos N_out1_c_1006_n ) capacitor c=8.98893e-19
cc_294 ( N_vss_D1_noxref_pos N_out1_c_1007_n ) capacitor c=8.98893e-19
cc_295 ( N_vss_D1_noxref_pos N_out1_c_1008_n ) capacitor c=8.98893e-19
cc_296 ( N_vss_D1_noxref_pos N_out1_c_1009_n ) capacitor c=8.98893e-19
cc_297 ( N_vss_D1_noxref_pos N_out1_c_1010_n ) capacitor c=8.98893e-19
cc_298 ( N_vss_D1_noxref_pos N_out1_c_1011_n ) capacitor c=0.00172175f
cc_299 ( N_vss_D1_noxref_pos N_out1_XCC_plus ) capacitor c=26.9912f
cc_300 ( N_vss_D1_noxref_pos N_out1_c_936_n ) capacitor c=0.00422414f
cc_301 ( N_vss_D1_noxref_pos N_out1_c_1014_n ) capacitor c=0.295783f
cc_302 ( N_vss_D1_noxref_pos N_out1_c_1015_n ) capacitor c=0.0045882f
cc_303 ( N_vss_D1_noxref_pos N_out1_c_1016_n ) capacitor c=0.0021814f
cc_304 ( N_vss_D1_noxref_pos N_out1_c_1017_n ) capacitor c=2.14679e-19
cc_305 ( N_vss_D1_noxref_pos N_out1_c_942_n ) capacitor c=0.0180147f
cc_306 ( N_vss_D1_noxref_pos N_out1_c_1019_n ) capacitor c=0.208196f
cc_307 ( N_vss_D1_noxref_pos N_out1_c_1020_n ) capacitor c=0.261165f
cc_308 ( N_vss_D1_noxref_pos N_out1_c_1021_n ) capacitor c=0.496457f
cc_309 ( N_vss_D1_noxref_pos N_out1_c_1022_n ) capacitor c=0.217437f
cc_310 ( N_vss_D1_noxref_pos N_out1_c_1023_n ) capacitor c=0.0139682f
cc_311 ( N_vss_D1_noxref_pos N_out1_c_1024_n ) capacitor c=0.0195603f
cc_312 ( N_vss_D1_noxref_pos N_out1_c_1025_n ) capacitor c=0.0129137f
cc_313 ( N_vss_D1_noxref_pos N_out1_c_1026_n ) capacitor c=0.0145831f
cc_314 ( N_vss_D1_noxref_pos N_out1_c_1027_n ) capacitor c=0.0105111f
cc_315 ( N_vss_D1_noxref_pos N_out1_c_1028_n ) capacitor c=0.0121055f
cc_316 ( N_vss_D1_noxref_pos N_out1_c_1029_n ) capacitor c=0.00567203f
cc_317 ( N_vss_D1_noxref_pos N_out1_c_1030_n ) capacitor c=0.00396692f
cc_318 ( N_vss_D1_noxref_pos N_out1_c_1031_n ) capacitor c=5.35704e-19
cc_319 ( N_vss_D1_noxref_pos N_out1_c_1032_n ) capacitor c=0.286094f
cc_320 ( N_vss_D1_noxref_pos N_out1_MN2_d ) capacitor c=0.144111f
cc_321 ( N_vss_c_116_p N_out1_MP3_g ) capacitor c=0.00460668f
cc_322 ( N_vss_D1_noxref_pos N_vout_c_2104_n ) capacitor c=5.35704e-19
cc_323 ( N_vss_D1_noxref_pos N_vout_c_2105_n ) capacitor c=0.00102235f
cc_324 ( N_vss_D1_noxref_pos N_vout_c_2106_n ) capacitor c=8.98893e-19
cc_325 ( N_vss_D1_noxref_pos N_vout_c_2107_n ) capacitor c=8.98893e-19
cc_326 ( N_vss_D1_noxref_pos N_vout_c_2108_n ) capacitor c=8.98893e-19
cc_327 ( N_vss_D1_noxref_pos N_vout_c_2109_n ) capacitor c=8.98893e-19
cc_328 ( N_vss_D1_noxref_pos N_vout_c_2110_n ) capacitor c=8.98893e-19
cc_329 ( N_vss_D1_noxref_pos N_vout_c_2111_n ) capacitor c=8.98893e-19
cc_330 ( N_vss_D1_noxref_pos N_vout_c_2112_n ) capacitor c=8.98893e-19
cc_331 ( N_vss_D1_noxref_pos N_vout_c_2113_n ) capacitor c=8.98893e-19
cc_332 ( N_vss_D1_noxref_pos N_vout_c_2114_n ) capacitor c=8.98893e-19
cc_333 ( N_vss_D1_noxref_pos N_vout_c_2115_n ) capacitor c=8.98893e-19
cc_334 ( N_vss_D1_noxref_pos N_vout_c_2116_n ) capacitor c=8.98893e-19
cc_335 ( N_vss_D1_noxref_pos N_vout_c_2117_n ) capacitor c=8.98893e-19
cc_336 ( N_vss_D1_noxref_pos N_vout_c_2118_n ) capacitor c=8.98893e-19
cc_337 ( N_vss_D1_noxref_pos N_vout_c_2119_n ) capacitor c=8.98893e-19
cc_338 ( N_vss_D1_noxref_pos N_vout_c_2120_n ) capacitor c=8.98893e-19
cc_339 ( N_vss_D1_noxref_pos N_vout_c_2121_n ) capacitor c=8.98893e-19
cc_340 ( N_vss_D1_noxref_pos N_vout_c_2122_n ) capacitor c=8.98893e-19
cc_341 ( N_vss_D1_noxref_pos N_vout_c_2123_n ) capacitor c=8.98893e-19
cc_342 ( N_vss_D1_noxref_pos N_vout_c_2124_n ) capacitor c=8.98893e-19
cc_343 ( N_vss_D1_noxref_pos N_vout_c_2125_n ) capacitor c=8.98893e-19
cc_344 ( N_vss_D1_noxref_pos N_vout_c_2126_n ) capacitor c=8.66149e-19
cc_345 ( N_vss_D1_noxref_pos N_vout_c_2127_n ) capacitor c=8.91392e-19
cc_346 ( N_vss_D1_noxref_pos N_vout_c_2128_n ) capacitor c=8.98893e-19
cc_347 ( N_vss_D1_noxref_pos N_vout_c_2129_n ) capacitor c=8.98893e-19
cc_348 ( N_vss_D1_noxref_pos N_vout_c_2130_n ) capacitor c=8.98893e-19
cc_349 ( N_vss_D1_noxref_pos N_vout_c_2131_n ) capacitor c=8.98893e-19
cc_350 ( N_vss_D1_noxref_pos N_vout_c_2132_n ) capacitor c=8.98893e-19
cc_351 ( N_vss_D1_noxref_pos N_vout_c_2133_n ) capacitor c=8.98893e-19
cc_352 ( N_vss_D1_noxref_pos N_vout_c_2134_n ) capacitor c=8.98893e-19
cc_353 ( N_vss_D1_noxref_pos N_vout_c_2135_n ) capacitor c=9.2307e-19
cc_354 ( N_vss_D1_noxref_pos N_vout_c_2136_n ) capacitor c=8.98893e-19
cc_355 ( N_vss_D1_noxref_pos N_vout_c_2137_n ) capacitor c=8.98893e-19
cc_356 ( N_vss_D1_noxref_pos N_vout_c_2138_n ) capacitor c=8.98893e-19
cc_357 ( N_vss_D1_noxref_pos N_vout_c_2139_n ) capacitor c=8.98893e-19
cc_358 ( N_vss_D1_noxref_pos N_vout_c_2140_n ) capacitor c=8.98893e-19
cc_359 ( N_vss_D1_noxref_pos N_vout_c_2141_n ) capacitor c=8.98893e-19
cc_360 ( N_vss_D1_noxref_pos N_vout_c_2142_n ) capacitor c=8.98893e-19
cc_361 ( N_vss_D1_noxref_pos N_vout_c_2143_n ) capacitor c=8.98893e-19
cc_362 ( N_vss_D1_noxref_pos N_vout_c_2144_n ) capacitor c=8.98893e-19
cc_363 ( N_vss_D1_noxref_pos N_vout_c_2145_n ) capacitor c=8.98893e-19
cc_364 ( N_vss_D1_noxref_pos N_vout_c_2146_n ) capacitor c=8.98893e-19
cc_365 ( N_vss_D1_noxref_pos N_vout_c_2147_n ) capacitor c=8.98893e-19
cc_366 ( N_vss_D1_noxref_pos N_vout_c_2148_n ) capacitor c=8.98893e-19
cc_367 ( N_vss_D1_noxref_pos N_vout_c_2149_n ) capacitor c=8.98893e-19
cc_368 ( N_vss_D1_noxref_pos N_vout_c_2150_n ) capacitor c=8.98893e-19
cc_369 ( N_vss_D1_noxref_pos N_vout_c_2151_n ) capacitor c=8.98893e-19
cc_370 ( N_vss_D1_noxref_pos N_vout_c_2152_n ) capacitor c=8.98893e-19
cc_371 ( N_vss_D1_noxref_pos N_vout_c_2153_n ) capacitor c=8.98893e-19
cc_372 ( N_vss_D1_noxref_pos N_vout_c_2154_n ) capacitor c=8.98893e-19
cc_373 ( N_vss_D1_noxref_pos N_vout_c_2155_n ) capacitor c=8.98893e-19
cc_374 ( N_vss_D1_noxref_pos N_vout_c_2156_n ) capacitor c=8.98893e-19
cc_375 ( N_vss_D1_noxref_pos N_vout_c_2157_n ) capacitor c=8.98893e-19
cc_376 ( N_vss_D1_noxref_pos N_vout_c_2158_n ) capacitor c=8.98893e-19
cc_377 ( N_vss_D1_noxref_pos N_vout_c_2159_n ) capacitor c=8.98893e-19
cc_378 ( N_vss_D1_noxref_pos N_vout_c_2160_n ) capacitor c=8.98893e-19
cc_379 ( N_vss_D1_noxref_pos N_vout_c_2161_n ) capacitor c=8.98893e-19
cc_380 ( N_vss_D1_noxref_pos N_vout_c_2162_n ) capacitor c=8.98893e-19
cc_381 ( N_vss_D1_noxref_pos N_vout_c_2163_n ) capacitor c=8.98893e-19
cc_382 ( N_vss_D1_noxref_pos N_vout_c_2164_n ) capacitor c=8.98893e-19
cc_383 ( N_vss_D1_noxref_pos N_vout_c_2165_n ) capacitor c=8.98893e-19
cc_384 ( N_vss_D1_noxref_pos N_vout_c_2166_n ) capacitor c=8.98893e-19
cc_385 ( N_vss_D1_noxref_pos N_vout_c_2167_n ) capacitor c=8.98893e-19
cc_386 ( N_vss_D1_noxref_pos N_vout_c_2168_n ) capacitor c=8.98893e-19
cc_387 ( N_vss_D1_noxref_pos N_vout_c_2169_n ) capacitor c=8.98893e-19
cc_388 ( N_vss_D1_noxref_pos N_vout_c_2170_n ) capacitor c=8.98893e-19
cc_389 ( N_vss_D1_noxref_pos N_vout_c_2171_n ) capacitor c=0.347605f
cc_390 ( N_vss_D1_noxref_pos N_vout_XCC_minus ) capacitor c=25.3455f
cc_391 ( N_vss_D1_noxref_pos N_vout_c_2173_n ) capacitor c=0.130222f
cc_392 ( N_vss_c_116_p N_vout_c_2174_n ) capacitor c=0.00135909f
cc_393 ( N_vss_D1_noxref_pos N_vout_c_2175_n ) capacitor c=0.0036337f
cc_394 ( N_vss_D1_noxref_pos N_vout_c_2176_n ) capacitor c=0.215323f
cc_395 ( N_vss_c_260_p N_vout_c_2176_n ) capacitor c=0.0835751f
cc_396 ( N_vss_c_219_p N_vout_c_2176_n ) capacitor c=6.18232e-19
cc_397 ( N_vss_c_161_p N_vout_c_2176_n ) capacitor c=6.56149e-19
cc_398 ( N_vss_MN3_s N_vout_c_2176_n ) capacitor c=0.0120905f
cc_399 ( N_vss_D1_noxref_pos N_vout_c_2181_n ) capacitor c=0.109942f
cc_400 ( N_vss_c_260_p N_vout_c_2181_n ) capacitor c=0.0430876f
cc_401 ( N_vss_MN3_s N_vout_c_2181_n ) capacitor c=0.00559972f
cc_402 ( N_vss_D1_noxref_pos N_vout_c_2184_n ) capacitor c=0.00187054f
cc_403 ( N_vss_c_260_p N_vout_c_2184_n ) capacitor c=5.69656e-19
cc_404 ( N_vss_D1_noxref_pos N_vout_c_2186_n ) capacitor c=0.202524f
cc_405 ( N_vss_D1_noxref_pos N_vout_c_2187_n ) capacitor c=0.233751f
cc_406 ( N_vss_D1_noxref_pos N_vout_c_2188_n ) capacitor c=1.92043f
cc_407 ( N_vss_c_260_p N_vout_c_2188_n ) capacitor c=0.019309f
cc_408 ( N_vss_c_219_p N_vout_c_2188_n ) capacitor c=3.65847e-19
cc_409 ( N_vss_c_161_p N_vout_c_2188_n ) capacitor c=0.00374554f
cc_410 ( N_vss_MN3_s N_vout_c_2188_n ) capacitor c=0.00328914f
cc_411 ( N_vss_D1_noxref_pos N_vout_c_2193_n ) capacitor c=0.0139682f
cc_412 ( N_vss_D1_noxref_pos N_vout_c_2194_n ) capacitor c=0.156364f
cc_413 ( N_vss_D1_noxref_pos N_vout_c_2195_n ) capacitor c=0.0251521f
cc_414 ( N_vss_D1_noxref_pos N_vout_c_2196_n ) capacitor c=0.153382f
cc_415 ( N_vss_D1_noxref_pos N_vout_c_2197_n ) capacitor c=0.208611f
cc_416 ( N_vss_c_260_p N_vout_c_2197_n ) capacitor c=0.0196783f
cc_417 ( N_vss_MN3_s N_vout_c_2197_n ) capacitor c=0.00391227f
cc_418 ( N_vss_D1_noxref_pos N_vout_c_2200_n ) capacitor c=0.0128522f
cc_419 ( N_vss_D1_noxref_pos N_vout_c_2201_n ) capacitor c=0.328023f
cc_420 ( N_vss_D1_noxref_pos N_vout_c_2202_n ) capacitor c=0.0176895f
cc_421 ( N_vss_c_260_p N_vout_c_2202_n ) capacitor c=0.0025579f
cc_422 ( N_vss_D1_noxref_pos N_vout_c_2204_n ) capacitor c=0.605762f
cc_423 ( N_vss_D1_noxref_pos N_vout_c_2205_n ) capacitor c=2.64129e-19
cc_424 ( N_vss_D1_noxref_pos N_vout_MN3_d ) capacitor c=0.119501f
cc_425 ( N_vss_c_260_p N_vout_MN3_d ) capacitor c=0.0176902f
cc_426 ( N_vss_D1_noxref_pos N_vinn_c_3218_n ) capacitor c=0.00214653f
cc_427 ( N_vss_D1_noxref_pos N_vinn_c_3219_n ) capacitor c=0.165102f
cc_428 ( N_vss_D1_noxref_pos N_vinn_c_3220_n ) capacitor c=0.0857368f
cc_429 ( N_vss_D1_noxref_pos N_vinn_c_3221_n ) capacitor c=0.0288239f
cc_430 ( N_vss_D1_noxref_pos N_vinn_c_3222_n ) capacitor c=0.0270746f
cc_431 ( N_vss_D1_noxref_pos N_vinn_c_3233_n ) capacitor c=0.00554389f
cc_432 ( N_vss_D1_noxref_pos N_vinn_MN1_g ) capacitor c=0.0634928f
cc_433 ( N_vss_D1_noxref_pos N_vinp_c_3248_n ) capacitor c=0.00214653f
cc_434 ( N_vss_D1_noxref_pos vinp ) capacitor c=0.151012f
cc_435 ( N_vss_D1_noxref_pos N_vinp_c_3241_n ) capacitor c=0.111626f
cc_436 ( N_vss_D1_noxref_pos N_vinp_c_3251_n ) capacitor c=0.0103475f
cc_437 ( N_vss_D1_noxref_pos N_vinp_c_3252_n ) capacitor c=0.0288239f
cc_438 ( N_vss_D1_noxref_pos N_vinp_c_3242_n ) capacitor c=0.0288239f
cc_439 ( N_vss_D1_noxref_pos N_vinp_c_3254_n ) capacitor c=0.00559799f
cc_440 ( N_vss_D1_noxref_pos N_vinp_MN2_g ) capacitor c=0.0624153f
cc_441 ( N_mirror_c_491_p N_vdd_D1_noxref_neg ) capacitor c=0.00281646f
cc_442 ( N_mirror_c_492_p N_vdd_D1_noxref_neg ) capacitor c=0.00188591f
cc_443 ( N_mirror_c_493_p N_vdd_D1_noxref_neg ) capacitor c=0.224108f
cc_444 ( N_mirror_c_494_p N_vdd_D1_noxref_neg ) capacitor c=0.00162792f
cc_445 ( N_mirror_c_495_p N_vdd_D1_noxref_neg ) capacitor c=0.00185847f
cc_446 ( N_mirror_c_496_p N_vdd_D1_noxref_neg ) capacitor c=0.00631936f
cc_447 ( N_mirror_c_486_n N_vdd_D1_noxref_neg ) capacitor c=0.0135529f
cc_448 ( N_mirror_c_498_p N_vdd_D1_noxref_neg ) capacitor c=0.219531f
cc_449 ( N_mirror_c_488_n N_vdd_D1_noxref_neg ) capacitor c=0.0152119f
cc_450 ( N_mirror_c_500_p N_vdd_D1_noxref_neg ) capacitor c=0.0103776f
cc_451 ( N_mirror_c_501_p N_vdd_D1_noxref_neg ) capacitor c=0.00194843f
cc_452 ( N_mirror_c_502_p N_vdd_D1_noxref_neg ) capacitor c=0.0288694f
cc_453 ( N_mirror_c_503_p N_vdd_D1_noxref_neg ) capacitor c=0.0262667f
cc_454 ( N_mirror_c_504_p N_vdd_D1_noxref_neg ) capacitor c=0.0217486f
cc_455 ( N_mirror_c_505_p N_vdd_D1_noxref_neg ) capacitor c=0.0288239f
cc_456 ( N_mirror_c_506_p N_vdd_D1_noxref_neg ) capacitor c=0.00554389f
cc_457 ( N_mirror_c_507_p N_vdd_D1_noxref_neg ) capacitor c=0.0054898f
cc_458 ( N_mirror_MP1_d N_vdd_D1_noxref_neg ) capacitor c=0.160545f
cc_459 ( N_mirror_MP1_g N_vdd_D1_noxref_neg ) capacitor c=0.0656947f
cc_460 ( N_mirror_MP2_g N_vdd_D1_noxref_neg ) capacitor c=0.0656947f
cc_461 ( N_mirror_c_492_p N_vdd_c_636_n ) capacitor c=0.0147487f
cc_462 ( N_mirror_c_498_p N_vdd_c_636_n ) capacitor c=0.148556f
cc_463 ( N_mirror_c_500_p N_vdd_c_636_n ) capacitor c=0.00194278f
cc_464 ( N_mirror_c_502_p N_vdd_c_636_n ) capacitor c=6.81074e-19
cc_465 ( N_mirror_MP1_d N_vdd_c_636_n ) capacitor c=0.00373897f
cc_466 ( N_mirror_MP1_g N_vdd_c_636_n ) capacitor c=0.186201f
cc_467 ( N_mirror_c_493_p N_vdd_c_642_n ) capacitor c=0.0287182f
cc_468 ( N_mirror_MP1_d N_vdd_c_642_n ) capacitor c=0.0038414f
cc_469 ( N_mirror_MP1_g N_vdd_c_642_n ) capacitor c=0.188213f
cc_470 ( N_mirror_c_471_n N_vdd_c_585_n ) capacitor c=0.126354f
cc_471 ( N_mirror_c_492_p N_vdd_c_585_n ) capacitor c=2.75938e-19
cc_472 ( N_mirror_c_477_n N_vdd_c_585_n ) capacitor c=5.00358e-19
cc_473 ( N_mirror_c_478_n N_vdd_c_585_n ) capacitor c=0.00217842f
cc_474 ( N_mirror_c_485_n N_vdd_c_585_n ) capacitor c=0.0391228f
cc_475 ( N_mirror_c_486_n N_vdd_c_585_n ) capacitor c=0.00770712f
cc_476 ( N_mirror_c_487_n N_vdd_c_585_n ) capacitor c=0.0306143f
cc_477 ( N_mirror_c_501_p N_vdd_c_585_n ) capacitor c=7.89193e-19
cc_478 ( N_mirror_MN1_d N_vdd_c_585_n ) capacitor c=0.00326208f
cc_479 ( N_mirror_c_488_n N_vdd_c_654_n ) capacitor c=0.00189043f
cc_480 ( N_mirror_c_505_p N_vdd_c_654_n ) capacitor c=6.66512e-19
cc_481 ( N_mirror_MP2_g N_vdd_c_654_n ) capacitor c=0.187036f
cc_482 ( N_mirror_MP2_g N_vdd_c_657_n ) capacitor c=0.184965f
cc_483 ( N_mirror_MP2_g N_vdd_c_658_n ) capacitor c=0.0124287f
cc_484 ( N_mirror_MP1_g N_vdd_c_659_n ) capacitor c=0.00256573f
cc_485 ( N_mirror_c_493_p vdd ) capacitor c=0.127478f
cc_486 ( N_mirror_c_493_p N_vdd_c_661_n ) capacitor c=0.00441065f
cc_487 ( N_mirror_MP1_g N_vdd_c_661_n ) capacitor c=0.00731143f
cc_488 ( N_mirror_c_493_p N_vdd_c_602_n ) capacitor c=0.0183545f
cc_489 ( N_mirror_c_495_p N_vdd_c_602_n ) capacitor c=7.77943e-19
cc_490 ( N_mirror_c_498_p N_vdd_c_602_n ) capacitor c=0.00905092f
cc_491 ( N_mirror_MP1_d N_vdd_c_602_n ) capacitor c=0.00247517f
cc_492 ( N_mirror_MP1_g N_vdd_c_602_n ) capacitor c=0.0584235f
cc_493 ( N_mirror_MP1_g N_vdd_c_668_n ) capacitor c=0.0023738f
cc_494 ( N_mirror_c_492_p N_vdd_c_603_n ) capacitor c=0.0631857f
cc_495 ( N_mirror_c_495_p N_vdd_c_603_n ) capacitor c=5.77476e-19
cc_496 ( N_mirror_c_498_p N_vdd_c_603_n ) capacitor c=0.0028575f
cc_497 ( N_mirror_c_487_n N_vdd_c_603_n ) capacitor c=0.00203418f
cc_498 ( N_mirror_c_501_p N_vdd_c_603_n ) capacitor c=0.0883421f
cc_499 ( N_mirror_c_493_p N_vdd_c_604_n ) capacitor c=0.00383497f
cc_500 ( N_mirror_MP2_g N_vdd_c_605_n ) capacitor c=0.0607294f
cc_501 ( N_mirror_c_492_p N_vdd_c_676_n ) capacitor c=2.3458e-19
cc_502 ( N_mirror_c_493_p N_vdd_c_676_n ) capacitor c=5.72583e-19
cc_503 ( N_mirror_c_495_p N_vdd_c_676_n ) capacitor c=4.76769e-19
cc_504 ( N_mirror_c_498_p N_vdd_c_676_n ) capacitor c=0.00307644f
cc_505 ( N_mirror_MP1_g N_vdd_c_676_n ) capacitor c=0.00544354f
cc_506 ( N_mirror_c_493_p N_vdd_c_614_n ) capacitor c=6.65841e-19
cc_507 ( N_mirror_c_498_p N_vdd_c_614_n ) capacitor c=5.62156e-19
cc_508 ( N_mirror_MP2_g N_vdd_c_683_n ) capacitor c=0.00412567f
cc_509 ( N_mirror_c_492_p N_vdd_MP1_s ) capacitor c=0.00373897f
cc_510 ( N_mirror_c_493_p N_vdd_MP1_s ) capacitor c=0.0038414f
cc_511 ( N_mirror_c_487_n N_out1_c_1035_n ) capacitor c=3.00383e-19
cc_512 ( N_mirror_c_504_p N_out1_c_1035_n ) capacitor c=0.00141145f
cc_513 ( N_mirror_MP2_g N_out1_c_1035_n ) capacitor c=0.00504609f
cc_514 ( N_mirror_MP2_g N_out1_c_1038_n ) capacitor c=0.376651f
cc_515 ( N_mirror_c_494_p N_out1_c_1014_n ) capacitor c=0.00163777f
cc_516 ( N_mirror_c_487_n N_out1_c_1014_n ) capacitor c=0.0302038f
cc_517 ( N_mirror_c_488_n N_out1_c_1014_n ) capacitor c=0.0261962f
cc_518 ( N_mirror_c_504_p N_out1_c_1014_n ) capacitor c=0.00730859f
cc_519 ( N_mirror_c_487_n N_out1_c_1043_n ) capacitor c=0.00288072f
cc_520 ( N_mirror_c_488_n N_out1_c_1043_n ) capacitor c=0.00518668f
cc_521 ( N_mirror_c_504_p N_out1_c_1043_n ) capacitor c=5.50401e-19
cc_522 ( N_mirror_MP2_g N_out1_c_1043_n ) capacitor c=0.00133408f
cc_523 ( N_mirror_MP2_g N_out1_c_1047_n ) capacitor c=0.0149095f
cc_524 ( N_mirror_c_494_p N_out1_c_1019_n ) capacitor c=0.00154328f
cc_525 ( N_mirror_c_487_n N_out1_c_1019_n ) capacitor c=8.31819e-19
cc_526 ( N_mirror_c_488_n N_out1_c_1019_n ) capacitor c=0.00327881f
cc_527 ( N_mirror_MP2_g N_out1_c_1019_n ) capacitor c=0.0561983f
cc_528 ( N_mirror_MP2_g N_out1_c_1052_n ) capacitor c=0.00242097f
cc_529 ( N_mirror_c_471_n N_vinn_c_3220_n ) capacitor c=0.00189067f
cc_530 ( N_mirror_c_471_n N_vinn_c_3222_n ) capacitor c=7.29523e-19
cc_531 ( N_mirror_c_471_n N_vinn_MN1_g ) capacitor c=0.335718f
cc_532 ( N_mirror_c_477_n N_vinn_MN1_g ) capacitor c=0.00277842f
cc_533 ( N_mirror_c_478_n N_vinn_MN1_g ) capacitor c=0.00944948f
cc_534 ( N_mirror_c_485_n N_vinn_MN1_g ) capacitor c=0.00346982f
cc_535 ( N_vdd_c_589_n N_ibias_c_796_n ) capacitor c=0.0030903f
cc_536 ( N_vdd_c_593_n N_ibias_c_796_n ) capacitor c=0.00489257f
cc_537 ( N_vdd_c_610_n ibias ) capacitor c=0.00101455f
cc_538 ( N_vdd_c_610_n N_ibias_c_823_n ) capacitor c=2.8897e-19
cc_539 ( N_vdd_c_606_n N_ibias_c_828_n ) capacitor c=0.0108477f
cc_540 ( N_vdd_D2_noxref_neg N_ibias_c_838_n ) capacitor c=0.0324658f
cc_541 ( N_vdd_c_593_n N_ibias_c_838_n ) capacitor c=0.0293831f
cc_542 ( N_vdd_c_693_p N_ibias_c_838_n ) capacitor c=0.0196783f
cc_543 ( N_vdd_c_606_n N_ibias_c_838_n ) capacitor c=0.00203334f
cc_544 ( N_vdd_MP3_s N_ibias_c_838_n ) capacitor c=0.00391227f
cc_545 ( N_vdd_c_606_n N_ibias_c_858_n ) capacitor c=5.26955e-19
cc_546 ( N_vdd_c_589_n N_ibias_MNREF_d ) capacitor c=0.00436675f
cc_547 ( N_vdd_c_589_n N_ibias_MNREF_g ) capacitor c=0.0177138f
cc_548 ( N_vdd_c_593_n N_ibias_MNREF_g ) capacitor c=0.00228372f
cc_549 ( N_vdd_c_585_n N_out1_c_936_n ) capacitor c=0.144227f
cc_550 ( N_vdd_D1_noxref_neg N_out1_c_1035_n ) capacitor c=0.00276508f
cc_551 ( N_vdd_c_585_n N_out1_c_1035_n ) capacitor c=3.31581e-19
cc_552 ( N_vdd_c_654_n N_out1_c_1035_n ) capacitor c=2.5215e-19
cc_553 ( N_vdd_D1_noxref_neg N_out1_c_1038_n ) capacitor c=0.431714f
cc_554 ( N_vdd_c_654_n N_out1_c_1038_n ) capacitor c=0.0276824f
cc_555 ( N_vdd_c_657_n N_out1_c_1038_n ) capacitor c=0.0293224f
cc_556 ( N_vdd_c_658_n N_out1_c_1038_n ) capacitor c=2.70919e-19
cc_557 ( N_vdd_c_603_n N_out1_c_1038_n ) capacitor c=0.127206f
cc_558 ( N_vdd_c_604_n N_out1_c_1038_n ) capacitor c=0.133727f
cc_559 ( N_vdd_c_605_n N_out1_c_1038_n ) capacitor c=0.0200703f
cc_560 ( N_vdd_c_683_n N_out1_c_1038_n ) capacitor c=8.96216e-19
cc_561 ( N_vdd_MP2_s N_out1_c_1038_n ) capacitor c=0.00751169f
cc_562 ( N_vdd_D1_noxref_neg N_out1_c_1014_n ) capacitor c=0.0153398f
cc_563 ( N_vdd_c_585_n N_out1_c_1014_n ) capacitor c=0.0519032f
cc_564 ( N_vdd_D2_noxref_neg N_out1_c_1068_n ) capacitor c=0.00360796f
cc_565 ( N_vdd_c_585_n N_out1_c_1016_n ) capacitor c=5.17497e-19
cc_566 ( N_vdd_c_585_n N_out1_c_1017_n ) capacitor c=2.42832e-19
cc_567 ( N_vdd_c_585_n N_out1_c_941_n ) capacitor c=8.56311e-19
cc_568 ( N_vdd_c_585_n N_out1_c_942_n ) capacitor c=0.00203274f
cc_569 ( N_vdd_D1_noxref_neg N_out1_c_1043_n ) capacitor c=0.00543949f
cc_570 ( N_vdd_c_585_n N_out1_c_1043_n ) capacitor c=6.109e-19
cc_571 ( N_vdd_c_654_n N_out1_c_1043_n ) capacitor c=0.0113079f
cc_572 ( N_vdd_c_603_n N_out1_c_1043_n ) capacitor c=0.00213592f
cc_573 ( N_vdd_D1_noxref_neg N_out1_c_1047_n ) capacitor c=0.0159284f
cc_574 ( N_vdd_c_603_n N_out1_c_1047_n ) capacitor c=0.00797555f
cc_575 ( N_vdd_D1_noxref_neg N_out1_c_1019_n ) capacitor c=0.0174028f
cc_576 ( N_vdd_c_654_n N_out1_c_1019_n ) capacitor c=0.0200427f
cc_577 ( N_vdd_MP2_s N_out1_c_1019_n ) capacitor c=0.00375224f
cc_578 ( N_vdd_D1_noxref_neg N_out1_c_1052_n ) capacitor c=0.00185639f
cc_579 ( N_vdd_c_693_p N_out1_c_1020_n ) capacitor c=0.223674f
cc_580 ( N_vdd_c_599_n N_out1_c_1021_n ) capacitor c=0.0303426f
cc_581 ( N_vdd_c_732_p N_out1_c_1021_n ) capacitor c=0.00331628f
cc_582 ( N_vdd_c_693_p N_out1_c_1021_n ) capacitor c=3.30472e-19
cc_583 ( N_vdd_c_734_p N_out1_c_1021_n ) capacitor c=0.00324586f
cc_584 ( N_vdd_D2_noxref_neg N_out1_c_1022_n ) capacitor c=0.0324658f
cc_585 ( N_vdd_c_693_p N_out1_c_1022_n ) capacitor c=0.0196504f
cc_586 ( N_vdd_MP3_s N_out1_c_1022_n ) capacitor c=0.00391227f
cc_587 ( N_vdd_c_599_n N_out1_c_1024_n ) capacitor c=0.0158633f
cc_588 ( N_vdd_c_734_p N_out1_c_1024_n ) capacitor c=0.0100264f
cc_589 ( N_vdd_D2_noxref_neg N_out1_c_1027_n ) capacitor c=0.0155053f
cc_590 ( N_vdd_c_599_n N_out1_c_1027_n ) capacitor c=0.00672493f
cc_591 ( N_vdd_c_732_p N_out1_c_1027_n ) capacitor c=0.00442565f
cc_592 ( N_vdd_c_743_p N_out1_c_1027_n ) capacitor c=3.83118e-19
cc_593 ( N_vdd_c_734_p N_out1_c_1027_n ) capacitor c=0.0188144f
cc_594 ( N_vdd_MP3_s N_out1_c_1027_n ) capacitor c=0.00305185f
cc_595 ( N_vdd_D2_noxref_neg N_out1_c_1099_n ) capacitor c=0.527205f
cc_596 ( N_vdd_c_734_p N_out1_c_1099_n ) capacitor c=0.246557f
cc_597 ( N_vdd_D2_noxref_neg N_out1_c_1101_n ) capacitor c=0.0163712f
cc_598 ( N_vdd_c_734_p N_out1_c_1101_n ) capacitor c=6.19889e-19
cc_599 ( N_vdd_D2_noxref_neg N_out1_c_1103_n ) capacitor c=0.0163712f
cc_600 ( N_vdd_D2_noxref_neg N_out1_c_1104_n ) capacitor c=0.00559799f
cc_601 ( N_vdd_c_585_n N_out1_MN2_d ) capacitor c=0.00332683f
cc_602 ( N_vdd_D1_noxref_neg N_out1_MP2_d ) capacitor c=0.160749f
cc_603 ( N_vdd_c_654_n N_out1_MP2_d ) capacitor c=0.00387517f
cc_604 ( N_vdd_c_657_n N_out1_MP2_d ) capacitor c=0.00373897f
cc_605 ( N_vdd_c_605_n N_out1_MP2_d ) capacitor c=0.00391227f
cc_606 ( N_vdd_D2_noxref_neg N_out1_MP3_g ) capacitor c=0.0311792f
cc_607 ( N_vdd_c_732_p N_out1_MP3_g ) capacitor c=0.00248836f
cc_608 ( N_vdd_c_743_p N_out1_MP3_g ) capacitor c=0.00235146f
cc_609 ( N_vdd_c_693_p N_out1_MP3_g ) capacitor c=0.739792f
cc_610 ( N_vdd_c_734_p N_out1_MP3_g ) capacitor c=0.237144f
cc_611 ( N_vdd_c_600_n N_out1_MP3_g ) capacitor c=0.00180139f
cc_612 ( N_vdd_c_609_n N_out1_MP3_g ) capacitor c=0.00647811f
cc_613 ( N_vdd_D2_noxref_neg N_vout_c_2174_n ) capacitor c=0.595513f
cc_614 ( N_vdd_c_693_p N_vout_c_2174_n ) capacitor c=0.236178f
cc_615 ( N_vdd_MP3_s N_vout_c_2174_n ) capacitor c=0.0317287f
cc_616 ( N_vdd_D2_noxref_neg N_vout_c_2211_n ) capacitor c=0.714461f
cc_617 ( N_vdd_c_732_p N_vout_c_2211_n ) capacitor c=0.0025579f
cc_618 ( N_vdd_c_743_p N_vout_c_2211_n ) capacitor c=5.72206e-19
cc_619 ( N_vdd_c_693_p N_vout_c_2211_n ) capacitor c=0.158629f
cc_620 ( N_vdd_c_734_p N_vout_c_2211_n ) capacitor c=0.0542026f
cc_621 ( N_vdd_MP3_s N_vout_c_2211_n ) capacitor c=0.0379754f
cc_622 ( N_vdd_D2_noxref_neg N_vout_c_2217_n ) capacitor c=0.00187054f
cc_623 ( N_vdd_c_693_p N_vout_c_2217_n ) capacitor c=5.69656e-19
cc_624 ( N_vdd_D2_noxref_neg N_vout_c_2219_n ) capacitor c=0.154087f
cc_625 ( N_vdd_D2_noxref_neg N_vout_c_2186_n ) capacitor c=0.00591655f
cc_626 ( N_vdd_D2_noxref_neg N_vout_c_2221_n ) capacitor c=0.00905862f
cc_627 ( N_vdd_D2_noxref_neg N_vout_c_2222_n ) capacitor c=0.0225646f
cc_628 ( N_vdd_c_693_p N_vout_c_2222_n ) capacitor c=0.0025579f
cc_629 ( N_vdd_D2_noxref_neg N_vout_MP3_d ) capacitor c=0.46117f
cc_630 ( N_vdd_c_693_p N_vout_MP3_d ) capacitor c=0.0531962f
cc_631 ( N_vdd_c_734_p N_vout_MP3_d ) capacitor c=0.0170107f
cc_632 ( N_vdd_c_589_n N_vinp_c_3251_n ) capacitor c=0.00786207f
cc_633 ( N_ibias_c_838_n N_out1_MP3_g ) capacitor c=0.0362223f
cc_634 ( N_ibias_c_838_n N_vout_c_2174_n ) capacitor c=0.0196783f
cc_635 ( N_ibias_c_852_n N_vout_c_2176_n ) capacitor c=0.0133398f
cc_636 ( N_ibias_c_877_n N_vout_c_2176_n ) capacitor c=5.40733e-19
cc_637 ( N_ibias_MN3_g N_vout_c_2176_n ) capacitor c=0.169844f
cc_638 ( N_ibias_MN3_g N_vout_c_2181_n ) capacitor c=0.0798579f
cc_639 ( N_ibias_MN3_g N_vout_c_2184_n ) capacitor c=0.00246511f
cc_640 ( N_ibias_c_850_n N_vout_c_2188_n ) capacitor c=0.00439784f
cc_641 ( N_ibias_c_853_n N_vout_c_2188_n ) capacitor c=0.00647338f
cc_642 ( N_ibias_MN3_g N_vout_c_2188_n ) capacitor c=0.0337065f
cc_643 ( N_ibias_MN3_g N_vout_c_2197_n ) capacitor c=0.0360411f
cc_644 ( N_ibias_MN3_g N_vout_c_2202_n ) capacitor c=0.00248836f
cc_645 ( N_ibias_c_852_n N_vout_MN3_d ) capacitor c=0.001431f
cc_646 ( N_ibias_c_838_n N_vout_MP3_d ) capacitor c=0.00391227f
cc_647 ( N_out1_c_967_n N_vout_c_2104_n ) capacitor c=2.83987f
cc_648 ( N_out1_c_968_n N_vout_c_2104_n ) capacitor c=2.83987f
cc_649 ( N_out1_XCC_plus N_vout_c_2104_n ) capacitor c=0.778291f
cc_650 ( N_out1_c_1121_p N_vout_c_2104_n ) capacitor c=1.1849f
cc_651 ( N_out1_c_946_n N_vout_c_2105_n ) capacitor c=2.83987f
cc_652 ( N_out1_XCC_plus N_vout_c_2105_n ) capacitor c=1.02608f
cc_653 ( N_out1_c_1124_p N_vout_c_2105_n ) capacitor c=1.43895f
cc_654 ( N_out1_c_946_n N_vout_c_2106_n ) capacitor c=2.83987f
cc_655 ( N_out1_c_947_n N_vout_c_2106_n ) capacitor c=2.83987f
cc_656 ( N_out1_XCC_plus N_vout_c_2106_n ) capacitor c=0.780094f
cc_657 ( N_out1_c_1128_p N_vout_c_2106_n ) capacitor c=1.18464f
cc_658 ( N_out1_c_947_n N_vout_c_2107_n ) capacitor c=2.83987f
cc_659 ( N_out1_c_948_n N_vout_c_2107_n ) capacitor c=2.83987f
cc_660 ( N_out1_XCC_plus N_vout_c_2107_n ) capacitor c=0.780094f
cc_661 ( N_out1_c_1132_p N_vout_c_2107_n ) capacitor c=1.18464f
cc_662 ( N_out1_c_948_n N_vout_c_2108_n ) capacitor c=2.83987f
cc_663 ( N_out1_c_949_n N_vout_c_2108_n ) capacitor c=2.83987f
cc_664 ( N_out1_XCC_plus N_vout_c_2108_n ) capacitor c=0.780094f
cc_665 ( N_out1_c_1136_p N_vout_c_2108_n ) capacitor c=1.18464f
cc_666 ( N_out1_c_949_n N_vout_c_2109_n ) capacitor c=2.83987f
cc_667 ( N_out1_c_950_n N_vout_c_2109_n ) capacitor c=2.83987f
cc_668 ( N_out1_XCC_plus N_vout_c_2109_n ) capacitor c=0.780094f
cc_669 ( N_out1_c_1140_p N_vout_c_2109_n ) capacitor c=1.18464f
cc_670 ( N_out1_c_950_n N_vout_c_2110_n ) capacitor c=2.83987f
cc_671 ( N_out1_c_951_n N_vout_c_2110_n ) capacitor c=2.83987f
cc_672 ( N_out1_XCC_plus N_vout_c_2110_n ) capacitor c=0.780094f
cc_673 ( N_out1_c_1144_p N_vout_c_2110_n ) capacitor c=1.18464f
cc_674 ( N_out1_c_951_n N_vout_c_2111_n ) capacitor c=2.83987f
cc_675 ( N_out1_c_952_n N_vout_c_2111_n ) capacitor c=2.83987f
cc_676 ( N_out1_XCC_plus N_vout_c_2111_n ) capacitor c=0.780094f
cc_677 ( N_out1_c_1148_p N_vout_c_2111_n ) capacitor c=1.18464f
cc_678 ( N_out1_c_952_n N_vout_c_2112_n ) capacitor c=2.83987f
cc_679 ( N_out1_c_953_n N_vout_c_2112_n ) capacitor c=2.83987f
cc_680 ( N_out1_XCC_plus N_vout_c_2112_n ) capacitor c=0.780094f
cc_681 ( N_out1_c_1152_p N_vout_c_2112_n ) capacitor c=1.18464f
cc_682 ( N_out1_c_953_n N_vout_c_2113_n ) capacitor c=2.83987f
cc_683 ( N_out1_c_954_n N_vout_c_2113_n ) capacitor c=2.83987f
cc_684 ( N_out1_XCC_plus N_vout_c_2113_n ) capacitor c=0.780094f
cc_685 ( N_out1_c_1156_p N_vout_c_2113_n ) capacitor c=1.18464f
cc_686 ( N_out1_c_954_n N_vout_c_2114_n ) capacitor c=2.83987f
cc_687 ( N_out1_c_955_n N_vout_c_2114_n ) capacitor c=2.83987f
cc_688 ( N_out1_XCC_plus N_vout_c_2114_n ) capacitor c=0.780094f
cc_689 ( N_out1_c_1160_p N_vout_c_2114_n ) capacitor c=1.18464f
cc_690 ( N_out1_c_955_n N_vout_c_2115_n ) capacitor c=2.83987f
cc_691 ( N_out1_c_956_n N_vout_c_2115_n ) capacitor c=2.83987f
cc_692 ( N_out1_XCC_plus N_vout_c_2115_n ) capacitor c=0.780094f
cc_693 ( N_out1_c_1164_p N_vout_c_2115_n ) capacitor c=1.18464f
cc_694 ( N_out1_c_956_n N_vout_c_2116_n ) capacitor c=2.83987f
cc_695 ( N_out1_c_957_n N_vout_c_2116_n ) capacitor c=2.83987f
cc_696 ( N_out1_XCC_plus N_vout_c_2116_n ) capacitor c=0.780094f
cc_697 ( N_out1_c_1168_p N_vout_c_2116_n ) capacitor c=1.18464f
cc_698 ( N_out1_c_957_n N_vout_c_2117_n ) capacitor c=2.83987f
cc_699 ( N_out1_c_958_n N_vout_c_2117_n ) capacitor c=2.83987f
cc_700 ( N_out1_XCC_plus N_vout_c_2117_n ) capacitor c=0.780094f
cc_701 ( N_out1_c_1172_p N_vout_c_2117_n ) capacitor c=1.18464f
cc_702 ( N_out1_c_958_n N_vout_c_2118_n ) capacitor c=2.83987f
cc_703 ( N_out1_c_959_n N_vout_c_2118_n ) capacitor c=2.83987f
cc_704 ( N_out1_XCC_plus N_vout_c_2118_n ) capacitor c=0.780353f
cc_705 ( N_out1_c_1176_p N_vout_c_2118_n ) capacitor c=1.18494f
cc_706 ( N_out1_c_959_n N_vout_c_2119_n ) capacitor c=2.83987f
cc_707 ( N_out1_c_960_n N_vout_c_2119_n ) capacitor c=2.83987f
cc_708 ( N_out1_XCC_plus N_vout_c_2119_n ) capacitor c=0.780353f
cc_709 ( N_out1_c_1180_p N_vout_c_2119_n ) capacitor c=1.18494f
cc_710 ( N_out1_c_960_n N_vout_c_2120_n ) capacitor c=2.83987f
cc_711 ( N_out1_c_961_n N_vout_c_2120_n ) capacitor c=2.83987f
cc_712 ( N_out1_XCC_plus N_vout_c_2120_n ) capacitor c=0.780353f
cc_713 ( N_out1_c_1184_p N_vout_c_2120_n ) capacitor c=1.18494f
cc_714 ( N_out1_c_961_n N_vout_c_2121_n ) capacitor c=2.83987f
cc_715 ( N_out1_c_962_n N_vout_c_2121_n ) capacitor c=2.83987f
cc_716 ( N_out1_XCC_plus N_vout_c_2121_n ) capacitor c=0.780353f
cc_717 ( N_out1_c_1188_p N_vout_c_2121_n ) capacitor c=1.18494f
cc_718 ( N_out1_c_962_n N_vout_c_2122_n ) capacitor c=2.83987f
cc_719 ( N_out1_c_963_n N_vout_c_2122_n ) capacitor c=2.83987f
cc_720 ( N_out1_XCC_plus N_vout_c_2122_n ) capacitor c=0.780353f
cc_721 ( N_out1_c_1192_p N_vout_c_2122_n ) capacitor c=1.18494f
cc_722 ( N_out1_c_963_n N_vout_c_2123_n ) capacitor c=2.83987f
cc_723 ( N_out1_c_964_n N_vout_c_2123_n ) capacitor c=2.83987f
cc_724 ( N_out1_XCC_plus N_vout_c_2123_n ) capacitor c=0.780353f
cc_725 ( N_out1_c_1196_p N_vout_c_2123_n ) capacitor c=1.18494f
cc_726 ( N_out1_c_964_n N_vout_c_2124_n ) capacitor c=2.83987f
cc_727 ( N_out1_c_965_n N_vout_c_2124_n ) capacitor c=2.83987f
cc_728 ( N_out1_XCC_plus N_vout_c_2124_n ) capacitor c=0.780353f
cc_729 ( N_out1_c_1200_p N_vout_c_2124_n ) capacitor c=1.18494f
cc_730 ( N_out1_c_965_n N_vout_c_2125_n ) capacitor c=2.83987f
cc_731 ( N_out1_c_966_n N_vout_c_2125_n ) capacitor c=2.83987f
cc_732 ( N_out1_XCC_plus N_vout_c_2125_n ) capacitor c=0.780353f
cc_733 ( N_out1_c_1204_p N_vout_c_2125_n ) capacitor c=1.18494f
cc_734 ( N_out1_c_966_n N_vout_c_2126_n ) capacitor c=2.83987f
cc_735 ( N_out1_c_967_n N_vout_c_2126_n ) capacitor c=2.83987f
cc_736 ( N_out1_XCC_plus N_vout_c_2126_n ) capacitor c=0.780353f
cc_737 ( N_out1_c_1208_p N_vout_c_2126_n ) capacitor c=1.18494f
cc_738 ( N_out1_c_968_n N_vout_c_2127_n ) capacitor c=2.83987f
cc_739 ( N_out1_c_969_n N_vout_c_2127_n ) capacitor c=2.83987f
cc_740 ( N_out1_XCC_plus N_vout_c_2127_n ) capacitor c=0.780353f
cc_741 ( N_out1_c_1212_p N_vout_c_2127_n ) capacitor c=1.18494f
cc_742 ( N_out1_c_969_n N_vout_c_2128_n ) capacitor c=2.83987f
cc_743 ( N_out1_c_970_n N_vout_c_2128_n ) capacitor c=2.83987f
cc_744 ( N_out1_XCC_plus N_vout_c_2128_n ) capacitor c=0.780353f
cc_745 ( N_out1_c_1216_p N_vout_c_2128_n ) capacitor c=1.18494f
cc_746 ( N_out1_c_970_n N_vout_c_2129_n ) capacitor c=2.83987f
cc_747 ( N_out1_c_971_n N_vout_c_2129_n ) capacitor c=2.83987f
cc_748 ( N_out1_XCC_plus N_vout_c_2129_n ) capacitor c=0.780353f
cc_749 ( N_out1_c_1220_p N_vout_c_2129_n ) capacitor c=1.18494f
cc_750 ( N_out1_c_971_n N_vout_c_2130_n ) capacitor c=2.83987f
cc_751 ( N_out1_c_972_n N_vout_c_2130_n ) capacitor c=2.83987f
cc_752 ( N_out1_XCC_plus N_vout_c_2130_n ) capacitor c=0.780353f
cc_753 ( N_out1_c_1224_p N_vout_c_2130_n ) capacitor c=1.18494f
cc_754 ( N_out1_c_972_n N_vout_c_2131_n ) capacitor c=2.83987f
cc_755 ( N_out1_c_973_n N_vout_c_2131_n ) capacitor c=2.83987f
cc_756 ( N_out1_XCC_plus N_vout_c_2131_n ) capacitor c=0.780353f
cc_757 ( N_out1_c_1228_p N_vout_c_2131_n ) capacitor c=1.18494f
cc_758 ( N_out1_c_973_n N_vout_c_2132_n ) capacitor c=2.83987f
cc_759 ( N_out1_c_974_n N_vout_c_2132_n ) capacitor c=2.83987f
cc_760 ( N_out1_XCC_plus N_vout_c_2132_n ) capacitor c=0.780353f
cc_761 ( N_out1_c_1232_p N_vout_c_2132_n ) capacitor c=1.18494f
cc_762 ( N_out1_c_974_n N_vout_c_2133_n ) capacitor c=2.83987f
cc_763 ( N_out1_c_975_n N_vout_c_2133_n ) capacitor c=2.83987f
cc_764 ( N_out1_XCC_plus N_vout_c_2133_n ) capacitor c=0.780353f
cc_765 ( N_out1_c_1236_p N_vout_c_2133_n ) capacitor c=1.18494f
cc_766 ( N_out1_c_975_n N_vout_c_2134_n ) capacitor c=2.83987f
cc_767 ( N_out1_c_976_n N_vout_c_2134_n ) capacitor c=2.83987f
cc_768 ( N_out1_XCC_plus N_vout_c_2134_n ) capacitor c=0.780353f
cc_769 ( N_out1_c_1240_p N_vout_c_2134_n ) capacitor c=1.18494f
cc_770 ( N_out1_c_976_n N_vout_c_2135_n ) capacitor c=2.83987f
cc_771 ( N_out1_XCC_plus N_vout_c_2135_n ) capacitor c=0.78027f
cc_772 ( N_out1_c_1031_n N_vout_c_2135_n ) capacitor c=2.83987f
cc_773 ( N_out1_c_1244_p N_vout_c_2135_n ) capacitor c=1.18494f
cc_774 ( N_out1_c_977_n N_vout_c_2136_n ) capacitor c=2.83987f
cc_775 ( N_out1_XCC_plus N_vout_c_2136_n ) capacitor c=0.780353f
cc_776 ( N_out1_c_1031_n N_vout_c_2136_n ) capacitor c=2.83987f
cc_777 ( N_out1_c_1248_p N_vout_c_2136_n ) capacitor c=1.18494f
cc_778 ( N_out1_c_977_n N_vout_c_2137_n ) capacitor c=2.83987f
cc_779 ( N_out1_c_978_n N_vout_c_2137_n ) capacitor c=2.83987f
cc_780 ( N_out1_XCC_plus N_vout_c_2137_n ) capacitor c=0.780353f
cc_781 ( N_out1_c_1252_p N_vout_c_2137_n ) capacitor c=1.18494f
cc_782 ( N_out1_c_978_n N_vout_c_2138_n ) capacitor c=2.83987f
cc_783 ( N_out1_c_979_n N_vout_c_2138_n ) capacitor c=2.83987f
cc_784 ( N_out1_XCC_plus N_vout_c_2138_n ) capacitor c=0.780353f
cc_785 ( N_out1_c_1256_p N_vout_c_2138_n ) capacitor c=1.18494f
cc_786 ( N_out1_c_979_n N_vout_c_2139_n ) capacitor c=2.83987f
cc_787 ( N_out1_c_980_n N_vout_c_2139_n ) capacitor c=2.83987f
cc_788 ( N_out1_XCC_plus N_vout_c_2139_n ) capacitor c=0.780353f
cc_789 ( N_out1_c_1260_p N_vout_c_2139_n ) capacitor c=1.18494f
cc_790 ( N_out1_c_980_n N_vout_c_2140_n ) capacitor c=2.83987f
cc_791 ( N_out1_c_981_n N_vout_c_2140_n ) capacitor c=2.83987f
cc_792 ( N_out1_XCC_plus N_vout_c_2140_n ) capacitor c=0.780353f
cc_793 ( N_out1_c_1264_p N_vout_c_2140_n ) capacitor c=1.18494f
cc_794 ( N_out1_c_981_n N_vout_c_2141_n ) capacitor c=2.83987f
cc_795 ( N_out1_c_982_n N_vout_c_2141_n ) capacitor c=2.83987f
cc_796 ( N_out1_XCC_plus N_vout_c_2141_n ) capacitor c=0.780353f
cc_797 ( N_out1_c_1268_p N_vout_c_2141_n ) capacitor c=1.18494f
cc_798 ( N_out1_c_982_n N_vout_c_2142_n ) capacitor c=2.83987f
cc_799 ( N_out1_c_983_n N_vout_c_2142_n ) capacitor c=2.83987f
cc_800 ( N_out1_XCC_plus N_vout_c_2142_n ) capacitor c=0.780353f
cc_801 ( N_out1_c_1272_p N_vout_c_2142_n ) capacitor c=1.18494f
cc_802 ( N_out1_c_983_n N_vout_c_2143_n ) capacitor c=2.83987f
cc_803 ( N_out1_c_984_n N_vout_c_2143_n ) capacitor c=2.83987f
cc_804 ( N_out1_XCC_plus N_vout_c_2143_n ) capacitor c=0.780353f
cc_805 ( N_out1_c_1276_p N_vout_c_2143_n ) capacitor c=1.18494f
cc_806 ( N_out1_c_984_n N_vout_c_2144_n ) capacitor c=2.83987f
cc_807 ( N_out1_c_985_n N_vout_c_2144_n ) capacitor c=2.83987f
cc_808 ( N_out1_XCC_plus N_vout_c_2144_n ) capacitor c=0.780353f
cc_809 ( N_out1_c_1280_p N_vout_c_2144_n ) capacitor c=1.18494f
cc_810 ( N_out1_c_985_n N_vout_c_2145_n ) capacitor c=2.83987f
cc_811 ( N_out1_c_986_n N_vout_c_2145_n ) capacitor c=2.83987f
cc_812 ( N_out1_XCC_plus N_vout_c_2145_n ) capacitor c=0.780353f
cc_813 ( N_out1_c_1284_p N_vout_c_2145_n ) capacitor c=1.18494f
cc_814 ( N_out1_c_986_n N_vout_c_2146_n ) capacitor c=2.83987f
cc_815 ( N_out1_c_987_n N_vout_c_2146_n ) capacitor c=2.83987f
cc_816 ( N_out1_XCC_plus N_vout_c_2146_n ) capacitor c=0.780353f
cc_817 ( N_out1_c_1288_p N_vout_c_2146_n ) capacitor c=1.18494f
cc_818 ( N_out1_c_987_n N_vout_c_2147_n ) capacitor c=2.83987f
cc_819 ( N_out1_c_988_n N_vout_c_2147_n ) capacitor c=2.83987f
cc_820 ( N_out1_XCC_plus N_vout_c_2147_n ) capacitor c=0.780353f
cc_821 ( N_out1_c_1292_p N_vout_c_2147_n ) capacitor c=1.18494f
cc_822 ( N_out1_c_988_n N_vout_c_2148_n ) capacitor c=2.83987f
cc_823 ( N_out1_c_989_n N_vout_c_2148_n ) capacitor c=2.83987f
cc_824 ( N_out1_XCC_plus N_vout_c_2148_n ) capacitor c=0.780353f
cc_825 ( N_out1_c_1296_p N_vout_c_2148_n ) capacitor c=1.18494f
cc_826 ( N_out1_c_989_n N_vout_c_2149_n ) capacitor c=2.83987f
cc_827 ( N_out1_c_990_n N_vout_c_2149_n ) capacitor c=2.83987f
cc_828 ( N_out1_XCC_plus N_vout_c_2149_n ) capacitor c=0.780353f
cc_829 ( N_out1_c_1300_p N_vout_c_2149_n ) capacitor c=1.18494f
cc_830 ( N_out1_c_990_n N_vout_c_2150_n ) capacitor c=2.83987f
cc_831 ( N_out1_c_991_n N_vout_c_2150_n ) capacitor c=2.83987f
cc_832 ( N_out1_XCC_plus N_vout_c_2150_n ) capacitor c=0.780353f
cc_833 ( N_out1_c_1304_p N_vout_c_2150_n ) capacitor c=1.18494f
cc_834 ( N_out1_c_991_n N_vout_c_2151_n ) capacitor c=2.83987f
cc_835 ( N_out1_c_992_n N_vout_c_2151_n ) capacitor c=2.83987f
cc_836 ( N_out1_XCC_plus N_vout_c_2151_n ) capacitor c=0.780353f
cc_837 ( N_out1_c_1308_p N_vout_c_2151_n ) capacitor c=1.18494f
cc_838 ( N_out1_c_992_n N_vout_c_2152_n ) capacitor c=2.83987f
cc_839 ( N_out1_c_993_n N_vout_c_2152_n ) capacitor c=2.83987f
cc_840 ( N_out1_XCC_plus N_vout_c_2152_n ) capacitor c=0.780353f
cc_841 ( N_out1_c_1312_p N_vout_c_2152_n ) capacitor c=1.18494f
cc_842 ( N_out1_c_993_n N_vout_c_2153_n ) capacitor c=2.83987f
cc_843 ( N_out1_c_994_n N_vout_c_2153_n ) capacitor c=2.83987f
cc_844 ( N_out1_XCC_plus N_vout_c_2153_n ) capacitor c=0.780353f
cc_845 ( N_out1_c_1316_p N_vout_c_2153_n ) capacitor c=1.18494f
cc_846 ( N_out1_c_994_n N_vout_c_2154_n ) capacitor c=2.83987f
cc_847 ( N_out1_c_995_n N_vout_c_2154_n ) capacitor c=2.83987f
cc_848 ( N_out1_XCC_plus N_vout_c_2154_n ) capacitor c=0.780353f
cc_849 ( N_out1_c_1320_p N_vout_c_2154_n ) capacitor c=1.18494f
cc_850 ( N_out1_c_995_n N_vout_c_2155_n ) capacitor c=2.83987f
cc_851 ( N_out1_c_996_n N_vout_c_2155_n ) capacitor c=2.83987f
cc_852 ( N_out1_XCC_plus N_vout_c_2155_n ) capacitor c=0.780353f
cc_853 ( N_out1_c_1324_p N_vout_c_2155_n ) capacitor c=1.18494f
cc_854 ( N_out1_c_996_n N_vout_c_2156_n ) capacitor c=2.83987f
cc_855 ( N_out1_c_997_n N_vout_c_2156_n ) capacitor c=2.83987f
cc_856 ( N_out1_XCC_plus N_vout_c_2156_n ) capacitor c=0.780353f
cc_857 ( N_out1_c_1328_p N_vout_c_2156_n ) capacitor c=1.18494f
cc_858 ( N_out1_c_997_n N_vout_c_2157_n ) capacitor c=2.83987f
cc_859 ( N_out1_c_998_n N_vout_c_2157_n ) capacitor c=2.83987f
cc_860 ( N_out1_XCC_plus N_vout_c_2157_n ) capacitor c=0.780353f
cc_861 ( N_out1_c_1332_p N_vout_c_2157_n ) capacitor c=1.18494f
cc_862 ( N_out1_c_998_n N_vout_c_2158_n ) capacitor c=2.83987f
cc_863 ( N_out1_c_999_n N_vout_c_2158_n ) capacitor c=2.83987f
cc_864 ( N_out1_XCC_plus N_vout_c_2158_n ) capacitor c=0.780353f
cc_865 ( N_out1_c_1336_p N_vout_c_2158_n ) capacitor c=1.18494f
cc_866 ( N_out1_c_999_n N_vout_c_2159_n ) capacitor c=2.83987f
cc_867 ( N_out1_c_1000_n N_vout_c_2159_n ) capacitor c=2.83987f
cc_868 ( N_out1_XCC_plus N_vout_c_2159_n ) capacitor c=0.780353f
cc_869 ( N_out1_c_1340_p N_vout_c_2159_n ) capacitor c=1.18494f
cc_870 ( N_out1_c_1000_n N_vout_c_2160_n ) capacitor c=2.83987f
cc_871 ( N_out1_c_1001_n N_vout_c_2160_n ) capacitor c=2.83987f
cc_872 ( N_out1_XCC_plus N_vout_c_2160_n ) capacitor c=0.780353f
cc_873 ( N_out1_c_1344_p N_vout_c_2160_n ) capacitor c=1.18494f
cc_874 ( N_out1_c_1001_n N_vout_c_2161_n ) capacitor c=2.83987f
cc_875 ( N_out1_c_1002_n N_vout_c_2161_n ) capacitor c=2.83987f
cc_876 ( N_out1_XCC_plus N_vout_c_2161_n ) capacitor c=0.780353f
cc_877 ( N_out1_c_1348_p N_vout_c_2161_n ) capacitor c=1.18494f
cc_878 ( N_out1_c_1002_n N_vout_c_2162_n ) capacitor c=2.83987f
cc_879 ( N_out1_c_1003_n N_vout_c_2162_n ) capacitor c=2.83987f
cc_880 ( N_out1_XCC_plus N_vout_c_2162_n ) capacitor c=0.780353f
cc_881 ( N_out1_c_1352_p N_vout_c_2162_n ) capacitor c=1.18494f
cc_882 ( N_out1_c_1003_n N_vout_c_2163_n ) capacitor c=2.83987f
cc_883 ( N_out1_c_1004_n N_vout_c_2163_n ) capacitor c=2.83987f
cc_884 ( N_out1_XCC_plus N_vout_c_2163_n ) capacitor c=0.780353f
cc_885 ( N_out1_c_1356_p N_vout_c_2163_n ) capacitor c=1.18494f
cc_886 ( N_out1_c_1004_n N_vout_c_2164_n ) capacitor c=2.83987f
cc_887 ( N_out1_c_1005_n N_vout_c_2164_n ) capacitor c=2.83987f
cc_888 ( N_out1_XCC_plus N_vout_c_2164_n ) capacitor c=0.780353f
cc_889 ( N_out1_c_1360_p N_vout_c_2164_n ) capacitor c=1.18494f
cc_890 ( N_out1_c_1005_n N_vout_c_2165_n ) capacitor c=2.83987f
cc_891 ( N_out1_c_1006_n N_vout_c_2165_n ) capacitor c=2.83987f
cc_892 ( N_out1_XCC_plus N_vout_c_2165_n ) capacitor c=0.780353f
cc_893 ( N_out1_c_1364_p N_vout_c_2165_n ) capacitor c=1.18494f
cc_894 ( N_out1_c_1006_n N_vout_c_2166_n ) capacitor c=2.83987f
cc_895 ( N_out1_c_1007_n N_vout_c_2166_n ) capacitor c=2.83987f
cc_896 ( N_out1_XCC_plus N_vout_c_2166_n ) capacitor c=0.780353f
cc_897 ( N_out1_c_1368_p N_vout_c_2166_n ) capacitor c=1.18494f
cc_898 ( N_out1_c_1007_n N_vout_c_2167_n ) capacitor c=2.83987f
cc_899 ( N_out1_c_1008_n N_vout_c_2167_n ) capacitor c=2.83987f
cc_900 ( N_out1_XCC_plus N_vout_c_2167_n ) capacitor c=0.780353f
cc_901 ( N_out1_c_1372_p N_vout_c_2167_n ) capacitor c=1.18494f
cc_902 ( N_out1_c_1008_n N_vout_c_2168_n ) capacitor c=2.83987f
cc_903 ( N_out1_c_1009_n N_vout_c_2168_n ) capacitor c=2.83987f
cc_904 ( N_out1_XCC_plus N_vout_c_2168_n ) capacitor c=0.780353f
cc_905 ( N_out1_c_1376_p N_vout_c_2168_n ) capacitor c=1.18494f
cc_906 ( N_out1_c_1009_n N_vout_c_2169_n ) capacitor c=2.83987f
cc_907 ( N_out1_c_1010_n N_vout_c_2169_n ) capacitor c=2.83987f
cc_908 ( N_out1_XCC_plus N_vout_c_2169_n ) capacitor c=0.780353f
cc_909 ( N_out1_c_1380_p N_vout_c_2169_n ) capacitor c=1.18494f
cc_910 ( N_out1_c_1010_n N_vout_c_2170_n ) capacitor c=2.83987f
cc_911 ( N_out1_c_1011_n N_vout_c_2170_n ) capacitor c=2.83987f
cc_912 ( N_out1_XCC_plus N_vout_c_2170_n ) capacitor c=0.780353f
cc_913 ( N_out1_c_1384_p N_vout_c_2170_n ) capacitor c=1.18494f
cc_914 ( N_out1_c_1011_n N_vout_c_2171_n ) capacitor c=2.83987f
cc_915 ( N_out1_XCC_plus N_vout_c_2171_n ) capacitor c=1.29596f
cc_916 ( N_out1_c_1032_n N_vout_c_2171_n ) capacitor c=1.51835f
cc_917 ( N_out1_c_946_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_918 ( N_out1_c_947_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_919 ( N_out1_c_948_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_920 ( N_out1_c_949_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_921 ( N_out1_c_950_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_922 ( N_out1_c_951_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_923 ( N_out1_c_952_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_924 ( N_out1_c_953_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_925 ( N_out1_c_954_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_926 ( N_out1_c_955_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_927 ( N_out1_c_956_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_928 ( N_out1_c_957_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_929 ( N_out1_c_958_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_930 ( N_out1_c_959_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_931 ( N_out1_c_960_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_932 ( N_out1_c_961_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_933 ( N_out1_c_962_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_934 ( N_out1_c_963_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_935 ( N_out1_c_964_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_936 ( N_out1_c_965_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_937 ( N_out1_c_966_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_938 ( N_out1_c_967_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_939 ( N_out1_c_968_n N_vout_XCC_minus ) capacitor c=0.77978f
cc_940 ( N_out1_c_969_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_941 ( N_out1_c_970_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_942 ( N_out1_c_971_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_943 ( N_out1_c_972_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_944 ( N_out1_c_973_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_945 ( N_out1_c_974_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_946 ( N_out1_c_975_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_947 ( N_out1_c_976_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_948 ( N_out1_c_977_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_949 ( N_out1_c_978_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_950 ( N_out1_c_979_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_951 ( N_out1_c_980_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_952 ( N_out1_c_981_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_953 ( N_out1_c_982_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_954 ( N_out1_c_983_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_955 ( N_out1_c_984_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_956 ( N_out1_c_985_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_957 ( N_out1_c_986_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_958 ( N_out1_c_987_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_959 ( N_out1_c_988_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_960 ( N_out1_c_989_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_961 ( N_out1_c_990_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_962 ( N_out1_c_991_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_963 ( N_out1_c_992_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_964 ( N_out1_c_993_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_965 ( N_out1_c_994_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_966 ( N_out1_c_995_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_967 ( N_out1_c_996_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_968 ( N_out1_c_997_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_969 ( N_out1_c_998_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_970 ( N_out1_c_999_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_971 ( N_out1_c_1000_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_972 ( N_out1_c_1001_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_973 ( N_out1_c_1002_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_974 ( N_out1_c_1003_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_975 ( N_out1_c_1004_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_976 ( N_out1_c_1005_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_977 ( N_out1_c_1006_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_978 ( N_out1_c_1007_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_979 ( N_out1_c_1008_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_980 ( N_out1_c_1009_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_981 ( N_out1_c_1010_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_982 ( N_out1_c_1011_n N_vout_XCC_minus ) capacitor c=0.780353f
cc_983 ( N_out1_XCC_plus N_vout_XCC_minus ) capacitor c=405.177f
cc_984 ( N_out1_c_1455_p N_vout_XCC_minus ) capacitor c=0.00124431f
cc_985 ( N_out1_c_1031_n N_vout_XCC_minus ) capacitor c=0.780095f
cc_986 ( N_out1_MP3_g N_vout_c_2174_n ) capacitor c=0.444694f
cc_987 ( N_out1_c_1022_n N_vout_c_2211_n ) capacitor c=0.0196783f
cc_988 ( N_out1_c_1027_n N_vout_c_2211_n ) capacitor c=0.249676f
cc_989 ( N_out1_c_1103_n N_vout_c_2211_n ) capacitor c=6.19889e-19
cc_990 ( N_out1_MP3_g N_vout_c_2211_n ) capacitor c=0.530625f
cc_991 ( N_out1_c_946_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_992 ( N_out1_c_947_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_993 ( N_out1_c_948_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_994 ( N_out1_c_949_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_995 ( N_out1_c_950_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_996 ( N_out1_c_951_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_997 ( N_out1_c_952_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_998 ( N_out1_c_953_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_999 ( N_out1_c_954_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1000 ( N_out1_c_955_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1001 ( N_out1_c_956_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1002 ( N_out1_c_957_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1003 ( N_out1_c_958_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1004 ( N_out1_c_959_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1005 ( N_out1_c_960_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1006 ( N_out1_c_961_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1007 ( N_out1_c_962_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1008 ( N_out1_c_963_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1009 ( N_out1_c_964_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1010 ( N_out1_c_965_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1011 ( N_out1_c_966_n N_vout_c_2175_n ) capacitor c=5.89597e-19
cc_1012 ( N_out1_XCC_plus N_vout_c_2175_n ) capacitor c=0.0314441f
cc_1013 ( N_out1_MP3_g N_vout_c_2217_n ) capacitor c=0.00246511f
cc_1014 ( N_out1_c_1485_p N_vout_c_2186_n ) capacitor c=0.02162f
cc_1015 ( N_out1_c_1486_p N_vout_c_2187_n ) capacitor c=2.14974e-19
cc_1016 ( N_out1_c_1487_p N_vout_c_2187_n ) capacitor c=0.00159019f
cc_1017 ( N_out1_c_1488_p N_vout_c_2187_n ) capacitor c=0.02162f
cc_1018 ( N_out1_c_946_n N_vout_c_2188_n ) capacitor c=0.0611827f
cc_1019 ( N_out1_XCC_plus N_vout_c_2188_n ) capacitor c=0.462399f
cc_1020 ( N_out1_c_1124_p N_vout_c_2188_n ) capacitor c=0.50226f
cc_1021 ( N_out1_c_968_n N_vout_c_2195_n ) capacitor c=0.00306143f
cc_1022 ( N_out1_MP3_g N_vout_c_2222_n ) capacitor c=0.00248836f
cc_1023 ( N_out1_c_946_n N_vout_c_2616_n ) capacitor c=1.18494f
cc_1024 ( N_out1_c_1124_p N_vout_c_2616_n ) capacitor c=2.83987f
cc_1025 ( N_out1_c_1128_p N_vout_c_2616_n ) capacitor c=2.83987f
cc_1026 ( N_out1_c_1488_p N_vout_c_2616_n ) capacitor c=0.727026f
cc_1027 ( N_out1_c_947_n N_vout_c_2620_n ) capacitor c=1.18494f
cc_1028 ( N_out1_c_1128_p N_vout_c_2620_n ) capacitor c=2.83987f
cc_1029 ( N_out1_c_1132_p N_vout_c_2620_n ) capacitor c=2.83987f
cc_1030 ( N_out1_c_1501_p N_vout_c_2620_n ) capacitor c=0.727026f
cc_1031 ( N_out1_c_948_n N_vout_c_2624_n ) capacitor c=1.18494f
cc_1032 ( N_out1_c_1132_p N_vout_c_2624_n ) capacitor c=2.83987f
cc_1033 ( N_out1_c_1136_p N_vout_c_2624_n ) capacitor c=2.83987f
cc_1034 ( N_out1_c_1505_p N_vout_c_2624_n ) capacitor c=0.727026f
cc_1035 ( N_out1_c_949_n N_vout_c_2628_n ) capacitor c=1.18494f
cc_1036 ( N_out1_c_1136_p N_vout_c_2628_n ) capacitor c=2.83987f
cc_1037 ( N_out1_c_1140_p N_vout_c_2628_n ) capacitor c=2.83987f
cc_1038 ( N_out1_c_1509_p N_vout_c_2628_n ) capacitor c=0.727026f
cc_1039 ( N_out1_c_950_n N_vout_c_2632_n ) capacitor c=1.18494f
cc_1040 ( N_out1_c_1140_p N_vout_c_2632_n ) capacitor c=2.83987f
cc_1041 ( N_out1_c_1144_p N_vout_c_2632_n ) capacitor c=2.83987f
cc_1042 ( N_out1_c_1513_p N_vout_c_2632_n ) capacitor c=0.727026f
cc_1043 ( N_out1_c_951_n N_vout_c_2636_n ) capacitor c=1.18494f
cc_1044 ( N_out1_c_1144_p N_vout_c_2636_n ) capacitor c=2.83987f
cc_1045 ( N_out1_c_1148_p N_vout_c_2636_n ) capacitor c=2.83987f
cc_1046 ( N_out1_c_1517_p N_vout_c_2636_n ) capacitor c=0.727026f
cc_1047 ( N_out1_c_952_n N_vout_c_2640_n ) capacitor c=1.18494f
cc_1048 ( N_out1_c_1148_p N_vout_c_2640_n ) capacitor c=2.83987f
cc_1049 ( N_out1_c_1152_p N_vout_c_2640_n ) capacitor c=2.83987f
cc_1050 ( N_out1_c_1521_p N_vout_c_2640_n ) capacitor c=0.727026f
cc_1051 ( N_out1_c_953_n N_vout_c_2644_n ) capacitor c=1.18494f
cc_1052 ( N_out1_c_1152_p N_vout_c_2644_n ) capacitor c=2.83987f
cc_1053 ( N_out1_c_1156_p N_vout_c_2644_n ) capacitor c=2.83987f
cc_1054 ( N_out1_c_1525_p N_vout_c_2644_n ) capacitor c=0.727026f
cc_1055 ( N_out1_c_954_n N_vout_c_2648_n ) capacitor c=1.18494f
cc_1056 ( N_out1_c_1156_p N_vout_c_2648_n ) capacitor c=2.83987f
cc_1057 ( N_out1_c_1160_p N_vout_c_2648_n ) capacitor c=2.83987f
cc_1058 ( N_out1_c_1529_p N_vout_c_2648_n ) capacitor c=0.727026f
cc_1059 ( N_out1_c_955_n N_vout_c_2652_n ) capacitor c=1.18494f
cc_1060 ( N_out1_c_1160_p N_vout_c_2652_n ) capacitor c=2.83987f
cc_1061 ( N_out1_c_1164_p N_vout_c_2652_n ) capacitor c=2.83987f
cc_1062 ( N_out1_c_1533_p N_vout_c_2652_n ) capacitor c=0.727026f
cc_1063 ( N_out1_c_956_n N_vout_c_2656_n ) capacitor c=1.18494f
cc_1064 ( N_out1_c_1164_p N_vout_c_2656_n ) capacitor c=2.83987f
cc_1065 ( N_out1_c_1168_p N_vout_c_2656_n ) capacitor c=2.83987f
cc_1066 ( N_out1_c_1537_p N_vout_c_2656_n ) capacitor c=0.727026f
cc_1067 ( N_out1_c_957_n N_vout_c_2660_n ) capacitor c=1.18494f
cc_1068 ( N_out1_c_1168_p N_vout_c_2660_n ) capacitor c=2.83987f
cc_1069 ( N_out1_c_1172_p N_vout_c_2660_n ) capacitor c=2.83987f
cc_1070 ( N_out1_c_1541_p N_vout_c_2660_n ) capacitor c=0.727026f
cc_1071 ( N_out1_c_958_n N_vout_c_2664_n ) capacitor c=1.18494f
cc_1072 ( N_out1_c_1172_p N_vout_c_2664_n ) capacitor c=2.83987f
cc_1073 ( N_out1_c_1176_p N_vout_c_2664_n ) capacitor c=2.83987f
cc_1074 ( N_out1_c_1545_p N_vout_c_2664_n ) capacitor c=0.727026f
cc_1075 ( N_out1_c_959_n N_vout_c_2668_n ) capacitor c=1.18494f
cc_1076 ( N_out1_c_1176_p N_vout_c_2668_n ) capacitor c=2.83987f
cc_1077 ( N_out1_c_1180_p N_vout_c_2668_n ) capacitor c=2.83987f
cc_1078 ( N_out1_c_1549_p N_vout_c_2668_n ) capacitor c=0.727026f
cc_1079 ( N_out1_c_960_n N_vout_c_2672_n ) capacitor c=1.18494f
cc_1080 ( N_out1_c_1180_p N_vout_c_2672_n ) capacitor c=2.83987f
cc_1081 ( N_out1_c_1184_p N_vout_c_2672_n ) capacitor c=2.83987f
cc_1082 ( N_out1_c_1553_p N_vout_c_2672_n ) capacitor c=0.727026f
cc_1083 ( N_out1_c_961_n N_vout_c_2676_n ) capacitor c=1.18494f
cc_1084 ( N_out1_c_1184_p N_vout_c_2676_n ) capacitor c=2.83987f
cc_1085 ( N_out1_c_1188_p N_vout_c_2676_n ) capacitor c=2.83987f
cc_1086 ( N_out1_c_1557_p N_vout_c_2676_n ) capacitor c=0.727026f
cc_1087 ( N_out1_c_962_n N_vout_c_2680_n ) capacitor c=1.18494f
cc_1088 ( N_out1_c_1188_p N_vout_c_2680_n ) capacitor c=2.83987f
cc_1089 ( N_out1_c_1192_p N_vout_c_2680_n ) capacitor c=2.83987f
cc_1090 ( N_out1_c_1561_p N_vout_c_2680_n ) capacitor c=0.727026f
cc_1091 ( N_out1_c_963_n N_vout_c_2684_n ) capacitor c=1.18494f
cc_1092 ( N_out1_c_1192_p N_vout_c_2684_n ) capacitor c=2.83987f
cc_1093 ( N_out1_c_1196_p N_vout_c_2684_n ) capacitor c=2.83987f
cc_1094 ( N_out1_c_1565_p N_vout_c_2684_n ) capacitor c=0.727026f
cc_1095 ( N_out1_c_964_n N_vout_c_2688_n ) capacitor c=1.18494f
cc_1096 ( N_out1_c_1196_p N_vout_c_2688_n ) capacitor c=2.83987f
cc_1097 ( N_out1_c_1200_p N_vout_c_2688_n ) capacitor c=2.83987f
cc_1098 ( N_out1_c_1569_p N_vout_c_2688_n ) capacitor c=0.727026f
cc_1099 ( N_out1_c_965_n N_vout_c_2692_n ) capacitor c=1.18494f
cc_1100 ( N_out1_c_1200_p N_vout_c_2692_n ) capacitor c=2.83987f
cc_1101 ( N_out1_c_1204_p N_vout_c_2692_n ) capacitor c=2.83987f
cc_1102 ( N_out1_c_1573_p N_vout_c_2692_n ) capacitor c=0.727026f
cc_1103 ( N_out1_c_966_n N_vout_c_2696_n ) capacitor c=1.18494f
cc_1104 ( N_out1_c_1204_p N_vout_c_2696_n ) capacitor c=2.83987f
cc_1105 ( N_out1_c_1208_p N_vout_c_2696_n ) capacitor c=2.83987f
cc_1106 ( N_out1_c_1577_p N_vout_c_2696_n ) capacitor c=0.727026f
cc_1107 ( N_out1_c_967_n N_vout_c_2700_n ) capacitor c=1.18494f
cc_1108 ( N_out1_c_1208_p N_vout_c_2700_n ) capacitor c=2.83987f
cc_1109 ( N_out1_c_1121_p N_vout_c_2700_n ) capacitor c=2.83987f
cc_1110 ( N_out1_c_1581_p N_vout_c_2700_n ) capacitor c=0.727026f
cc_1111 ( N_out1_c_968_n N_vout_c_2704_n ) capacitor c=1.18437f
cc_1112 ( N_out1_c_1121_p N_vout_c_2704_n ) capacitor c=2.83987f
cc_1113 ( N_out1_c_1212_p N_vout_c_2704_n ) capacitor c=2.83987f
cc_1114 ( N_out1_c_1585_p N_vout_c_2704_n ) capacitor c=0.72702f
cc_1115 ( N_out1_c_969_n N_vout_c_2708_n ) capacitor c=1.18494f
cc_1116 ( N_out1_c_1212_p N_vout_c_2708_n ) capacitor c=2.83987f
cc_1117 ( N_out1_c_1216_p N_vout_c_2708_n ) capacitor c=2.83987f
cc_1118 ( N_out1_c_1589_p N_vout_c_2708_n ) capacitor c=0.727026f
cc_1119 ( N_out1_c_970_n N_vout_c_2712_n ) capacitor c=1.18494f
cc_1120 ( N_out1_c_1216_p N_vout_c_2712_n ) capacitor c=2.83987f
cc_1121 ( N_out1_c_1220_p N_vout_c_2712_n ) capacitor c=2.83987f
cc_1122 ( N_out1_c_1593_p N_vout_c_2712_n ) capacitor c=0.727026f
cc_1123 ( N_out1_c_971_n N_vout_c_2716_n ) capacitor c=1.18494f
cc_1124 ( N_out1_c_1220_p N_vout_c_2716_n ) capacitor c=2.83987f
cc_1125 ( N_out1_c_1224_p N_vout_c_2716_n ) capacitor c=2.83987f
cc_1126 ( N_out1_c_1597_p N_vout_c_2716_n ) capacitor c=0.727026f
cc_1127 ( N_out1_c_972_n N_vout_c_2720_n ) capacitor c=1.18494f
cc_1128 ( N_out1_c_1224_p N_vout_c_2720_n ) capacitor c=2.83987f
cc_1129 ( N_out1_c_1228_p N_vout_c_2720_n ) capacitor c=2.83987f
cc_1130 ( N_out1_c_1601_p N_vout_c_2720_n ) capacitor c=0.727026f
cc_1131 ( N_out1_c_973_n N_vout_c_2724_n ) capacitor c=1.18494f
cc_1132 ( N_out1_c_1228_p N_vout_c_2724_n ) capacitor c=2.83987f
cc_1133 ( N_out1_c_1232_p N_vout_c_2724_n ) capacitor c=2.83987f
cc_1134 ( N_out1_c_1605_p N_vout_c_2724_n ) capacitor c=0.727026f
cc_1135 ( N_out1_c_974_n N_vout_c_2728_n ) capacitor c=1.18494f
cc_1136 ( N_out1_c_1232_p N_vout_c_2728_n ) capacitor c=2.83987f
cc_1137 ( N_out1_c_1236_p N_vout_c_2728_n ) capacitor c=2.83987f
cc_1138 ( N_out1_c_1609_p N_vout_c_2728_n ) capacitor c=0.727026f
cc_1139 ( N_out1_c_975_n N_vout_c_2732_n ) capacitor c=1.18494f
cc_1140 ( N_out1_c_1236_p N_vout_c_2732_n ) capacitor c=2.83987f
cc_1141 ( N_out1_c_1240_p N_vout_c_2732_n ) capacitor c=2.83987f
cc_1142 ( N_out1_c_1613_p N_vout_c_2732_n ) capacitor c=0.727026f
cc_1143 ( N_out1_c_976_n N_vout_c_2736_n ) capacitor c=1.18494f
cc_1144 ( N_out1_c_1240_p N_vout_c_2736_n ) capacitor c=2.83987f
cc_1145 ( N_out1_c_1244_p N_vout_c_2736_n ) capacitor c=2.83987f
cc_1146 ( N_out1_c_1617_p N_vout_c_2736_n ) capacitor c=0.727026f
cc_1147 ( N_out1_c_1031_n N_vout_c_2740_n ) capacitor c=1.18483f
cc_1148 ( N_out1_c_1244_p N_vout_c_2740_n ) capacitor c=2.83987f
cc_1149 ( N_out1_c_1248_p N_vout_c_2740_n ) capacitor c=2.83987f
cc_1150 ( N_out1_c_1621_p N_vout_c_2740_n ) capacitor c=0.727087f
cc_1151 ( N_out1_c_977_n N_vout_c_2744_n ) capacitor c=1.18494f
cc_1152 ( N_out1_c_1248_p N_vout_c_2744_n ) capacitor c=2.83987f
cc_1153 ( N_out1_c_1252_p N_vout_c_2744_n ) capacitor c=2.83987f
cc_1154 ( N_out1_c_1625_p N_vout_c_2744_n ) capacitor c=0.727026f
cc_1155 ( N_out1_c_978_n N_vout_c_2748_n ) capacitor c=1.18494f
cc_1156 ( N_out1_c_1252_p N_vout_c_2748_n ) capacitor c=2.83987f
cc_1157 ( N_out1_c_1256_p N_vout_c_2748_n ) capacitor c=2.83987f
cc_1158 ( N_out1_c_1629_p N_vout_c_2748_n ) capacitor c=0.727026f
cc_1159 ( N_out1_c_979_n N_vout_c_2752_n ) capacitor c=1.18494f
cc_1160 ( N_out1_c_1256_p N_vout_c_2752_n ) capacitor c=2.83987f
cc_1161 ( N_out1_c_1260_p N_vout_c_2752_n ) capacitor c=2.83987f
cc_1162 ( N_out1_c_1633_p N_vout_c_2752_n ) capacitor c=0.727026f
cc_1163 ( N_out1_c_980_n N_vout_c_2756_n ) capacitor c=1.18494f
cc_1164 ( N_out1_c_1260_p N_vout_c_2756_n ) capacitor c=2.83987f
cc_1165 ( N_out1_c_1264_p N_vout_c_2756_n ) capacitor c=2.83987f
cc_1166 ( N_out1_c_1637_p N_vout_c_2756_n ) capacitor c=0.727026f
cc_1167 ( N_out1_c_981_n N_vout_c_2760_n ) capacitor c=1.18494f
cc_1168 ( N_out1_c_1264_p N_vout_c_2760_n ) capacitor c=2.83987f
cc_1169 ( N_out1_c_1268_p N_vout_c_2760_n ) capacitor c=2.83987f
cc_1170 ( N_out1_c_1641_p N_vout_c_2760_n ) capacitor c=0.727026f
cc_1171 ( N_out1_c_982_n N_vout_c_2764_n ) capacitor c=1.18494f
cc_1172 ( N_out1_c_1268_p N_vout_c_2764_n ) capacitor c=2.83987f
cc_1173 ( N_out1_c_1272_p N_vout_c_2764_n ) capacitor c=2.83987f
cc_1174 ( N_out1_c_1645_p N_vout_c_2764_n ) capacitor c=0.727026f
cc_1175 ( N_out1_c_983_n N_vout_c_2768_n ) capacitor c=1.18494f
cc_1176 ( N_out1_c_1272_p N_vout_c_2768_n ) capacitor c=2.83987f
cc_1177 ( N_out1_c_1276_p N_vout_c_2768_n ) capacitor c=2.83987f
cc_1178 ( N_out1_c_1649_p N_vout_c_2768_n ) capacitor c=0.727026f
cc_1179 ( N_out1_c_984_n N_vout_c_2772_n ) capacitor c=1.18494f
cc_1180 ( N_out1_c_1276_p N_vout_c_2772_n ) capacitor c=2.83987f
cc_1181 ( N_out1_c_1280_p N_vout_c_2772_n ) capacitor c=2.83987f
cc_1182 ( N_out1_c_1653_p N_vout_c_2772_n ) capacitor c=0.727026f
cc_1183 ( N_out1_c_985_n N_vout_c_2776_n ) capacitor c=1.18494f
cc_1184 ( N_out1_c_1280_p N_vout_c_2776_n ) capacitor c=2.83987f
cc_1185 ( N_out1_c_1284_p N_vout_c_2776_n ) capacitor c=2.83987f
cc_1186 ( N_out1_c_1657_p N_vout_c_2776_n ) capacitor c=0.727026f
cc_1187 ( N_out1_c_986_n N_vout_c_2780_n ) capacitor c=1.18494f
cc_1188 ( N_out1_c_1284_p N_vout_c_2780_n ) capacitor c=2.83987f
cc_1189 ( N_out1_c_1288_p N_vout_c_2780_n ) capacitor c=2.83987f
cc_1190 ( N_out1_c_1661_p N_vout_c_2780_n ) capacitor c=0.727026f
cc_1191 ( N_out1_c_987_n N_vout_c_2784_n ) capacitor c=1.18494f
cc_1192 ( N_out1_c_1288_p N_vout_c_2784_n ) capacitor c=2.83987f
cc_1193 ( N_out1_c_1292_p N_vout_c_2784_n ) capacitor c=2.83987f
cc_1194 ( N_out1_c_1665_p N_vout_c_2784_n ) capacitor c=0.727026f
cc_1195 ( N_out1_c_988_n N_vout_c_2788_n ) capacitor c=1.18494f
cc_1196 ( N_out1_c_1292_p N_vout_c_2788_n ) capacitor c=2.83987f
cc_1197 ( N_out1_c_1296_p N_vout_c_2788_n ) capacitor c=2.83987f
cc_1198 ( N_out1_c_1669_p N_vout_c_2788_n ) capacitor c=0.727026f
cc_1199 ( N_out1_c_989_n N_vout_c_2792_n ) capacitor c=1.18494f
cc_1200 ( N_out1_c_1296_p N_vout_c_2792_n ) capacitor c=2.83987f
cc_1201 ( N_out1_c_1300_p N_vout_c_2792_n ) capacitor c=2.83987f
cc_1202 ( N_out1_c_1673_p N_vout_c_2792_n ) capacitor c=0.727026f
cc_1203 ( N_out1_c_990_n N_vout_c_2796_n ) capacitor c=1.18494f
cc_1204 ( N_out1_c_1300_p N_vout_c_2796_n ) capacitor c=2.83987f
cc_1205 ( N_out1_c_1304_p N_vout_c_2796_n ) capacitor c=2.83987f
cc_1206 ( N_out1_c_1677_p N_vout_c_2796_n ) capacitor c=0.727026f
cc_1207 ( N_out1_c_991_n N_vout_c_2800_n ) capacitor c=1.18494f
cc_1208 ( N_out1_c_1304_p N_vout_c_2800_n ) capacitor c=2.83987f
cc_1209 ( N_out1_c_1308_p N_vout_c_2800_n ) capacitor c=2.83987f
cc_1210 ( N_out1_c_1681_p N_vout_c_2800_n ) capacitor c=0.727026f
cc_1211 ( N_out1_c_992_n N_vout_c_2804_n ) capacitor c=1.18494f
cc_1212 ( N_out1_c_1308_p N_vout_c_2804_n ) capacitor c=2.83987f
cc_1213 ( N_out1_c_1312_p N_vout_c_2804_n ) capacitor c=2.83987f
cc_1214 ( N_out1_c_1685_p N_vout_c_2804_n ) capacitor c=0.727026f
cc_1215 ( N_out1_c_993_n N_vout_c_2808_n ) capacitor c=1.18494f
cc_1216 ( N_out1_c_1312_p N_vout_c_2808_n ) capacitor c=2.83987f
cc_1217 ( N_out1_c_1316_p N_vout_c_2808_n ) capacitor c=2.83987f
cc_1218 ( N_out1_c_1689_p N_vout_c_2808_n ) capacitor c=0.727026f
cc_1219 ( N_out1_c_994_n N_vout_c_2812_n ) capacitor c=1.18494f
cc_1220 ( N_out1_c_1316_p N_vout_c_2812_n ) capacitor c=2.83987f
cc_1221 ( N_out1_c_1320_p N_vout_c_2812_n ) capacitor c=2.83987f
cc_1222 ( N_out1_c_1693_p N_vout_c_2812_n ) capacitor c=0.727026f
cc_1223 ( N_out1_c_995_n N_vout_c_2816_n ) capacitor c=1.18494f
cc_1224 ( N_out1_c_1320_p N_vout_c_2816_n ) capacitor c=2.83987f
cc_1225 ( N_out1_c_1324_p N_vout_c_2816_n ) capacitor c=2.83987f
cc_1226 ( N_out1_c_1697_p N_vout_c_2816_n ) capacitor c=0.727026f
cc_1227 ( N_out1_c_996_n N_vout_c_2820_n ) capacitor c=1.18494f
cc_1228 ( N_out1_c_1324_p N_vout_c_2820_n ) capacitor c=2.83987f
cc_1229 ( N_out1_c_1328_p N_vout_c_2820_n ) capacitor c=2.83987f
cc_1230 ( N_out1_c_1701_p N_vout_c_2820_n ) capacitor c=0.727026f
cc_1231 ( N_out1_c_997_n N_vout_c_2824_n ) capacitor c=1.18494f
cc_1232 ( N_out1_c_1328_p N_vout_c_2824_n ) capacitor c=2.83987f
cc_1233 ( N_out1_c_1332_p N_vout_c_2824_n ) capacitor c=2.83987f
cc_1234 ( N_out1_c_1705_p N_vout_c_2824_n ) capacitor c=0.727026f
cc_1235 ( N_out1_c_998_n N_vout_c_2828_n ) capacitor c=1.18494f
cc_1236 ( N_out1_c_1332_p N_vout_c_2828_n ) capacitor c=2.83987f
cc_1237 ( N_out1_c_1336_p N_vout_c_2828_n ) capacitor c=2.83987f
cc_1238 ( N_out1_c_1709_p N_vout_c_2828_n ) capacitor c=0.727026f
cc_1239 ( N_out1_c_999_n N_vout_c_2832_n ) capacitor c=1.18494f
cc_1240 ( N_out1_c_1336_p N_vout_c_2832_n ) capacitor c=2.83987f
cc_1241 ( N_out1_c_1340_p N_vout_c_2832_n ) capacitor c=2.83987f
cc_1242 ( N_out1_c_1713_p N_vout_c_2832_n ) capacitor c=0.727026f
cc_1243 ( N_out1_c_1000_n N_vout_c_2836_n ) capacitor c=1.18494f
cc_1244 ( N_out1_c_1340_p N_vout_c_2836_n ) capacitor c=2.83987f
cc_1245 ( N_out1_c_1344_p N_vout_c_2836_n ) capacitor c=2.83987f
cc_1246 ( N_out1_c_1717_p N_vout_c_2836_n ) capacitor c=0.727026f
cc_1247 ( N_out1_c_1001_n N_vout_c_2840_n ) capacitor c=1.18494f
cc_1248 ( N_out1_c_1344_p N_vout_c_2840_n ) capacitor c=2.83987f
cc_1249 ( N_out1_c_1348_p N_vout_c_2840_n ) capacitor c=2.83987f
cc_1250 ( N_out1_c_1721_p N_vout_c_2840_n ) capacitor c=0.727026f
cc_1251 ( N_out1_c_1002_n N_vout_c_2844_n ) capacitor c=1.18494f
cc_1252 ( N_out1_c_1348_p N_vout_c_2844_n ) capacitor c=2.83987f
cc_1253 ( N_out1_c_1352_p N_vout_c_2844_n ) capacitor c=2.83987f
cc_1254 ( N_out1_c_1725_p N_vout_c_2844_n ) capacitor c=0.727026f
cc_1255 ( N_out1_c_1003_n N_vout_c_2848_n ) capacitor c=1.18494f
cc_1256 ( N_out1_c_1352_p N_vout_c_2848_n ) capacitor c=2.83987f
cc_1257 ( N_out1_c_1356_p N_vout_c_2848_n ) capacitor c=2.83987f
cc_1258 ( N_out1_c_1729_p N_vout_c_2848_n ) capacitor c=0.727026f
cc_1259 ( N_out1_c_1004_n N_vout_c_2852_n ) capacitor c=1.18494f
cc_1260 ( N_out1_c_1356_p N_vout_c_2852_n ) capacitor c=2.83987f
cc_1261 ( N_out1_c_1360_p N_vout_c_2852_n ) capacitor c=2.83987f
cc_1262 ( N_out1_c_1733_p N_vout_c_2852_n ) capacitor c=0.727026f
cc_1263 ( N_out1_c_1005_n N_vout_c_2856_n ) capacitor c=1.18494f
cc_1264 ( N_out1_c_1360_p N_vout_c_2856_n ) capacitor c=2.83987f
cc_1265 ( N_out1_c_1364_p N_vout_c_2856_n ) capacitor c=2.83987f
cc_1266 ( N_out1_c_1737_p N_vout_c_2856_n ) capacitor c=0.727026f
cc_1267 ( N_out1_c_1006_n N_vout_c_2860_n ) capacitor c=1.18494f
cc_1268 ( N_out1_c_1364_p N_vout_c_2860_n ) capacitor c=2.83987f
cc_1269 ( N_out1_c_1368_p N_vout_c_2860_n ) capacitor c=2.83987f
cc_1270 ( N_out1_c_1741_p N_vout_c_2860_n ) capacitor c=0.727026f
cc_1271 ( N_out1_c_1007_n N_vout_c_2864_n ) capacitor c=1.18494f
cc_1272 ( N_out1_c_1368_p N_vout_c_2864_n ) capacitor c=2.83987f
cc_1273 ( N_out1_c_1372_p N_vout_c_2864_n ) capacitor c=2.83987f
cc_1274 ( N_out1_c_1745_p N_vout_c_2864_n ) capacitor c=0.727026f
cc_1275 ( N_out1_c_1008_n N_vout_c_2868_n ) capacitor c=1.18494f
cc_1276 ( N_out1_c_1372_p N_vout_c_2868_n ) capacitor c=2.83987f
cc_1277 ( N_out1_c_1376_p N_vout_c_2868_n ) capacitor c=2.83987f
cc_1278 ( N_out1_c_1749_p N_vout_c_2868_n ) capacitor c=0.727026f
cc_1279 ( N_out1_c_1009_n N_vout_c_2872_n ) capacitor c=1.18494f
cc_1280 ( N_out1_c_1376_p N_vout_c_2872_n ) capacitor c=2.83987f
cc_1281 ( N_out1_c_1380_p N_vout_c_2872_n ) capacitor c=2.83987f
cc_1282 ( N_out1_c_1753_p N_vout_c_2872_n ) capacitor c=0.727026f
cc_1283 ( N_out1_c_1010_n N_vout_c_2876_n ) capacitor c=1.18494f
cc_1284 ( N_out1_c_1380_p N_vout_c_2876_n ) capacitor c=2.83987f
cc_1285 ( N_out1_c_1384_p N_vout_c_2876_n ) capacitor c=2.83987f
cc_1286 ( N_out1_c_1757_p N_vout_c_2876_n ) capacitor c=0.727026f
cc_1287 ( N_out1_c_1011_n N_vout_c_2880_n ) capacitor c=1.18494f
cc_1288 ( N_out1_c_1384_p N_vout_c_2880_n ) capacitor c=2.83987f
cc_1289 ( N_out1_c_1032_n N_vout_c_2880_n ) capacitor c=2.83987f
cc_1290 ( N_out1_c_1761_p N_vout_c_2880_n ) capacitor c=0.727026f
cc_1291 ( N_out1_c_1124_p N_vout_c_2884_n ) capacitor c=0.916202f
cc_1292 ( N_out1_c_1488_p N_vout_c_2884_n ) capacitor c=3.35811f
cc_1293 ( N_out1_c_1501_p N_vout_c_2886_n ) capacitor c=0.0131287f
cc_1294 ( N_out1_c_1505_p N_vout_c_2887_n ) capacitor c=0.0131287f
cc_1295 ( N_out1_c_1509_p N_vout_c_2888_n ) capacitor c=0.0131287f
cc_1296 ( N_out1_c_1513_p N_vout_c_2889_n ) capacitor c=0.0131287f
cc_1297 ( N_out1_c_1517_p N_vout_c_2890_n ) capacitor c=0.0131287f
cc_1298 ( N_out1_c_1521_p N_vout_c_2891_n ) capacitor c=0.0131287f
cc_1299 ( N_out1_c_1525_p N_vout_c_2892_n ) capacitor c=0.0131287f
cc_1300 ( N_out1_c_1529_p N_vout_c_2893_n ) capacitor c=0.0131287f
cc_1301 ( N_out1_c_1533_p N_vout_c_2894_n ) capacitor c=0.0131287f
cc_1302 ( N_out1_c_1537_p N_vout_c_2895_n ) capacitor c=0.0131287f
cc_1303 ( N_out1_c_1541_p N_vout_c_2896_n ) capacitor c=0.0131287f
cc_1304 ( N_out1_c_1545_p N_vout_c_2897_n ) capacitor c=0.0131287f
cc_1305 ( N_out1_c_1549_p N_vout_c_2898_n ) capacitor c=0.0131287f
cc_1306 ( N_out1_c_1553_p N_vout_c_2899_n ) capacitor c=0.0131287f
cc_1307 ( N_out1_c_1557_p N_vout_c_2900_n ) capacitor c=0.0131287f
cc_1308 ( N_out1_c_1561_p N_vout_c_2901_n ) capacitor c=0.0131287f
cc_1309 ( N_out1_c_1565_p N_vout_c_2902_n ) capacitor c=0.0131287f
cc_1310 ( N_out1_c_1569_p N_vout_c_2903_n ) capacitor c=0.0131287f
cc_1311 ( N_out1_c_1573_p N_vout_c_2904_n ) capacitor c=0.0131287f
cc_1312 ( N_out1_c_1577_p N_vout_c_2905_n ) capacitor c=0.0131287f
cc_1313 ( N_out1_c_1581_p N_vout_c_2906_n ) capacitor c=0.0131287f
cc_1314 ( N_out1_c_1585_p N_vout_c_2907_n ) capacitor c=0.0131285f
cc_1315 ( N_out1_c_1589_p N_vout_c_2908_n ) capacitor c=0.0131287f
cc_1316 ( N_out1_c_1593_p N_vout_c_2909_n ) capacitor c=0.0131287f
cc_1317 ( N_out1_c_1597_p N_vout_c_2910_n ) capacitor c=0.0131287f
cc_1318 ( N_out1_c_1601_p N_vout_c_2911_n ) capacitor c=0.0131287f
cc_1319 ( N_out1_c_1605_p N_vout_c_2912_n ) capacitor c=0.0131287f
cc_1320 ( N_out1_c_1609_p N_vout_c_2913_n ) capacitor c=0.0131287f
cc_1321 ( N_out1_c_1613_p N_vout_c_2914_n ) capacitor c=0.0131287f
cc_1322 ( N_out1_c_1617_p N_vout_c_2915_n ) capacitor c=0.0131287f
cc_1323 ( N_out1_c_1621_p N_vout_c_2916_n ) capacitor c=0.0131287f
cc_1324 ( N_out1_c_1625_p N_vout_c_2917_n ) capacitor c=0.0131287f
cc_1325 ( N_out1_c_1629_p N_vout_c_2918_n ) capacitor c=0.0131287f
cc_1326 ( N_out1_c_1633_p N_vout_c_2919_n ) capacitor c=0.0131287f
cc_1327 ( N_out1_c_1637_p N_vout_c_2920_n ) capacitor c=0.0131287f
cc_1328 ( N_out1_c_1641_p N_vout_c_2921_n ) capacitor c=0.0131287f
cc_1329 ( N_out1_c_1645_p N_vout_c_2922_n ) capacitor c=0.0131287f
cc_1330 ( N_out1_c_1649_p N_vout_c_2923_n ) capacitor c=0.0131287f
cc_1331 ( N_out1_c_1653_p N_vout_c_2924_n ) capacitor c=0.0131287f
cc_1332 ( N_out1_c_1657_p N_vout_c_2925_n ) capacitor c=0.0131287f
cc_1333 ( N_out1_c_1661_p N_vout_c_2926_n ) capacitor c=0.0131287f
cc_1334 ( N_out1_c_1665_p N_vout_c_2927_n ) capacitor c=0.0131287f
cc_1335 ( N_out1_c_1669_p N_vout_c_2928_n ) capacitor c=0.0131287f
cc_1336 ( N_out1_c_1673_p N_vout_c_2929_n ) capacitor c=0.0131287f
cc_1337 ( N_out1_c_1677_p N_vout_c_2930_n ) capacitor c=0.0131287f
cc_1338 ( N_out1_c_1681_p N_vout_c_2931_n ) capacitor c=0.0131287f
cc_1339 ( N_out1_c_1685_p N_vout_c_2932_n ) capacitor c=0.0131287f
cc_1340 ( N_out1_c_1689_p N_vout_c_2933_n ) capacitor c=0.0131287f
cc_1341 ( N_out1_c_1693_p N_vout_c_2934_n ) capacitor c=0.0131287f
cc_1342 ( N_out1_c_1697_p N_vout_c_2935_n ) capacitor c=0.0131287f
cc_1343 ( N_out1_c_1701_p N_vout_c_2936_n ) capacitor c=0.0131287f
cc_1344 ( N_out1_c_1705_p N_vout_c_2937_n ) capacitor c=0.0131287f
cc_1345 ( N_out1_c_1709_p N_vout_c_2938_n ) capacitor c=0.0131287f
cc_1346 ( N_out1_c_1713_p N_vout_c_2939_n ) capacitor c=0.0131287f
cc_1347 ( N_out1_c_1717_p N_vout_c_2940_n ) capacitor c=0.0131287f
cc_1348 ( N_out1_c_1721_p N_vout_c_2941_n ) capacitor c=0.0131287f
cc_1349 ( N_out1_c_1725_p N_vout_c_2942_n ) capacitor c=0.0131287f
cc_1350 ( N_out1_c_1729_p N_vout_c_2943_n ) capacitor c=0.0131287f
cc_1351 ( N_out1_c_1733_p N_vout_c_2944_n ) capacitor c=0.0131287f
cc_1352 ( N_out1_c_1737_p N_vout_c_2945_n ) capacitor c=0.0131287f
cc_1353 ( N_out1_c_1741_p N_vout_c_2946_n ) capacitor c=0.0131287f
cc_1354 ( N_out1_c_1745_p N_vout_c_2947_n ) capacitor c=0.0131287f
cc_1355 ( N_out1_c_1749_p N_vout_c_2948_n ) capacitor c=0.0131287f
cc_1356 ( N_out1_c_1753_p N_vout_c_2949_n ) capacitor c=0.0131287f
cc_1357 ( N_out1_c_1757_p N_vout_c_2950_n ) capacitor c=0.0131287f
cc_1358 ( N_out1_c_1032_n N_vout_c_2204_n ) capacitor c=1.41313f
cc_1359 ( N_out1_c_1830_p N_vout_c_2204_n ) capacitor c=0.0131287f
cc_1360 ( N_out1_c_1761_p N_vout_c_2204_n ) capacitor c=3.34498f
cc_1361 ( N_out1_c_1128_p N_vout_c_2954_n ) capacitor c=0.727024f
cc_1362 ( N_out1_c_1488_p N_vout_c_2954_n ) capacitor c=3.34498f
cc_1363 ( N_out1_c_1501_p N_vout_c_2954_n ) capacitor c=3.33185f
cc_1364 ( N_out1_c_1132_p N_vout_c_2957_n ) capacitor c=0.727024f
cc_1365 ( N_out1_c_1836_p N_vout_c_2957_n ) capacitor c=0.0131287f
cc_1366 ( N_out1_c_1501_p N_vout_c_2957_n ) capacitor c=3.33185f
cc_1367 ( N_out1_c_1505_p N_vout_c_2957_n ) capacitor c=3.33185f
cc_1368 ( N_out1_c_1136_p N_vout_c_2961_n ) capacitor c=0.727024f
cc_1369 ( N_out1_c_1840_p N_vout_c_2961_n ) capacitor c=0.0131287f
cc_1370 ( N_out1_c_1505_p N_vout_c_2961_n ) capacitor c=3.33185f
cc_1371 ( N_out1_c_1509_p N_vout_c_2961_n ) capacitor c=3.33185f
cc_1372 ( N_out1_c_1140_p N_vout_c_2965_n ) capacitor c=0.727024f
cc_1373 ( N_out1_c_1844_p N_vout_c_2965_n ) capacitor c=0.0131287f
cc_1374 ( N_out1_c_1509_p N_vout_c_2965_n ) capacitor c=3.33185f
cc_1375 ( N_out1_c_1513_p N_vout_c_2965_n ) capacitor c=3.33185f
cc_1376 ( N_out1_c_1144_p N_vout_c_2969_n ) capacitor c=0.727024f
cc_1377 ( N_out1_c_1848_p N_vout_c_2969_n ) capacitor c=0.0131287f
cc_1378 ( N_out1_c_1513_p N_vout_c_2969_n ) capacitor c=3.33185f
cc_1379 ( N_out1_c_1517_p N_vout_c_2969_n ) capacitor c=3.33185f
cc_1380 ( N_out1_c_1148_p N_vout_c_2973_n ) capacitor c=0.727024f
cc_1381 ( N_out1_c_1485_p N_vout_c_2973_n ) capacitor c=0.0131287f
cc_1382 ( N_out1_c_1517_p N_vout_c_2973_n ) capacitor c=3.33185f
cc_1383 ( N_out1_c_1521_p N_vout_c_2973_n ) capacitor c=3.33185f
cc_1384 ( N_out1_c_1152_p N_vout_c_2977_n ) capacitor c=0.727024f
cc_1385 ( N_out1_c_1856_p N_vout_c_2977_n ) capacitor c=0.0131287f
cc_1386 ( N_out1_c_1521_p N_vout_c_2977_n ) capacitor c=3.33185f
cc_1387 ( N_out1_c_1525_p N_vout_c_2977_n ) capacitor c=3.33185f
cc_1388 ( N_out1_c_1156_p N_vout_c_2981_n ) capacitor c=0.727024f
cc_1389 ( N_out1_c_1860_p N_vout_c_2981_n ) capacitor c=0.0131287f
cc_1390 ( N_out1_c_1525_p N_vout_c_2981_n ) capacitor c=3.33185f
cc_1391 ( N_out1_c_1529_p N_vout_c_2981_n ) capacitor c=3.33185f
cc_1392 ( N_out1_c_1160_p N_vout_c_2985_n ) capacitor c=0.727024f
cc_1393 ( N_out1_c_1864_p N_vout_c_2985_n ) capacitor c=0.0131287f
cc_1394 ( N_out1_c_1529_p N_vout_c_2985_n ) capacitor c=3.33185f
cc_1395 ( N_out1_c_1533_p N_vout_c_2985_n ) capacitor c=3.33185f
cc_1396 ( N_out1_c_1164_p N_vout_c_2989_n ) capacitor c=0.727024f
cc_1397 ( N_out1_c_1868_p N_vout_c_2989_n ) capacitor c=0.0131287f
cc_1398 ( N_out1_c_1533_p N_vout_c_2989_n ) capacitor c=3.33185f
cc_1399 ( N_out1_c_1537_p N_vout_c_2989_n ) capacitor c=3.33185f
cc_1400 ( N_out1_c_1168_p N_vout_c_2993_n ) capacitor c=0.727024f
cc_1401 ( N_out1_c_1872_p N_vout_c_2993_n ) capacitor c=0.0131287f
cc_1402 ( N_out1_c_1537_p N_vout_c_2993_n ) capacitor c=3.33185f
cc_1403 ( N_out1_c_1541_p N_vout_c_2993_n ) capacitor c=3.33185f
cc_1404 ( N_out1_c_1172_p N_vout_c_2997_n ) capacitor c=0.727024f
cc_1405 ( N_out1_c_1876_p N_vout_c_2997_n ) capacitor c=0.0131287f
cc_1406 ( N_out1_c_1541_p N_vout_c_2997_n ) capacitor c=3.33185f
cc_1407 ( N_out1_c_1545_p N_vout_c_2997_n ) capacitor c=3.33185f
cc_1408 ( N_out1_c_1176_p N_vout_c_3001_n ) capacitor c=0.727026f
cc_1409 ( N_out1_c_1880_p N_vout_c_3001_n ) capacitor c=0.0131287f
cc_1410 ( N_out1_c_1545_p N_vout_c_3001_n ) capacitor c=3.33185f
cc_1411 ( N_out1_c_1549_p N_vout_c_3001_n ) capacitor c=3.33185f
cc_1412 ( N_out1_c_1180_p N_vout_c_3005_n ) capacitor c=0.727026f
cc_1413 ( N_out1_c_1884_p N_vout_c_3005_n ) capacitor c=0.0131287f
cc_1414 ( N_out1_c_1549_p N_vout_c_3005_n ) capacitor c=3.33185f
cc_1415 ( N_out1_c_1553_p N_vout_c_3005_n ) capacitor c=3.33185f
cc_1416 ( N_out1_c_1184_p N_vout_c_3009_n ) capacitor c=0.727026f
cc_1417 ( N_out1_c_1888_p N_vout_c_3009_n ) capacitor c=0.0131287f
cc_1418 ( N_out1_c_1553_p N_vout_c_3009_n ) capacitor c=3.33185f
cc_1419 ( N_out1_c_1557_p N_vout_c_3009_n ) capacitor c=3.33185f
cc_1420 ( N_out1_c_1188_p N_vout_c_3013_n ) capacitor c=0.727026f
cc_1421 ( N_out1_c_1892_p N_vout_c_3013_n ) capacitor c=0.0131287f
cc_1422 ( N_out1_c_1557_p N_vout_c_3013_n ) capacitor c=3.33185f
cc_1423 ( N_out1_c_1561_p N_vout_c_3013_n ) capacitor c=3.33185f
cc_1424 ( N_out1_c_1192_p N_vout_c_3017_n ) capacitor c=0.727026f
cc_1425 ( N_out1_c_1896_p N_vout_c_3017_n ) capacitor c=0.0131287f
cc_1426 ( N_out1_c_1561_p N_vout_c_3017_n ) capacitor c=3.33185f
cc_1427 ( N_out1_c_1565_p N_vout_c_3017_n ) capacitor c=3.33185f
cc_1428 ( N_out1_c_1196_p N_vout_c_3021_n ) capacitor c=0.727026f
cc_1429 ( N_out1_c_1900_p N_vout_c_3021_n ) capacitor c=0.0131287f
cc_1430 ( N_out1_c_1565_p N_vout_c_3021_n ) capacitor c=3.33185f
cc_1431 ( N_out1_c_1569_p N_vout_c_3021_n ) capacitor c=3.33185f
cc_1432 ( N_out1_c_1200_p N_vout_c_3025_n ) capacitor c=0.727026f
cc_1433 ( N_out1_c_1904_p N_vout_c_3025_n ) capacitor c=0.0131287f
cc_1434 ( N_out1_c_1569_p N_vout_c_3025_n ) capacitor c=3.33185f
cc_1435 ( N_out1_c_1573_p N_vout_c_3025_n ) capacitor c=3.33185f
cc_1436 ( N_out1_c_1204_p N_vout_c_3029_n ) capacitor c=0.727026f
cc_1437 ( N_out1_c_1908_p N_vout_c_3029_n ) capacitor c=0.0131287f
cc_1438 ( N_out1_c_1573_p N_vout_c_3029_n ) capacitor c=3.33185f
cc_1439 ( N_out1_c_1577_p N_vout_c_3029_n ) capacitor c=3.33185f
cc_1440 ( N_out1_c_1208_p N_vout_c_3033_n ) capacitor c=0.727026f
cc_1441 ( N_out1_c_1912_p N_vout_c_3033_n ) capacitor c=0.0131287f
cc_1442 ( N_out1_c_1577_p N_vout_c_3033_n ) capacitor c=3.33185f
cc_1443 ( N_out1_c_1581_p N_vout_c_3033_n ) capacitor c=3.33185f
cc_1444 ( N_out1_c_1121_p N_vout_c_2205_n ) capacitor c=0.727068f
cc_1445 ( N_out1_c_1916_p N_vout_c_2205_n ) capacitor c=0.0131287f
cc_1446 ( N_out1_c_1581_p N_vout_c_2205_n ) capacitor c=3.33185f
cc_1447 ( N_out1_c_1585_p N_vout_c_2205_n ) capacitor c=3.33185f
cc_1448 ( N_out1_c_1212_p N_vout_c_3041_n ) capacitor c=0.727026f
cc_1449 ( N_out1_c_1920_p N_vout_c_3041_n ) capacitor c=0.0131287f
cc_1450 ( N_out1_c_1585_p N_vout_c_3041_n ) capacitor c=3.33185f
cc_1451 ( N_out1_c_1589_p N_vout_c_3041_n ) capacitor c=3.33185f
cc_1452 ( N_out1_c_1216_p N_vout_c_3045_n ) capacitor c=0.727026f
cc_1453 ( N_out1_c_1924_p N_vout_c_3045_n ) capacitor c=0.0131287f
cc_1454 ( N_out1_c_1589_p N_vout_c_3045_n ) capacitor c=3.33185f
cc_1455 ( N_out1_c_1593_p N_vout_c_3045_n ) capacitor c=3.33185f
cc_1456 ( N_out1_c_1220_p N_vout_c_3049_n ) capacitor c=0.727026f
cc_1457 ( N_out1_c_1928_p N_vout_c_3049_n ) capacitor c=0.0131287f
cc_1458 ( N_out1_c_1593_p N_vout_c_3049_n ) capacitor c=3.33185f
cc_1459 ( N_out1_c_1597_p N_vout_c_3049_n ) capacitor c=3.33185f
cc_1460 ( N_out1_c_1224_p N_vout_c_3053_n ) capacitor c=0.727026f
cc_1461 ( N_out1_c_1932_p N_vout_c_3053_n ) capacitor c=0.0131287f
cc_1462 ( N_out1_c_1597_p N_vout_c_3053_n ) capacitor c=3.33185f
cc_1463 ( N_out1_c_1601_p N_vout_c_3053_n ) capacitor c=3.33185f
cc_1464 ( N_out1_c_1228_p N_vout_c_3057_n ) capacitor c=0.727026f
cc_1465 ( N_out1_c_1936_p N_vout_c_3057_n ) capacitor c=0.0131287f
cc_1466 ( N_out1_c_1601_p N_vout_c_3057_n ) capacitor c=3.33185f
cc_1467 ( N_out1_c_1605_p N_vout_c_3057_n ) capacitor c=3.33185f
cc_1468 ( N_out1_c_1232_p N_vout_c_3061_n ) capacitor c=0.727026f
cc_1469 ( N_out1_c_1940_p N_vout_c_3061_n ) capacitor c=0.0131287f
cc_1470 ( N_out1_c_1605_p N_vout_c_3061_n ) capacitor c=3.33185f
cc_1471 ( N_out1_c_1609_p N_vout_c_3061_n ) capacitor c=3.33185f
cc_1472 ( N_out1_c_1236_p N_vout_c_3065_n ) capacitor c=0.727026f
cc_1473 ( N_out1_c_1944_p N_vout_c_3065_n ) capacitor c=0.0131287f
cc_1474 ( N_out1_c_1609_p N_vout_c_3065_n ) capacitor c=3.33185f
cc_1475 ( N_out1_c_1613_p N_vout_c_3065_n ) capacitor c=3.33185f
cc_1476 ( N_out1_c_1240_p N_vout_c_3069_n ) capacitor c=0.727026f
cc_1477 ( N_out1_c_1948_p N_vout_c_3069_n ) capacitor c=0.0131287f
cc_1478 ( N_out1_c_1613_p N_vout_c_3069_n ) capacitor c=3.33185f
cc_1479 ( N_out1_c_1617_p N_vout_c_3069_n ) capacitor c=3.33185f
cc_1480 ( N_out1_c_1244_p N_vout_c_3073_n ) capacitor c=0.727026f
cc_1481 ( N_out1_c_1952_p N_vout_c_3073_n ) capacitor c=0.0131287f
cc_1482 ( N_out1_c_1617_p N_vout_c_3073_n ) capacitor c=3.33185f
cc_1483 ( N_out1_c_1621_p N_vout_c_3073_n ) capacitor c=3.33185f
cc_1484 ( N_out1_c_1248_p N_vout_c_3077_n ) capacitor c=0.727026f
cc_1485 ( N_out1_c_1956_p N_vout_c_3077_n ) capacitor c=0.0131287f
cc_1486 ( N_out1_c_1621_p N_vout_c_3077_n ) capacitor c=3.33185f
cc_1487 ( N_out1_c_1625_p N_vout_c_3077_n ) capacitor c=3.33185f
cc_1488 ( N_out1_c_1252_p N_vout_c_3081_n ) capacitor c=0.727026f
cc_1489 ( N_out1_c_1960_p N_vout_c_3081_n ) capacitor c=0.0131287f
cc_1490 ( N_out1_c_1625_p N_vout_c_3081_n ) capacitor c=3.33185f
cc_1491 ( N_out1_c_1629_p N_vout_c_3081_n ) capacitor c=3.33185f
cc_1492 ( N_out1_c_1256_p N_vout_c_3085_n ) capacitor c=0.727026f
cc_1493 ( N_out1_c_1964_p N_vout_c_3085_n ) capacitor c=0.0131287f
cc_1494 ( N_out1_c_1629_p N_vout_c_3085_n ) capacitor c=3.33185f
cc_1495 ( N_out1_c_1633_p N_vout_c_3085_n ) capacitor c=3.33185f
cc_1496 ( N_out1_c_1260_p N_vout_c_3089_n ) capacitor c=0.727026f
cc_1497 ( N_out1_c_1968_p N_vout_c_3089_n ) capacitor c=0.0131287f
cc_1498 ( N_out1_c_1633_p N_vout_c_3089_n ) capacitor c=3.33185f
cc_1499 ( N_out1_c_1637_p N_vout_c_3089_n ) capacitor c=3.33185f
cc_1500 ( N_out1_c_1264_p N_vout_c_3093_n ) capacitor c=0.727026f
cc_1501 ( N_out1_c_1972_p N_vout_c_3093_n ) capacitor c=0.0131287f
cc_1502 ( N_out1_c_1637_p N_vout_c_3093_n ) capacitor c=3.33185f
cc_1503 ( N_out1_c_1641_p N_vout_c_3093_n ) capacitor c=3.33185f
cc_1504 ( N_out1_c_1268_p N_vout_c_3097_n ) capacitor c=0.727026f
cc_1505 ( N_out1_c_1976_p N_vout_c_3097_n ) capacitor c=0.0131287f
cc_1506 ( N_out1_c_1641_p N_vout_c_3097_n ) capacitor c=3.33185f
cc_1507 ( N_out1_c_1645_p N_vout_c_3097_n ) capacitor c=3.33185f
cc_1508 ( N_out1_c_1272_p N_vout_c_3101_n ) capacitor c=0.727026f
cc_1509 ( N_out1_c_1980_p N_vout_c_3101_n ) capacitor c=0.0131287f
cc_1510 ( N_out1_c_1645_p N_vout_c_3101_n ) capacitor c=3.33185f
cc_1511 ( N_out1_c_1649_p N_vout_c_3101_n ) capacitor c=3.33185f
cc_1512 ( N_out1_c_1276_p N_vout_c_3105_n ) capacitor c=0.727026f
cc_1513 ( N_out1_c_1984_p N_vout_c_3105_n ) capacitor c=0.0131287f
cc_1514 ( N_out1_c_1649_p N_vout_c_3105_n ) capacitor c=3.33185f
cc_1515 ( N_out1_c_1653_p N_vout_c_3105_n ) capacitor c=3.33185f
cc_1516 ( N_out1_c_1280_p N_vout_c_3109_n ) capacitor c=0.727026f
cc_1517 ( N_out1_c_1988_p N_vout_c_3109_n ) capacitor c=0.0131287f
cc_1518 ( N_out1_c_1653_p N_vout_c_3109_n ) capacitor c=3.33185f
cc_1519 ( N_out1_c_1657_p N_vout_c_3109_n ) capacitor c=3.33185f
cc_1520 ( N_out1_c_1284_p N_vout_c_3113_n ) capacitor c=0.727026f
cc_1521 ( N_out1_c_1992_p N_vout_c_3113_n ) capacitor c=0.0131287f
cc_1522 ( N_out1_c_1657_p N_vout_c_3113_n ) capacitor c=3.33185f
cc_1523 ( N_out1_c_1661_p N_vout_c_3113_n ) capacitor c=3.33185f
cc_1524 ( N_out1_c_1288_p N_vout_c_3117_n ) capacitor c=0.727026f
cc_1525 ( N_out1_c_1996_p N_vout_c_3117_n ) capacitor c=0.0131287f
cc_1526 ( N_out1_c_1661_p N_vout_c_3117_n ) capacitor c=3.33185f
cc_1527 ( N_out1_c_1665_p N_vout_c_3117_n ) capacitor c=3.33185f
cc_1528 ( N_out1_c_1292_p N_vout_c_3121_n ) capacitor c=0.727026f
cc_1529 ( N_out1_c_2000_p N_vout_c_3121_n ) capacitor c=0.0131287f
cc_1530 ( N_out1_c_1665_p N_vout_c_3121_n ) capacitor c=3.33185f
cc_1531 ( N_out1_c_1669_p N_vout_c_3121_n ) capacitor c=3.33185f
cc_1532 ( N_out1_c_1296_p N_vout_c_3125_n ) capacitor c=0.727026f
cc_1533 ( N_out1_c_2004_p N_vout_c_3125_n ) capacitor c=0.0131287f
cc_1534 ( N_out1_c_1669_p N_vout_c_3125_n ) capacitor c=3.33185f
cc_1535 ( N_out1_c_1673_p N_vout_c_3125_n ) capacitor c=3.33185f
cc_1536 ( N_out1_c_1300_p N_vout_c_3129_n ) capacitor c=0.727026f
cc_1537 ( N_out1_c_2008_p N_vout_c_3129_n ) capacitor c=0.0131287f
cc_1538 ( N_out1_c_1673_p N_vout_c_3129_n ) capacitor c=3.33185f
cc_1539 ( N_out1_c_1677_p N_vout_c_3129_n ) capacitor c=3.33185f
cc_1540 ( N_out1_c_1304_p N_vout_c_3133_n ) capacitor c=0.727026f
cc_1541 ( N_out1_c_2012_p N_vout_c_3133_n ) capacitor c=0.0131287f
cc_1542 ( N_out1_c_1677_p N_vout_c_3133_n ) capacitor c=3.33185f
cc_1543 ( N_out1_c_1681_p N_vout_c_3133_n ) capacitor c=3.33185f
cc_1544 ( N_out1_c_1308_p N_vout_c_3137_n ) capacitor c=0.727026f
cc_1545 ( N_out1_c_2016_p N_vout_c_3137_n ) capacitor c=0.0131287f
cc_1546 ( N_out1_c_1681_p N_vout_c_3137_n ) capacitor c=3.33185f
cc_1547 ( N_out1_c_1685_p N_vout_c_3137_n ) capacitor c=3.33185f
cc_1548 ( N_out1_c_1312_p N_vout_c_3141_n ) capacitor c=0.727026f
cc_1549 ( N_out1_c_2020_p N_vout_c_3141_n ) capacitor c=0.0131287f
cc_1550 ( N_out1_c_1685_p N_vout_c_3141_n ) capacitor c=3.33185f
cc_1551 ( N_out1_c_1689_p N_vout_c_3141_n ) capacitor c=3.33185f
cc_1552 ( N_out1_c_1316_p N_vout_c_3145_n ) capacitor c=0.727026f
cc_1553 ( N_out1_c_2024_p N_vout_c_3145_n ) capacitor c=0.0131287f
cc_1554 ( N_out1_c_1689_p N_vout_c_3145_n ) capacitor c=3.33185f
cc_1555 ( N_out1_c_1693_p N_vout_c_3145_n ) capacitor c=3.33185f
cc_1556 ( N_out1_c_1320_p N_vout_c_3149_n ) capacitor c=0.727026f
cc_1557 ( N_out1_c_2028_p N_vout_c_3149_n ) capacitor c=0.0131287f
cc_1558 ( N_out1_c_1693_p N_vout_c_3149_n ) capacitor c=3.33185f
cc_1559 ( N_out1_c_1697_p N_vout_c_3149_n ) capacitor c=3.33185f
cc_1560 ( N_out1_c_1324_p N_vout_c_3153_n ) capacitor c=0.727026f
cc_1561 ( N_out1_c_2032_p N_vout_c_3153_n ) capacitor c=0.0131287f
cc_1562 ( N_out1_c_1697_p N_vout_c_3153_n ) capacitor c=3.33185f
cc_1563 ( N_out1_c_1701_p N_vout_c_3153_n ) capacitor c=3.33185f
cc_1564 ( N_out1_c_1328_p N_vout_c_3157_n ) capacitor c=0.727026f
cc_1565 ( N_out1_c_2036_p N_vout_c_3157_n ) capacitor c=0.0131287f
cc_1566 ( N_out1_c_1701_p N_vout_c_3157_n ) capacitor c=3.33185f
cc_1567 ( N_out1_c_1705_p N_vout_c_3157_n ) capacitor c=3.33185f
cc_1568 ( N_out1_c_1332_p N_vout_c_3161_n ) capacitor c=0.727026f
cc_1569 ( N_out1_c_2040_p N_vout_c_3161_n ) capacitor c=0.0131287f
cc_1570 ( N_out1_c_1705_p N_vout_c_3161_n ) capacitor c=3.33185f
cc_1571 ( N_out1_c_1709_p N_vout_c_3161_n ) capacitor c=3.33185f
cc_1572 ( N_out1_c_1336_p N_vout_c_3165_n ) capacitor c=0.727026f
cc_1573 ( N_out1_c_2044_p N_vout_c_3165_n ) capacitor c=0.0131287f
cc_1574 ( N_out1_c_1709_p N_vout_c_3165_n ) capacitor c=3.33185f
cc_1575 ( N_out1_c_1713_p N_vout_c_3165_n ) capacitor c=3.33185f
cc_1576 ( N_out1_c_1340_p N_vout_c_3169_n ) capacitor c=0.727026f
cc_1577 ( N_out1_c_2048_p N_vout_c_3169_n ) capacitor c=0.0131287f
cc_1578 ( N_out1_c_1713_p N_vout_c_3169_n ) capacitor c=3.33185f
cc_1579 ( N_out1_c_1717_p N_vout_c_3169_n ) capacitor c=3.33185f
cc_1580 ( N_out1_c_1344_p N_vout_c_3173_n ) capacitor c=0.727026f
cc_1581 ( N_out1_c_2052_p N_vout_c_3173_n ) capacitor c=0.0131287f
cc_1582 ( N_out1_c_1717_p N_vout_c_3173_n ) capacitor c=3.33185f
cc_1583 ( N_out1_c_1721_p N_vout_c_3173_n ) capacitor c=3.33185f
cc_1584 ( N_out1_c_1348_p N_vout_c_3177_n ) capacitor c=0.727026f
cc_1585 ( N_out1_c_2056_p N_vout_c_3177_n ) capacitor c=0.0131287f
cc_1586 ( N_out1_c_1721_p N_vout_c_3177_n ) capacitor c=3.33185f
cc_1587 ( N_out1_c_1725_p N_vout_c_3177_n ) capacitor c=3.33185f
cc_1588 ( N_out1_c_1352_p N_vout_c_3181_n ) capacitor c=0.727026f
cc_1589 ( N_out1_c_2060_p N_vout_c_3181_n ) capacitor c=0.0131287f
cc_1590 ( N_out1_c_1725_p N_vout_c_3181_n ) capacitor c=3.33185f
cc_1591 ( N_out1_c_1729_p N_vout_c_3181_n ) capacitor c=3.33185f
cc_1592 ( N_out1_c_1356_p N_vout_c_3185_n ) capacitor c=0.727026f
cc_1593 ( N_out1_c_2064_p N_vout_c_3185_n ) capacitor c=0.0131287f
cc_1594 ( N_out1_c_1729_p N_vout_c_3185_n ) capacitor c=3.33185f
cc_1595 ( N_out1_c_1733_p N_vout_c_3185_n ) capacitor c=3.33185f
cc_1596 ( N_out1_c_1360_p N_vout_c_3189_n ) capacitor c=0.727026f
cc_1597 ( N_out1_c_2068_p N_vout_c_3189_n ) capacitor c=0.0131287f
cc_1598 ( N_out1_c_1733_p N_vout_c_3189_n ) capacitor c=3.33185f
cc_1599 ( N_out1_c_1737_p N_vout_c_3189_n ) capacitor c=3.33185f
cc_1600 ( N_out1_c_1364_p N_vout_c_3193_n ) capacitor c=0.727026f
cc_1601 ( N_out1_c_2072_p N_vout_c_3193_n ) capacitor c=0.0131287f
cc_1602 ( N_out1_c_1737_p N_vout_c_3193_n ) capacitor c=3.33185f
cc_1603 ( N_out1_c_1741_p N_vout_c_3193_n ) capacitor c=3.33185f
cc_1604 ( N_out1_c_1368_p N_vout_c_3197_n ) capacitor c=0.727026f
cc_1605 ( N_out1_c_2076_p N_vout_c_3197_n ) capacitor c=0.0131287f
cc_1606 ( N_out1_c_1741_p N_vout_c_3197_n ) capacitor c=3.33185f
cc_1607 ( N_out1_c_1745_p N_vout_c_3197_n ) capacitor c=3.33185f
cc_1608 ( N_out1_c_1372_p N_vout_c_3201_n ) capacitor c=0.727026f
cc_1609 ( N_out1_c_2080_p N_vout_c_3201_n ) capacitor c=0.0131287f
cc_1610 ( N_out1_c_1745_p N_vout_c_3201_n ) capacitor c=3.33185f
cc_1611 ( N_out1_c_1749_p N_vout_c_3201_n ) capacitor c=3.33185f
cc_1612 ( N_out1_c_1376_p N_vout_c_3205_n ) capacitor c=0.727026f
cc_1613 ( N_out1_c_2084_p N_vout_c_3205_n ) capacitor c=0.0131287f
cc_1614 ( N_out1_c_1749_p N_vout_c_3205_n ) capacitor c=3.33185f
cc_1615 ( N_out1_c_1753_p N_vout_c_3205_n ) capacitor c=3.33185f
cc_1616 ( N_out1_c_1380_p N_vout_c_3209_n ) capacitor c=0.727026f
cc_1617 ( N_out1_c_2088_p N_vout_c_3209_n ) capacitor c=0.0131287f
cc_1618 ( N_out1_c_1753_p N_vout_c_3209_n ) capacitor c=3.33185f
cc_1619 ( N_out1_c_1757_p N_vout_c_3209_n ) capacitor c=3.33185f
cc_1620 ( N_out1_c_1384_p N_vout_c_3213_n ) capacitor c=0.727026f
cc_1621 ( N_out1_c_2092_p N_vout_c_3213_n ) capacitor c=0.0131287f
cc_1622 ( N_out1_c_1757_p N_vout_c_3213_n ) capacitor c=3.33185f
cc_1623 ( N_out1_c_1761_p N_vout_c_3213_n ) capacitor c=3.33185f
cc_1624 ( N_out1_c_1022_n N_vout_MP3_d ) capacitor c=0.00391227f
cc_1625 ( N_out1_c_936_n N_vinp_c_3241_n ) capacitor c=0.00193458f
cc_1626 ( N_out1_c_936_n N_vinp_c_3252_n ) capacitor c=6.81074e-19
cc_1627 ( N_out1_c_936_n N_vinp_MN2_g ) capacitor c=0.332351f
cc_1628 ( N_out1_c_1014_n N_vinp_MN2_g ) capacitor c=0.00913674f
cc_1629 ( N_out1_c_1016_n N_vinp_MN2_g ) capacitor c=0.00419351f
cc_1630 ( N_out1_c_1017_n N_vinp_MN2_g ) capacitor c=0.00491602f
cc_1631 ( N_out1_c_941_n N_vinp_MN2_g ) capacitor c=0.00527335f
cc_1632 ( N_out1_c_942_n N_vinp_MN2_g ) capacitor c=0.00705676f
