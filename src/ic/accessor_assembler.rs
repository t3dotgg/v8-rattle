// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/accessor-assembler.cc, src/ic/accessor-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    HEAP_OBJECT_TAG, Internals, SMI_SHIFT_SIZE, SMI_TAG_MASK, SMI_TAG_SIZE, smi_values_are31_bits,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_3, function_35, function_36};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::utility::make_pair;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_17,
    BIT_FIELD_SHIFT_18, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_eq, check_ge, check_lt};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::New;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::lib::optional::{eq, ne};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1001_VALUE, SOURCE_LOCATION_IMPL_1002_VALUE, SOURCE_LOCATION_IMPL_1003_VALUE,
    SOURCE_LOCATION_IMPL_100_VALUE, SOURCE_LOCATION_IMPL_1010_VALUE, SOURCE_LOCATION_IMPL_1019_VALUE,
    SOURCE_LOCATION_IMPL_102_VALUE, SOURCE_LOCATION_IMPL_1046_VALUE, SOURCE_LOCATION_IMPL_1062_VALUE,
    SOURCE_LOCATION_IMPL_1065_VALUE, SOURCE_LOCATION_IMPL_1070_VALUE, SOURCE_LOCATION_IMPL_1071_VALUE,
    SOURCE_LOCATION_IMPL_1085_VALUE, SOURCE_LOCATION_IMPL_1087_VALUE, SOURCE_LOCATION_IMPL_1089_VALUE,
    SOURCE_LOCATION_IMPL_1090_VALUE, SOURCE_LOCATION_IMPL_1092_VALUE, SOURCE_LOCATION_IMPL_1097_VALUE,
    SOURCE_LOCATION_IMPL_1099_VALUE, SOURCE_LOCATION_IMPL_109_VALUE, SOURCE_LOCATION_IMPL_1100_VALUE,
    SOURCE_LOCATION_IMPL_1102_VALUE, SOURCE_LOCATION_IMPL_1103_VALUE, SOURCE_LOCATION_IMPL_1104_VALUE,
    SOURCE_LOCATION_IMPL_1105_VALUE, SOURCE_LOCATION_IMPL_1106_VALUE, SOURCE_LOCATION_IMPL_1110_VALUE,
    SOURCE_LOCATION_IMPL_1115_VALUE, SOURCE_LOCATION_IMPL_1119_VALUE, SOURCE_LOCATION_IMPL_111_VALUE,
    SOURCE_LOCATION_IMPL_1120_VALUE, SOURCE_LOCATION_IMPL_1122_VALUE, SOURCE_LOCATION_IMPL_1126_VALUE,
    SOURCE_LOCATION_IMPL_1129_VALUE, SOURCE_LOCATION_IMPL_1139_VALUE, SOURCE_LOCATION_IMPL_1140_VALUE,
    SOURCE_LOCATION_IMPL_1143_VALUE, SOURCE_LOCATION_IMPL_1145_VALUE, SOURCE_LOCATION_IMPL_1148_VALUE,
    SOURCE_LOCATION_IMPL_1150_VALUE, SOURCE_LOCATION_IMPL_1153_VALUE, SOURCE_LOCATION_IMPL_1159_VALUE,
    SOURCE_LOCATION_IMPL_115_VALUE, SOURCE_LOCATION_IMPL_1174_VALUE, SOURCE_LOCATION_IMPL_1178_VALUE,
    SOURCE_LOCATION_IMPL_1182_VALUE, SOURCE_LOCATION_IMPL_1183_VALUE, SOURCE_LOCATION_IMPL_1185_VALUE,
    SOURCE_LOCATION_IMPL_1186_VALUE, SOURCE_LOCATION_IMPL_1189_VALUE, SOURCE_LOCATION_IMPL_118_VALUE,
    SOURCE_LOCATION_IMPL_1191_VALUE, SOURCE_LOCATION_IMPL_1196_VALUE, SOURCE_LOCATION_IMPL_11_VALUE,
    SOURCE_LOCATION_IMPL_1205_VALUE, SOURCE_LOCATION_IMPL_1223_VALUE, SOURCE_LOCATION_IMPL_1228_VALUE,
    SOURCE_LOCATION_IMPL_1231_VALUE, SOURCE_LOCATION_IMPL_1233_VALUE, SOURCE_LOCATION_IMPL_1238_VALUE,
    SOURCE_LOCATION_IMPL_1241_VALUE, SOURCE_LOCATION_IMPL_1242_VALUE, SOURCE_LOCATION_IMPL_1254_VALUE,
    SOURCE_LOCATION_IMPL_1255_VALUE, SOURCE_LOCATION_IMPL_1256_VALUE, SOURCE_LOCATION_IMPL_1257_VALUE,
    SOURCE_LOCATION_IMPL_1267_VALUE, SOURCE_LOCATION_IMPL_126_VALUE, SOURCE_LOCATION_IMPL_1273_VALUE,
    SOURCE_LOCATION_IMPL_1275_VALUE, SOURCE_LOCATION_IMPL_1278_VALUE, SOURCE_LOCATION_IMPL_1287_VALUE,
    SOURCE_LOCATION_IMPL_1291_VALUE, SOURCE_LOCATION_IMPL_12_VALUE, SOURCE_LOCATION_IMPL_1305_VALUE,
    SOURCE_LOCATION_IMPL_1307_VALUE, SOURCE_LOCATION_IMPL_1308_VALUE, SOURCE_LOCATION_IMPL_1310_VALUE,
    SOURCE_LOCATION_IMPL_1315_VALUE, SOURCE_LOCATION_IMPL_1316_VALUE, SOURCE_LOCATION_IMPL_1318_VALUE,
    SOURCE_LOCATION_IMPL_1322_VALUE, SOURCE_LOCATION_IMPL_1323_VALUE, SOURCE_LOCATION_IMPL_1324_VALUE,
    SOURCE_LOCATION_IMPL_1328_VALUE, SOURCE_LOCATION_IMPL_1330_VALUE, SOURCE_LOCATION_IMPL_1334_VALUE,
    SOURCE_LOCATION_IMPL_1335_VALUE, SOURCE_LOCATION_IMPL_1337_VALUE, SOURCE_LOCATION_IMPL_1340_VALUE,
    SOURCE_LOCATION_IMPL_1343_VALUE, SOURCE_LOCATION_IMPL_1345_VALUE, SOURCE_LOCATION_IMPL_1348_VALUE,
    SOURCE_LOCATION_IMPL_1351_VALUE, SOURCE_LOCATION_IMPL_1353_VALUE, SOURCE_LOCATION_IMPL_1356_VALUE,
    SOURCE_LOCATION_IMPL_1364_VALUE, SOURCE_LOCATION_IMPL_1368_VALUE, SOURCE_LOCATION_IMPL_1371_VALUE,
    SOURCE_LOCATION_IMPL_1379_VALUE, SOURCE_LOCATION_IMPL_1380_VALUE, SOURCE_LOCATION_IMPL_1382_VALUE,
    SOURCE_LOCATION_IMPL_1388_VALUE, SOURCE_LOCATION_IMPL_1408_VALUE, SOURCE_LOCATION_IMPL_1414_VALUE,
    SOURCE_LOCATION_IMPL_1417_VALUE, SOURCE_LOCATION_IMPL_141_VALUE, SOURCE_LOCATION_IMPL_1425_VALUE,
    SOURCE_LOCATION_IMPL_1426_VALUE, SOURCE_LOCATION_IMPL_1428_VALUE, SOURCE_LOCATION_IMPL_1437_VALUE,
    SOURCE_LOCATION_IMPL_143_VALUE, SOURCE_LOCATION_IMPL_1452_VALUE, SOURCE_LOCATION_IMPL_1457_VALUE,
    SOURCE_LOCATION_IMPL_1458_VALUE, SOURCE_LOCATION_IMPL_1459_VALUE, SOURCE_LOCATION_IMPL_1463_VALUE,
    SOURCE_LOCATION_IMPL_1465_VALUE, SOURCE_LOCATION_IMPL_1469_VALUE, SOURCE_LOCATION_IMPL_1470_VALUE,
    SOURCE_LOCATION_IMPL_1471_VALUE, SOURCE_LOCATION_IMPL_1473_VALUE, SOURCE_LOCATION_IMPL_1476_VALUE,
    SOURCE_LOCATION_IMPL_1486_VALUE, SOURCE_LOCATION_IMPL_1490_VALUE, SOURCE_LOCATION_IMPL_1491_VALUE,
    SOURCE_LOCATION_IMPL_1492_VALUE, SOURCE_LOCATION_IMPL_1502_VALUE, SOURCE_LOCATION_IMPL_1505_VALUE,
    SOURCE_LOCATION_IMPL_1510_VALUE, SOURCE_LOCATION_IMPL_1512_VALUE, SOURCE_LOCATION_IMPL_151_VALUE,
    SOURCE_LOCATION_IMPL_1531_VALUE, SOURCE_LOCATION_IMPL_1543_VALUE, SOURCE_LOCATION_IMPL_1549_VALUE,
    SOURCE_LOCATION_IMPL_1555_VALUE, SOURCE_LOCATION_IMPL_1559_VALUE, SOURCE_LOCATION_IMPL_1560_VALUE,
    SOURCE_LOCATION_IMPL_1567_VALUE, SOURCE_LOCATION_IMPL_1574_VALUE, SOURCE_LOCATION_IMPL_1577_VALUE,
    SOURCE_LOCATION_IMPL_1578_VALUE, SOURCE_LOCATION_IMPL_1582_VALUE, SOURCE_LOCATION_IMPL_1591_VALUE,
    SOURCE_LOCATION_IMPL_1593_VALUE, SOURCE_LOCATION_IMPL_1601_VALUE, SOURCE_LOCATION_IMPL_1602_VALUE,
    SOURCE_LOCATION_IMPL_1604_VALUE, SOURCE_LOCATION_IMPL_1607_VALUE, SOURCE_LOCATION_IMPL_1612_VALUE,
    SOURCE_LOCATION_IMPL_1615_VALUE, SOURCE_LOCATION_IMPL_1623_VALUE, SOURCE_LOCATION_IMPL_1629_VALUE,
    SOURCE_LOCATION_IMPL_1642_VALUE, SOURCE_LOCATION_IMPL_1647_VALUE, SOURCE_LOCATION_IMPL_1649_VALUE,
    SOURCE_LOCATION_IMPL_1662_VALUE, SOURCE_LOCATION_IMPL_1664_VALUE, SOURCE_LOCATION_IMPL_1672_VALUE,
    SOURCE_LOCATION_IMPL_1677_VALUE, SOURCE_LOCATION_IMPL_1684_VALUE, SOURCE_LOCATION_IMPL_1687_VALUE,
    SOURCE_LOCATION_IMPL_1696_VALUE, SOURCE_LOCATION_IMPL_1702_VALUE, SOURCE_LOCATION_IMPL_1707_VALUE,
    SOURCE_LOCATION_IMPL_1710_VALUE, SOURCE_LOCATION_IMPL_1723_VALUE, SOURCE_LOCATION_IMPL_1725_VALUE,
    SOURCE_LOCATION_IMPL_172_VALUE, SOURCE_LOCATION_IMPL_1736_VALUE, SOURCE_LOCATION_IMPL_1739_VALUE,
    SOURCE_LOCATION_IMPL_173_VALUE, SOURCE_LOCATION_IMPL_1743_VALUE, SOURCE_LOCATION_IMPL_1747_VALUE,
    SOURCE_LOCATION_IMPL_1750_VALUE, SOURCE_LOCATION_IMPL_1759_VALUE, SOURCE_LOCATION_IMPL_175_VALUE,
    SOURCE_LOCATION_IMPL_1761_VALUE, SOURCE_LOCATION_IMPL_1766_VALUE, SOURCE_LOCATION_IMPL_1767_VALUE,
    SOURCE_LOCATION_IMPL_1768_VALUE, SOURCE_LOCATION_IMPL_1769_VALUE, SOURCE_LOCATION_IMPL_1770_VALUE,
    SOURCE_LOCATION_IMPL_1774_VALUE, SOURCE_LOCATION_IMPL_1780_VALUE, SOURCE_LOCATION_IMPL_1781_VALUE,
    SOURCE_LOCATION_IMPL_1782_VALUE, SOURCE_LOCATION_IMPL_1785_VALUE, SOURCE_LOCATION_IMPL_1791_VALUE,
    SOURCE_LOCATION_IMPL_1793_VALUE, SOURCE_LOCATION_IMPL_17_VALUE, SOURCE_LOCATION_IMPL_1801_VALUE,
    SOURCE_LOCATION_IMPL_1803_VALUE, SOURCE_LOCATION_IMPL_1805_VALUE, SOURCE_LOCATION_IMPL_1813_VALUE,
    SOURCE_LOCATION_IMPL_1814_VALUE, SOURCE_LOCATION_IMPL_1818_VALUE, SOURCE_LOCATION_IMPL_181_VALUE,
    SOURCE_LOCATION_IMPL_1820_VALUE, SOURCE_LOCATION_IMPL_1822_VALUE, SOURCE_LOCATION_IMPL_182_VALUE,
    SOURCE_LOCATION_IMPL_1834_VALUE, SOURCE_LOCATION_IMPL_1835_VALUE, SOURCE_LOCATION_IMPL_1844_VALUE,
    SOURCE_LOCATION_IMPL_1849_VALUE, SOURCE_LOCATION_IMPL_184_VALUE, SOURCE_LOCATION_IMPL_1854_VALUE,
    SOURCE_LOCATION_IMPL_1856_VALUE, SOURCE_LOCATION_IMPL_1859_VALUE, SOURCE_LOCATION_IMPL_1861_VALUE,
    SOURCE_LOCATION_IMPL_1862_VALUE, SOURCE_LOCATION_IMPL_1863_VALUE, SOURCE_LOCATION_IMPL_1865_VALUE,
    SOURCE_LOCATION_IMPL_1868_VALUE, SOURCE_LOCATION_IMPL_1873_VALUE, SOURCE_LOCATION_IMPL_1894_VALUE,
    SOURCE_LOCATION_IMPL_1898_VALUE, SOURCE_LOCATION_IMPL_1900_VALUE, SOURCE_LOCATION_IMPL_191_VALUE,
    SOURCE_LOCATION_IMPL_1920_VALUE, SOURCE_LOCATION_IMPL_1922_VALUE, SOURCE_LOCATION_IMPL_1923_VALUE,
    SOURCE_LOCATION_IMPL_1924_VALUE, SOURCE_LOCATION_IMPL_1931_VALUE, SOURCE_LOCATION_IMPL_1937_VALUE,
    SOURCE_LOCATION_IMPL_193_VALUE, SOURCE_LOCATION_IMPL_1941_VALUE, SOURCE_LOCATION_IMPL_1944_VALUE,
    SOURCE_LOCATION_IMPL_1947_VALUE, SOURCE_LOCATION_IMPL_1948_VALUE, SOURCE_LOCATION_IMPL_1951_VALUE,
    SOURCE_LOCATION_IMPL_1955_VALUE, SOURCE_LOCATION_IMPL_1958_VALUE, SOURCE_LOCATION_IMPL_1963_VALUE,
    SOURCE_LOCATION_IMPL_1968_VALUE, SOURCE_LOCATION_IMPL_1973_VALUE, SOURCE_LOCATION_IMPL_1976_VALUE,
    SOURCE_LOCATION_IMPL_1987_VALUE, SOURCE_LOCATION_IMPL_1990_VALUE, SOURCE_LOCATION_IMPL_1991_VALUE,
    SOURCE_LOCATION_IMPL_1992_VALUE, SOURCE_LOCATION_IMPL_1993_VALUE, SOURCE_LOCATION_IMPL_1995_VALUE,
    SOURCE_LOCATION_IMPL_1998_VALUE, SOURCE_LOCATION_IMPL_19_VALUE, SOURCE_LOCATION_IMPL_2001_VALUE,
    SOURCE_LOCATION_IMPL_200_VALUE, SOURCE_LOCATION_IMPL_2010_VALUE, SOURCE_LOCATION_IMPL_2012_VALUE,
    SOURCE_LOCATION_IMPL_2015_VALUE, SOURCE_LOCATION_IMPL_2018_VALUE, SOURCE_LOCATION_IMPL_2019_VALUE,
    SOURCE_LOCATION_IMPL_201_VALUE, SOURCE_LOCATION_IMPL_2028_VALUE, SOURCE_LOCATION_IMPL_2032_VALUE,
    SOURCE_LOCATION_IMPL_2034_VALUE, SOURCE_LOCATION_IMPL_2036_VALUE, SOURCE_LOCATION_IMPL_2037_VALUE,
    SOURCE_LOCATION_IMPL_203_VALUE, SOURCE_LOCATION_IMPL_2057_VALUE, SOURCE_LOCATION_IMPL_205_VALUE,
    SOURCE_LOCATION_IMPL_2067_VALUE, SOURCE_LOCATION_IMPL_2068_VALUE, SOURCE_LOCATION_IMPL_2069_VALUE,
    SOURCE_LOCATION_IMPL_2073_VALUE, SOURCE_LOCATION_IMPL_2077_VALUE, SOURCE_LOCATION_IMPL_2081_VALUE,
    SOURCE_LOCATION_IMPL_2085_VALUE, SOURCE_LOCATION_IMPL_2088_VALUE, SOURCE_LOCATION_IMPL_2092_VALUE,
    SOURCE_LOCATION_IMPL_2093_VALUE, SOURCE_LOCATION_IMPL_2095_VALUE, SOURCE_LOCATION_IMPL_20_VALUE,
    SOURCE_LOCATION_IMPL_2104_VALUE, SOURCE_LOCATION_IMPL_21_VALUE, SOURCE_LOCATION_IMPL_220_VALUE,
    SOURCE_LOCATION_IMPL_221_VALUE, SOURCE_LOCATION_IMPL_226_VALUE, SOURCE_LOCATION_IMPL_234_VALUE,
    SOURCE_LOCATION_IMPL_235_VALUE, SOURCE_LOCATION_IMPL_239_VALUE, SOURCE_LOCATION_IMPL_243_VALUE,
    SOURCE_LOCATION_IMPL_24_VALUE, SOURCE_LOCATION_IMPL_258_VALUE, SOURCE_LOCATION_IMPL_263_VALUE,
    SOURCE_LOCATION_IMPL_268_VALUE, SOURCE_LOCATION_IMPL_278_VALUE, SOURCE_LOCATION_IMPL_284_VALUE,
    SOURCE_LOCATION_IMPL_285_VALUE, SOURCE_LOCATION_IMPL_287_VALUE, SOURCE_LOCATION_IMPL_288_VALUE,
    SOURCE_LOCATION_IMPL_292_VALUE, SOURCE_LOCATION_IMPL_293_VALUE, SOURCE_LOCATION_IMPL_295_VALUE,
    SOURCE_LOCATION_IMPL_297_VALUE, SOURCE_LOCATION_IMPL_298_VALUE, SOURCE_LOCATION_IMPL_301_VALUE,
    SOURCE_LOCATION_IMPL_302_VALUE, SOURCE_LOCATION_IMPL_304_VALUE, SOURCE_LOCATION_IMPL_30_VALUE,
    SOURCE_LOCATION_IMPL_319_VALUE, SOURCE_LOCATION_IMPL_321_VALUE, SOURCE_LOCATION_IMPL_325_VALUE,
    SOURCE_LOCATION_IMPL_33_VALUE, SOURCE_LOCATION_IMPL_340_VALUE, SOURCE_LOCATION_IMPL_345_VALUE,
    SOURCE_LOCATION_IMPL_347_VALUE, SOURCE_LOCATION_IMPL_348_VALUE, SOURCE_LOCATION_IMPL_349_VALUE,
    SOURCE_LOCATION_IMPL_352_VALUE, SOURCE_LOCATION_IMPL_355_VALUE, SOURCE_LOCATION_IMPL_35_VALUE,
    SOURCE_LOCATION_IMPL_361_VALUE, SOURCE_LOCATION_IMPL_367_VALUE, SOURCE_LOCATION_IMPL_368_VALUE,
    SOURCE_LOCATION_IMPL_376_VALUE, SOURCE_LOCATION_IMPL_378_VALUE, SOURCE_LOCATION_IMPL_379_VALUE,
    SOURCE_LOCATION_IMPL_387_VALUE, SOURCE_LOCATION_IMPL_391_VALUE, SOURCE_LOCATION_IMPL_397_VALUE,
    SOURCE_LOCATION_IMPL_403_VALUE, SOURCE_LOCATION_IMPL_405_VALUE, SOURCE_LOCATION_IMPL_406_VALUE,
    SOURCE_LOCATION_IMPL_414_VALUE, SOURCE_LOCATION_IMPL_421_VALUE, SOURCE_LOCATION_IMPL_442_VALUE,
    SOURCE_LOCATION_IMPL_445_VALUE, SOURCE_LOCATION_IMPL_446_VALUE, SOURCE_LOCATION_IMPL_44_VALUE,
    SOURCE_LOCATION_IMPL_456_VALUE, SOURCE_LOCATION_IMPL_458_VALUE, SOURCE_LOCATION_IMPL_45_VALUE,
    SOURCE_LOCATION_IMPL_473_VALUE, SOURCE_LOCATION_IMPL_475_VALUE, SOURCE_LOCATION_IMPL_480_VALUE,
    SOURCE_LOCATION_IMPL_483_VALUE, SOURCE_LOCATION_IMPL_490_VALUE, SOURCE_LOCATION_IMPL_496_VALUE,
    SOURCE_LOCATION_IMPL_498_VALUE, SOURCE_LOCATION_IMPL_516_VALUE, SOURCE_LOCATION_IMPL_518_VALUE,
    SOURCE_LOCATION_IMPL_526_VALUE, SOURCE_LOCATION_IMPL_532_VALUE, SOURCE_LOCATION_IMPL_536_VALUE,
    SOURCE_LOCATION_IMPL_540_VALUE, SOURCE_LOCATION_IMPL_541_VALUE, SOURCE_LOCATION_IMPL_545_VALUE,
    SOURCE_LOCATION_IMPL_54_VALUE, SOURCE_LOCATION_IMPL_551_VALUE, SOURCE_LOCATION_IMPL_555_VALUE,
    SOURCE_LOCATION_IMPL_55_VALUE, SOURCE_LOCATION_IMPL_569_VALUE, SOURCE_LOCATION_IMPL_56_VALUE,
    SOURCE_LOCATION_IMPL_570_VALUE, SOURCE_LOCATION_IMPL_573_VALUE, SOURCE_LOCATION_IMPL_575_VALUE,
    SOURCE_LOCATION_IMPL_577_VALUE, SOURCE_LOCATION_IMPL_584_VALUE, SOURCE_LOCATION_IMPL_586_VALUE,
    SOURCE_LOCATION_IMPL_591_VALUE, SOURCE_LOCATION_IMPL_594_VALUE, SOURCE_LOCATION_IMPL_598_VALUE,
    SOURCE_LOCATION_IMPL_5_VALUE, SOURCE_LOCATION_IMPL_616_VALUE, SOURCE_LOCATION_IMPL_618_VALUE,
    SOURCE_LOCATION_IMPL_621_VALUE, SOURCE_LOCATION_IMPL_623_VALUE, SOURCE_LOCATION_IMPL_627_VALUE,
    SOURCE_LOCATION_IMPL_631_VALUE, SOURCE_LOCATION_IMPL_633_VALUE, SOURCE_LOCATION_IMPL_635_VALUE,
    SOURCE_LOCATION_IMPL_641_VALUE, SOURCE_LOCATION_IMPL_658_VALUE, SOURCE_LOCATION_IMPL_667_VALUE,
    SOURCE_LOCATION_IMPL_673_VALUE, SOURCE_LOCATION_IMPL_675_VALUE, SOURCE_LOCATION_IMPL_676_VALUE,
    SOURCE_LOCATION_IMPL_682_VALUE, SOURCE_LOCATION_IMPL_683_VALUE, SOURCE_LOCATION_IMPL_685_VALUE,
    SOURCE_LOCATION_IMPL_690_VALUE, SOURCE_LOCATION_IMPL_695_VALUE, SOURCE_LOCATION_IMPL_700_VALUE,
    SOURCE_LOCATION_IMPL_705_VALUE, SOURCE_LOCATION_IMPL_710_VALUE, SOURCE_LOCATION_IMPL_720_VALUE,
    SOURCE_LOCATION_IMPL_721_VALUE, SOURCE_LOCATION_IMPL_723_VALUE, SOURCE_LOCATION_IMPL_724_VALUE,
    SOURCE_LOCATION_IMPL_727_VALUE, SOURCE_LOCATION_IMPL_729_VALUE, SOURCE_LOCATION_IMPL_730_VALUE,
    SOURCE_LOCATION_IMPL_739_VALUE, SOURCE_LOCATION_IMPL_741_VALUE, SOURCE_LOCATION_IMPL_745_VALUE,
    SOURCE_LOCATION_IMPL_749_VALUE, SOURCE_LOCATION_IMPL_757_VALUE, SOURCE_LOCATION_IMPL_759_VALUE,
    SOURCE_LOCATION_IMPL_75_VALUE, SOURCE_LOCATION_IMPL_765_VALUE, SOURCE_LOCATION_IMPL_768_VALUE,
    SOURCE_LOCATION_IMPL_771_VALUE, SOURCE_LOCATION_IMPL_774_VALUE, SOURCE_LOCATION_IMPL_775_VALUE,
    SOURCE_LOCATION_IMPL_778_VALUE, SOURCE_LOCATION_IMPL_779_VALUE, SOURCE_LOCATION_IMPL_782_VALUE,
    SOURCE_LOCATION_IMPL_784_VALUE, SOURCE_LOCATION_IMPL_786_VALUE, SOURCE_LOCATION_IMPL_790_VALUE,
    SOURCE_LOCATION_IMPL_79_VALUE, SOURCE_LOCATION_IMPL_7_VALUE, SOURCE_LOCATION_IMPL_804_VALUE,
    SOURCE_LOCATION_IMPL_806_VALUE, SOURCE_LOCATION_IMPL_80_VALUE, SOURCE_LOCATION_IMPL_812_VALUE,
    SOURCE_LOCATION_IMPL_815_VALUE, SOURCE_LOCATION_IMPL_81_VALUE, SOURCE_LOCATION_IMPL_820_VALUE,
    SOURCE_LOCATION_IMPL_823_VALUE, SOURCE_LOCATION_IMPL_825_VALUE, SOURCE_LOCATION_IMPL_827_VALUE,
    SOURCE_LOCATION_IMPL_829_VALUE, SOURCE_LOCATION_IMPL_82_VALUE, SOURCE_LOCATION_IMPL_830_VALUE,
    SOURCE_LOCATION_IMPL_836_VALUE, SOURCE_LOCATION_IMPL_837_VALUE, SOURCE_LOCATION_IMPL_840_VALUE,
    SOURCE_LOCATION_IMPL_841_VALUE, SOURCE_LOCATION_IMPL_847_VALUE, SOURCE_LOCATION_IMPL_851_VALUE,
    SOURCE_LOCATION_IMPL_855_VALUE, SOURCE_LOCATION_IMPL_860_VALUE, SOURCE_LOCATION_IMPL_862_VALUE,
    SOURCE_LOCATION_IMPL_871_VALUE, SOURCE_LOCATION_IMPL_872_VALUE, SOURCE_LOCATION_IMPL_874_VALUE,
    SOURCE_LOCATION_IMPL_879_VALUE, SOURCE_LOCATION_IMPL_881_VALUE, SOURCE_LOCATION_IMPL_882_VALUE,
    SOURCE_LOCATION_IMPL_883_VALUE, SOURCE_LOCATION_IMPL_886_VALUE, SOURCE_LOCATION_IMPL_888_VALUE,
    SOURCE_LOCATION_IMPL_88_VALUE, SOURCE_LOCATION_IMPL_893_VALUE, SOURCE_LOCATION_IMPL_898_VALUE,
    SOURCE_LOCATION_IMPL_899_VALUE, SOURCE_LOCATION_IMPL_8_VALUE, SOURCE_LOCATION_IMPL_905_VALUE,
    SOURCE_LOCATION_IMPL_909_VALUE, SOURCE_LOCATION_IMPL_917_VALUE, SOURCE_LOCATION_IMPL_925_VALUE,
    SOURCE_LOCATION_IMPL_927_VALUE, SOURCE_LOCATION_IMPL_928_VALUE, SOURCE_LOCATION_IMPL_929_VALUE,
    SOURCE_LOCATION_IMPL_930_VALUE, SOURCE_LOCATION_IMPL_934_VALUE, SOURCE_LOCATION_IMPL_936_VALUE,
    SOURCE_LOCATION_IMPL_943_VALUE, SOURCE_LOCATION_IMPL_956_VALUE, SOURCE_LOCATION_IMPL_960_VALUE,
    SOURCE_LOCATION_IMPL_963_VALUE, SOURCE_LOCATION_IMPL_965_VALUE, SOURCE_LOCATION_IMPL_971_VALUE,
    SOURCE_LOCATION_IMPL_973_VALUE, SOURCE_LOCATION_IMPL_979_VALUE, SOURCE_LOCATION_IMPL_980_VALUE,
    SOURCE_LOCATION_IMPL_987_VALUE, SOURCE_LOCATION_IMPL_98_VALUE, SOURCE_LOCATION_IMPL_991_VALUE,
    SOURCE_LOCATION_IMPL_995_VALUE, SOURCE_LOCATION_IMPL_996_VALUE, SOURCE_LOCATION_IMPL_997_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_MAP,
    PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT, PHI_MACHINE_REPRESENTATION_OF_NAME,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubAssembler, ExpectedReceiverMode, GetOwnPropertyMode, HasPropertyLookupMode, LookupMode,
    SlackTrackingMode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, CloneObjectBaselineDescriptorParameterIndices,
    CloneObjectWithVectorDescriptorParameterIndices, DefineKeyedOwnBaselineDescriptorParameterIndices,
    DefineKeyedOwnDescriptorParameterIndices, DefineKeyedOwnWithVectorDescriptorParameterIndices,
    EnumeratedKeyedLoadBaselineDescriptorParameterIndices, EnumeratedKeyedLoadDescriptorParameterIndices,
    KeyedHasICBaselineDescriptorParameterIndices, KeyedHasICWithVectorDescriptorParameterIndices,
    KeyedLoadBaselineDescriptorParameterIndices, KeyedLoadDescriptorParameterIndices,
    KeyedLoadWithVectorDescriptorParameterIndices, LoadBaselineDescriptorParameterIndices,
    LoadDescriptorParameterIndices, LoadGlobalBaselineDescriptorParameterIndices, LoadGlobalDescriptorParameterIndices,
    LoadGlobalNoFeedbackDescriptorParameterIndices, LoadGlobalWithVectorDescriptorParameterIndices,
    LoadNoFeedbackDescriptorParameterIndices, LoadWithReceiverAndVectorDescriptorParameterIndices,
    LoadWithReceiverBaselineDescriptorParameterIndices, LoadWithVectorAndHandlerDescriptorParameterIndices,
    LoadWithVectorDescriptor, LoadWithVectorDescriptorParameterIndices, LookupBaselineDescriptorParameterIndices,
    LookupTrampolineDescriptorParameterIndices, LookupWithVectorDescriptorParameterIndices,
    StoreBaselineDescriptorParameterIndices, StoreDescriptorParameterIndices,
    StoreGlobalBaselineDescriptorParameterIndices, StoreGlobalDescriptorParameterIndices,
    StoreGlobalWithVectorDescriptorParameterIndices, StoreTransitionDescriptor,
    StoreWithVectorAndHandlerDescriptorParameterIndices, StoreWithVectorDescriptor,
    StoreWithVectorDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Float16RawBitsT, Float32T, Float64T, Int16T, Int32T, Int8T, IntPtrT, MachineRepresentationOf,
    MachineRepresentationOf_3, MachineTypeOf, MachineTypeOfObject, MachineTypeOfUnion, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T,
    RawPtrT, TNode, Uint16T, Uint32T, Uint8T, Word32T, WordT,
};
use crate::src::common::globals::{
    BranchHint, ContextMode, ConvertReceiverMode, DefineKeyedOwnPropertyFlag, GotoHint, PropertiesEnumerationMode,
    TAGGED_SIZE, TAGGED_SIZE_LOG2, TypedArrayAccessMode, TypeofMode,
};
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, MessageWithSourceLocation, TypedCodeAssemblerVariable, cast, cast_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind, StoreHandler, StoreHandlerKind};
use crate::src::ic::stub_cache::{StubCache, StubCacheEntry, StubCacheTable};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape, NumberDictionary};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackSlotKind, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, HashTable, ObjectHashTable};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, OnNonExistent, WriteBarrierMode};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind, PropertyLocation,
    Representation, RepresentationKind,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, JSAnyNotSmi, JSAnyOrSharedFunctionInfo, MaybeObject, Number, Union, UnionHeapObject,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::compiler::code_assembler::CodeAssemblerVariable, src::objects::property_details::MAX_NUMBER_OF_DESCRIPTORS,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AccessorAssembler, base: CodeStubAssembler);

impl AccessorAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldLocation {
    InObject,
    OutOfObject,
    NotSpecified,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Double,
    NonDouble,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICParameters {
    pub context: TNode<Context>,
    pub receiver: TNode<JSAny>,
    pub name: TNode<Object>,
    pub slot: TNode<TaggedIndex>,
    pub vector: TNode<HeapObject>,
    pub lookup_start_object: TNode<JSAny>,
    pub lookup_start_object_map: TNode<Map>,
    pub enum_index: optional_3<TNode<Smi>>,
    pub cache_type: optional_3<TNode<Object>>,
}

impl LoadICParameters {
    /// Use make_load_ic_parameters() helper to construct this object.
    #[inline]
    pub unsafe fn with_context(
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        name: TNode<Object>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        lookup_start_object: TNode<JSAny>,
        lookup_start_object_map: TNode<Map>,
        enum_index: optional_3<TNode<Smi>>,
        cache_type: optional_3<TNode<Object>>,
    ) -> Self {
        Self {
            context,
            receiver,
            name,
            slot,
            vector,
            lookup_start_object,
            lookup_start_object_map,
            enum_index,
            cache_type,
        }
    }

    #[inline]
    pub unsafe fn new(p: Ptr<Self>, unique_name: TNode<Object>) -> Self {
        Self {
            context: p.context,
            receiver: p.receiver,
            name: unique_name,
            slot: p.slot,
            vector: p.vector,
            lookup_start_object: p.lookup_start_object,
            lookup_start_object_map: p.lookup_start_object_map,
            enum_index: optional_3::new(),
            cache_type: optional_3::new(),
        }
    }

    #[inline]
    pub unsafe fn context(&self) -> TNode<Context> { self.context }

    #[inline]
    pub unsafe fn receiver(&self) -> TNode<JSAny> { self.receiver }

    #[inline]
    pub unsafe fn name(&self) -> TNode<Object> { self.name }

    #[inline]
    pub unsafe fn slot(&self) -> TNode<TaggedIndex> { self.slot }

    #[inline]
    pub unsafe fn vector(&self) -> TNode<HeapObject> { self.vector }

    #[inline]
    pub unsafe fn lookup_start_object(&self) -> TNode<JSAny> { self.lookup_start_object }

    #[inline]
    pub unsafe fn lookup_start_object_map(&self) -> TNode<Map> { self.lookup_start_object_map }

    #[inline]
    pub unsafe fn enum_index(&self) -> TNode<Smi> { *self.enum_index.deref() }

    #[inline]
    pub unsafe fn cache_type(&self) -> TNode<Object> { *self.cache_type.deref() }

    /// Usable in cases where the receiver and the lookup start object are
    /// expected to be the same, i.e., when "receiver != lookup_start_object"
    /// case is not supported or not expected by the surrounding code.
    #[inline]
    // DCHECK_EQ(receiver, lookup_start_object);
    pub unsafe fn receiver_and_lookup_start_object(&self) -> TNode<JSAny> { self.receiver }

    #[inline]
    // DCHECK_EQ(receiver, lookup_start_object);
    pub unsafe fn receiver_and_lookup_start_object_map(&self) -> TNode<Map> { self.lookup_start_object_map }

    /// This is useful for figuring out whether we know anything about receiver
    /// type. If |receiver| and |lookup_start_object| are different TNodes
    /// then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn is_load_super_ic(&self) -> bool {
        self.lookup_start_object.to_node_ptr() != self.receiver.to_node_ptr()
    }

    #[inline]
    pub unsafe fn is_enumerated_keyed_load(&self) -> bool { !eq(self.enum_index, NULLOPT) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyLoadICParameters {
    pub context: function_3<TNode<Context>>,
    pub receiver: TNode<JSAny>,
    pub name: function_3<TNode<Object>>,
    pub slot: function_3<TNode<TaggedIndex>>,
    pub vector: TNode<HeapObject>,
    pub lookup_start_object: optional_3<TNode<JSAny>>,
    pub lookup_start_object_map: optional_3<TNode<Map>>,
}

impl LazyLoadICParameters {
    /// Use LazyMakeLoadICParameters() helper to construct this object.
    #[inline]
    pub unsafe fn construct_with_context(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        receiver: TNode<JSAny>,
        name: Ptr<function_3<TNode<Object>>>,
        slot: Ptr<function_3<TNode<TaggedIndex>>>,
        vector: TNode<HeapObject>,
        lookup_start_object: optional_3<TNode<JSAny>>,
        lookup_start_object_map: optional_3<TNode<Map>>,
    ) {
        self.m().context = function_3::new_copy(context);
        self.m().receiver = receiver;
        self.m().name = function_3::new_copy(name);
        self.m().slot = function_3::new_copy(slot);
        self.m().vector = vector;
        self.m().lookup_start_object = lookup_start_object;
        self.m().lookup_start_object_map = lookup_start_object_map;
    }

    #[inline]
    pub unsafe fn construct(&self, p: Ptr<LoadICParameters>) {
        self.m().context = function_3::<TNode<Context>>::new();
        self.m().receiver = p.receiver();
        self.m().name = function_3::<TNode<Object>>::new();
        self.m().slot = function_3::<TNode<TaggedIndex>>::new();
        self.m().vector = p.vector();
        self.m().lookup_start_object = optional_3::from_value(p.lookup_start_object());
        self.m().lookup_start_object_map = optional_3::from_value(p.lookup_start_object_map());
        self.slot.assign_move_(Ptr::to(&mut AccessorAssemblerLazyLoadICParametersClosure { p }));
        self.context.assign_move_(Ptr::to(&mut AccessorAssemblerLazyLoadICParametersClosure_2 { p }));
        self.name.assign_move_(Ptr::to(&mut AccessorAssemblerLazyLoadICParametersClosure_3 { p }));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLazyLoadICParametersClosure {
    pub p: Ptr<LoadICParameters>,
}

impl AccessorAssemblerLazyLoadICParametersClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<TaggedIndex> { self.p.slot() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLazyLoadICParametersClosure_2 {
    pub p: Ptr<LoadICParameters>,
}

impl AccessorAssemblerLazyLoadICParametersClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Context> { self.p.context() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLazyLoadICParametersClosure_3 {
    pub p: Ptr<LoadICParameters>,
}

impl AccessorAssemblerLazyLoadICParametersClosure_3 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Object> { self.p.name() }
}

impl LazyLoadICParameters {
    #[inline]
    pub unsafe fn context(&self) -> TNode<Context> { self.context.call() }

    #[inline]
    pub unsafe fn receiver(&self) -> TNode<JSAny> { self.receiver }

    #[inline]
    pub unsafe fn name(&self) -> TNode<Object> { self.name.call() }

    #[inline]
    pub unsafe fn slot(&self) -> TNode<TaggedIndex> { self.slot.call() }

    #[inline]
    pub unsafe fn vector(&self) -> TNode<HeapObject> { self.vector }

    #[inline]
    pub unsafe fn lookup_start_object(&self) -> TNode<JSAny> { *self.lookup_start_object.value() }

    /// Usable in cases where the receiver and the lookup start object are
    /// expected to be the same, i.e., when "receiver != lookup_start_object"
    /// case is not supported or not expected by the surrounding code.
    #[inline]
    // DCHECK_EQ(receiver, lookup_start_object);
    pub unsafe fn receiver_and_lookup_start_object(&self) -> TNode<JSAny> { self.receiver }

    #[inline]
    // DCHECK_EQ(receiver, lookup_start_object);
    pub unsafe fn receiver_and_lookup_start_object_map(&self) -> TNode<Map> { *self.lookup_start_object_map.value() }

    /// This is useful for figuring out whether we know anything about receiver
    /// type. If |receiver| and |lookup_start_object| are different TNodes
    /// then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn is_load_super_ic(&self) -> bool { ne(self.lookup_start_object.p(), self.receiver.p()) }
}

impl rt::Destroy for LazyLoadICParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyLoadICParameters) { LazyLoadICParameters::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreICMode {
    /// TODO(v8:12548): rename to DefineKeyedOwnInLiteral
    Default,
    DefineNamedOwn,
    /// Initializing store inside a literal; does not invalidate constness.
    DefineNamedOwnInLiteral,
    DefineKeyedOwn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreICParameters {
    pub context: TNode<Context>,
    pub receiver: TNode<JSAny>,
    pub receiver_map: TNode<Map>,
    pub name: TNode<Object>,
    pub value: TNode<Object>,
    pub flags: optional_3<TNode<Smi>>,
    pub slot: TNode<TaggedIndex>,
    pub vector: TNode<HeapObject>,
    pub mode: StoreICMode,
}

impl StoreICParameters {
    #[inline]
    pub unsafe fn new(
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        receiver_map: TNode<Map>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: optional_3<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: StoreICMode,
    ) -> Self {
        Self { context, receiver, receiver_map, name, value, flags, slot, vector, mode }
    }

    #[inline]
    pub unsafe fn context(&self) -> TNode<Context> { self.context }

    #[inline]
    // DCHECK(receiver);
    pub unsafe fn receiver(&self) -> TNode<JSAny> { self.receiver }

    #[inline]
    // DCHECK(receiver_map);
    pub unsafe fn receiver_map(&self) -> TNode<Map> { self.receiver_map }

    #[inline]
    pub unsafe fn name(&self) -> TNode<Object> { self.name }

    #[inline]
    pub unsafe fn value(&self) -> TNode<Object> { self.value }

    #[inline]
    pub unsafe fn flags(&self) -> TNode<Smi> { *self.flags.value() }

    #[inline]
    pub unsafe fn slot(&self) -> TNode<TaggedIndex> { self.slot }

    #[inline]
    pub unsafe fn vector(&self) -> TNode<HeapObject> { self.vector }

    /// These two are for the CSA code shared between LoadIC and StoreIC.
    #[inline]
    pub unsafe fn lookup_start_object(&self) -> TNode<Object> { TNode::from_t_node_js_any(self.receiver()) }

    #[inline]
    pub unsafe fn mode(&self) -> StoreICMode { self.mode }

    #[inline]
    pub unsafe fn is_define_named_own(&self) -> bool { matches!(self.mode, StoreICMode::DefineNamedOwn) }

    #[inline]
    pub unsafe fn is_define_named_own_in_literal(&self) -> bool {
        matches!(self.mode, StoreICMode::DefineNamedOwnInLiteral)
    }

    #[inline]
    pub unsafe fn is_any_define_named_own(&self) -> bool {
        self.is_define_named_own() || self.is_define_named_own_in_literal()
    }

    #[inline]
    pub unsafe fn is_define_keyed_own(&self) -> bool { matches!(self.mode, StoreICMode::DefineKeyedOwn) }

    #[inline]
    pub unsafe fn is_any_define_own(&self) -> bool {
        self.is_define_named_own() || self.is_define_named_own_in_literal() || self.is_define_keyed_own()
    }

    #[inline]
    pub unsafe fn stub_cache(&self, isolate: Ptr<Isolate>) -> Ptr<StubCache> {
        if self.is_any_define_own() { isolate.define_own_stub_cache() } else { isolate.store_stub_cache() }
    }

    #[inline]
    pub unsafe fn with_name(&self, name: TNode<Object>) -> Self {
        Self::new(
            self.context,
            self.receiver,
            self.receiver_map,
            name,
            self.value,
            self.flags,
            self.slot,
            self.vector,
            self.mode,
        )
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadAccessMode {
    Load,
    Has,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ICMode {
    NonGlobalIC,
    GlobalIC,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElementSupport {
    OnlyProperties,
    SupportElements,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreTransitionMapFlags {
    DontCheckPrototypeValidity = 0,
    CheckPrototypeValidity = 1 << 0,
    ValidateTransitionHandler = 1 << 1,
    StoreTransitionMapFlagsMask,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessorAssemblerUseStubCache {
    UseStubCache,
    DontUseStubCache,
}

impl AccessorAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub const NOT_SPECIFIED_FIELD_INDEX: i32 = -1;

    #[inline]
    pub unsafe fn stub_cache_primary_offset_for_testing(&self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        self.stub_cache_primary_offset(name, map)
    }

    #[inline]
    pub unsafe fn stub_cache_secondary_offset_for_testing(&self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        self.stub_cache_secondary_offset(name, map)
    }
}

impl LazyLoadICParameters {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.slot.destroy();
        self.name.destroy();
        self.context.destroy();
    }
}

impl AccessorAssembler {
    /// Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn make_load_ic_parameters(
        &self,
        context: TNode<Context>,
        mut receiver: TNode<JSAny>,
        name: TNode<Object>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        maybe_lookup_start_object: optional_3<TNode<JSAny>>,
        enum_index: optional_3<TNode<Smi>>,
        cache_type: optional_3<TNode<Object>>,
    ) -> LoadICParameters {
        let mut lookup_start_object = TNode::<JSAny>::new();
        let mut lookup_start_object_map = TNode::<Map>::new();
        if maybe_lookup_start_object.to_bool() {
            // Don't pass maybe_lookup_start_object in such a case.
            // DCHECK_NE(receiver, maybe_lookup_start_object.value());
            let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(
                *maybe_lookup_start_object.value_mut(),
            ));
            Ptr::to(&mut tie_with_2_args(lookup_start_object.p(), lookup_start_object_map.p()))
                .assign_move::<TNode<Map>, _>(t.p());
        } else {
            // "Lookup start object is receiver" case.
            let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(receiver));
            Ptr::to(&mut tie_with_2_args(lookup_start_object.p(), lookup_start_object_map.p()))
                .assign_move::<TNode<Map>, _>(t.p());
            receiver = lookup_start_object;
        }
        LoadICParameters::with_context(
            context,
            receiver,
            name,
            slot,
            vector,
            lookup_start_object,
            lookup_start_object_map,
            enum_index,
            cache_type,
        )
    }

    /// Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn make_lazy_load_ic_parameters(
        &self,
        ret: Ptr<LazyLoadICParameters>,
        context: Ptr<function_3<TNode<Context>>>,
        mut receiver: TNode<JSAny>,
        name: Ptr<function_3<TNode<Object>>>,
        slot: Ptr<function_3<TNode<TaggedIndex>>>,
        vector: TNode<HeapObject>,
        maybe_lookup_start_object: optional_3<TNode<JSAny>>,
    ) {
        let mut lookup_start_object = TNode::<JSAny>::new();
        let mut lookup_start_object_map = TNode::<Map>::new();
        if maybe_lookup_start_object.to_bool() {
            // Don't pass maybe_lookup_start_object in such a case.
            // DCHECK_NE(receiver, maybe_lookup_start_object.value());
            let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(
                *maybe_lookup_start_object.value_mut(),
            ));
            Ptr::to(&mut tie_with_2_args(lookup_start_object.p(), lookup_start_object_map.p()))
                .assign_move::<TNode<Map>, _>(t.p());
        } else {
            // "Lookup start object is receiver" case.
            let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(receiver));
            Ptr::to(&mut tie_with_2_args(lookup_start_object.p(), lookup_start_object_map.p()))
                .assign_move::<TNode<Map>, _>(t.p());
            receiver = lookup_start_object;
        }
        ret.construct_with_context(
            Ptr::to(&mut rt::scoped(function_3::new_copy(context)).0),
            receiver,
            Ptr::to(&mut rt::scoped(function_3::new_copy(name)).0),
            Ptr::to(&mut rt::scoped(function_3::new_copy(slot)).0),
            vector,
            optional_3::from_value_2(lookup_start_object),
            optional_3::from_value_2(lookup_start_object_map),
        );
    }

    /// Sanitizes receiver and creates the parameters object.
    #[inline]
    pub unsafe fn make_store_ic_parameters(
        &self,
        context: TNode<Context>,
        maybe_receiver: optional_3<TNode<JSAny>>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: optional_3<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: StoreICMode,
    ) -> StoreICParameters {
        let mut receiver = TNode::<JSAny>::new();
        let mut receiver_map = TNode::<Map>::new();
        if maybe_receiver.to_bool() {
            let mut t =
                self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(*maybe_receiver.value_mut()));
            Ptr::to(&mut tie_with_2_args(receiver.p(), receiver_map.p())).assign_move::<TNode<Map>, _>(t.p());
        }
        StoreICParameters::new(context, receiver, receiver_map, name, value, flags, slot, vector, mode)
    }

    /// This constructor is for the cases when a receiver is known to be not
    /// a Smi and thus it does not require receiver sanitation.
    #[inline]
    pub unsafe fn make_store_ic_parameters_js_any_not_smi(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAnyNotSmi>,
        receiver_map: TNode<Map>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: optional_3<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: StoreICMode,
    ) -> StoreICParameters {
        StoreICParameters::new(
            context,
            TNode::from_t_node_js_any_not_smi(receiver),
            receiver_map,
            name,
            value,
            flags,
            slot,
            vector,
            mode,
        )
    }
}

impl StoreTransitionMapFlags {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::StoreTransitionMapFlagsMask as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl rt::Destroy for AccessorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorAssembler) { AccessorAssembler::destroy(&*this) }
}

/// Abstraction over direct and indirect exit points. Direct exits correspond to
/// tailcalls and Return, while indirect exits store the result in a variable
/// and then jump to an exit label.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitPoint {
    pub asm: Ptr<CodeStubAssembler>,
    pub indirect_return_handler: function<*const __policy_storage, *mut TNode<Object>>,
}

impl ExitPoint {
    #[inline]
    pub unsafe fn destroy(&self) { self.indirect_return_handler.destroy(); }

    #[inline]
    pub unsafe fn new(assembler: Ptr<CodeStubAssembler>) -> Self {
        Self::with_indirect_return_handler(
            assembler,
            Ptr::to(
                &mut rt::scoped(function::<*const __policy_storage, *mut TNode<Object>>::from_ptrrtcvoid(Ptr::null()))
                    .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn with_indirect_return_handler(
        assembler: Ptr<CodeStubAssembler>,
        indirect_return_handler: Ptr<function<*const __policy_storage, *mut TNode<Object>>>,
    ) -> Self {
        Self { asm: assembler, indirect_return_handler: function::new_copy(indirect_return_handler) }
    }

    #[inline]
    pub unsafe fn with_out(
        assembler: Ptr<CodeStubAssembler>,
        out: Ptr<CodeAssemblerLabel>,
        var_result: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) -> Self {
        rt::dcheck!(!out.is_null() == !var_result.is_null());
        rt::object!(
            function<*const __policy_storage, *mut TNode<Object>>,
            t = function::<*const __policy_storage, *mut TNode<Object>>::construct::<ExitPointClosure>(
                ExitPointClosure { var_result, assembler, out }
            )
        );
        Self::with_indirect_return_handler(assembler, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitPointClosure {
    pub var_result: Ptr<TypedCodeAssemblerVariable<Object>>,
    pub assembler: Ptr<CodeStubAssembler>,
    pub out: Ptr<CodeAssemblerLabel>,
}

impl ExitPointClosure {
    #[inline]
    pub unsafe fn call(&self, result: TNode<Object>) {
        self.var_result.assign(result);
        self.assembler.goto(self.out);
    }
}

impl ExitPoint {
    #[inline]
    pub unsafe fn return_call_runtime_heap_object(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Name>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<Smi>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_runtime_with_4_args_2::<Name, TaggedIndex, HeapObject, Smi>(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            );
        } else {
            self.indirect_return_handler.call_2(
                self.asm.call_runtime_with_4_args_2::<Object, Name, TaggedIndex, HeapObject, Smi>(
                    function,
                    TNode::from_t_node_context(context),
                    args,
                    args_2,
                    args_3,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_js_any(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Smi>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_runtime_js_any_object(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_runtime_object_function_id_object::<JSAny, Smi>(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_t_node<T: Copy, U: Copy, V: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) where
        CodeAssembler:
            TailCallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>> + CallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>>,
    {
        if self.is_direct() {
            <CodeAssembler as TailCallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>>>::tail_call_runtime(
                &self.asm,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_2,
                args_3,
            );
        } else {
            self.indirect_return_handler.call_2(<CodeAssembler as CallRuntime<
                T,
                U,
                V,
                TNode<T>,
                TNode<U>,
                TNode<V>,
            >>::call_runtime(
                &self.asm,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_2,
                args_3,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<TaggedIndex>,
        args_4: TNode<T>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        if self.is_direct() {
            CodeAssembler::tail_call_runtime::<JSAny, TaggedIndex, T>(
                &self.asm,
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_runtime_object_function_id_js_any::<T>(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_builtin_with_2_args<T: Copy, U: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_builtin_with_2_args::<T, U>(builtin, TNode::from_t_node_context(context), args, args_2);
        } else {
            self.indirect_return_handler.call_2(self.asm.call_builtin_with_2_args::<Object, T, U>(
                builtin,
                TNode::from_t_node_context(context),
                args,
                args_2,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_builtin_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_builtin_with_3_args::<T, U, V>(
                builtin,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_builtin_with_3_args::<Object, T, U, V>(
                builtin,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_builtin_with_4_args<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_builtin_with_4_args::<T, U, V, W>(
                builtin,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_builtin_with_4_args::<Object, T, U, V, W>(
                builtin,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_object_object(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<HeapObject>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_runtime_object_interceptor_info_js_any(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_runtime_js_any_interceptor_info(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_context(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Object>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_runtime_with_arg(function, TNode::from_t_node_context(context), args);
        } else {
            self.indirect_return_handler.call_2(self.asm.call_runtime_with_arg::<Object>(
                function,
                TNode::from_t_node_context(context),
                args,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_function_id(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_runtime_function_id::<JSAny>(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_runtime_object_t_node::<Object, JSAny>(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_object_js_any(
        &self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_runtime_object_tagged_index(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        } else {
            self.indirect_return_handler.call_2(self.asm.call_runtime_js_any_tagged_index(
                function,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            ));
        }
    }

    #[inline]
    pub unsafe fn return_call_stub(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Context>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<TaggedIndex>,
        args_4: TNode<HeapObject>,
    ) {
        if self.is_direct() {
            self.asm.tail_call_stub_with_4_args::<JSAny, Object, TaggedIndex, HeapObject>(
                descriptor,
                target,
                TNode::from_t_node_context(context),
                args,
                args_2,
                args_3,
                args_4,
            );
        } else {
            self.indirect_return_handler.call_2(
                self.asm.call_stub_with_4_args::<Object, JSAny, Object, TaggedIndex, HeapObject>(
                    descriptor,
                    target,
                    TNode::from_t_node_context(context),
                    args,
                    args_2,
                    args_3,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_(&self, result: TNode<Object>) {
        if self.is_direct() {
            self.asm.return_(result);
        } else {
            self.indirect_return_handler.call_2(result);
        }
    }

    #[inline]
    pub unsafe fn is_direct(&self) -> bool { !self.indirect_return_handler.to_bool() }
}

impl rt::Destroy for ExitPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExitPoint) { ExitPoint::destroy(&*this) }
}

pub trait CallRuntime<T, U, V, TArgs0, TArgs1, TArgs2>: Sized {
    unsafe fn call_runtime(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TArgs0,
        args_2: TArgs1,
        args_3: TArgs2,
    ) -> TNode<Object>;
}

pub trait TailCallRuntime<T, U, V, TArgs0, TArgs1, TArgs2>: Sized {
    unsafe fn tail_call_runtime(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TArgs0,
        args_2: TArgs1,
        args_3: TArgs2,
    );
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessorAssemblerStubCacheTable {
    Primary,
    Secondary,
}

impl AccessorAssembler {
    /// Loads dataX field from the DataHandler object.
    pub unsafe fn load_handler_data_field(
        &self,
        handler: TNode<DataHandler>,
        mut data_index: i32,
    ) -> TNode<MaybeObject> {
        // data_index is 1-indexed, so subtract one to make it 0-indexed.
        data_index = data_index.wrapping_sub(1);
        check_ge!(data_index, 0, c"data_index >= 0");
        check_lt!(data_index, 5, c"data_index < 5");
        let offset = DataHandler::offset_of(data_index);
        self.load_maybe_weak_object_field(TNode::<HeapObject>::from_t_node_data_handler(handler), offset)
    }

    // IC dispatcher behavior.

    /// Checks monomorphic case. Returns {feedback} entry of the vector.
    pub unsafe fn try_monomorphic_case(
        &self,
        slot: TNode<TaggedIndex>,
        vector: TNode<FeedbackVector>,
        weak_lookup_start_object_map: TNode<HeapObjectReference>,
        if_handler: Ptr<CodeAssemblerLabel>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_miss: Ptr<CodeAssemblerLabel>,
    ) -> TNode<HeapObjectReference> {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"TryMonomorphicCase".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1747_VALUE.p() }),
        ));
        rt::dcheck!(matches!(CodeAssemblerVariable::rep(&*var_handler), MachineRepresentation::Tagged));
        // TODO(ishell): add helper class that hides offset computations for a series
        // of loads.
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET - HEAP_OBJECT_TAG;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = self.element_offset_from_index_tagged_index(slot, ElementsKind::HOLEY_ELEMENTS, 0);
        let feedback = cast!(
            self,
            self.load_with_offset::<MaybeObject, MachineTypeOfUnion<MaybeObject>>(
                vector.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_add(offset, self.int_ptr_constant(header_size as isize)))
            ),
            MaybeObject,
            HeapObjectReference
        );
        // Try to quickly handle the monomorphic case without knowing for sure
        // if we have a weak reference in feedback.
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_heap_object_reference(weak_lookup_start_object_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1183_VALUE.p() }),
            )),
            if_miss,
            GotoHint::None,
        );
        let handler = self.unchecked_cast::<MaybeObject>(self.load_machine_type_with_offset(
            MachineType::AnyTagged(),
            vector.to_node_ptr(),
            self.int_ptr_add(offset, self.int_ptr_constant((header_size + TAGGED_SIZE) as isize)).to_node_ptr(),
        ));
        var_handler.assign(handler);
        self.goto(if_handler);
        feedback
    }

    pub unsafe fn handle_polymorphic_case(
        &self,
        weak_lookup_start_object_map: TNode<HeapObjectReference>,
        feedback: TNode<WeakFixedArray>,
        if_handler: Ptr<CodeAssemblerLabel>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_miss: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"HandlePolymorphicCase".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_886_VALUE.p() }),
        ));
        rt::dcheck!(matches!(CodeAssemblerVariable::rep(&*var_handler), MachineRepresentation::Tagged));
        // Iterate {feedback} array.
        let entry_size: i32 = 2;
        // Load the {feedback} array length.
        let length = self.signed(TNode::from_t_node_uint32_t(self.load_weak_fixed_array_length_as_uint32(feedback)));
        // This is a hand-crafted loop that iterates backwards and only compares
        // against zero at the end, since we already know that we will have at least a
        // single entry in the {feedback} array anyways.
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_index =
                TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(self.int32_sub(length, self.int32_constant(entry_size)), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_next =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        let index = self.change_positive_int32_to_int_ptr(var_index.value());
        let maybe_cached_map = self.load_weak_fixed_array_element(feedback, index, 0);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_maybe_object(maybe_cached_map),
                TNode::from_t_node_heap_object_reference(weak_lookup_start_object_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_109_VALUE.p() }),
            )),
            loop_next,
            GotoHint::None,
        );
        // Found, now call handler.
        let handler = self.load_weak_fixed_array_element(feedback, index, TAGGED_SIZE);
        var_handler.assign(handler);
        self.goto(if_handler);
        self.bind(loop_next);
        var_index.assign(self.int32_sub(var_index.value(), self.int32_constant(entry_size)));
        self.branch_integral_t(
            TNode::from_t_node(self.int32_greater_than_or_equal(
                TNode::from_t_node_int32_t(var_index.value()),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            loop_,
            if_miss,
            BranchHint::None,
        );
    }

    pub unsafe fn try_homomorphic_case(
        &self,
        lookup_start_object: TNode<Object>,
        lookup_start_object_map: TNode<Map>,
        name: TNode<Name>,
        vector: TNode<Object>,
        slot: TNode<TaggedIndex>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
    ) {
        // Check if feedback is WeakHomomorphicFixedArray.
        let feedback =
            self.load_feedback_vector_slot::<TaggedIndex>(cast!(self, vector, Object, FeedbackVector), slot, 0);
        // We assume the caller (load_ic_noninlined) has checked that feedback is a
        // WeakHomomorphicFixedArray.
        let array = cast!(self, feedback, MaybeObject, WeakHomomorphicFixedArray);
        let handler = cast!(
            self,
            self.load_feedback_vector_slot::<TaggedIndex>(
                cast!(self, vector, Object, FeedbackVector),
                slot,
                TAGGED_SIZE
            ),
            MaybeObject,
            Smi
        );
        rt::object!(
            execute_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Look up in map cache.
        // TODO(leszeks): Could avoid this lookup by fixing the length at build time.
        let length =
            self.load_weak_fixed_array_length_as_uint32(self.reinterpret_cast::<WeakFixedArray>(array.to_node_ptr()));
        // Hash: (map_ptr >> TAGGED_SIZE_LOG2) % length
        // We assume length is power of 2.
        let map_intptr = self.bitcast_tagged_to_word(TNode::from_t_node_map(lookup_start_object_map));
        let hash = self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(
            self.word_sar(map_intptr, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(TAGGED_SIZE_LOG2 as isize))),
        )));
        // TODO(leszeks): Could avoid this subtraction by fixing the length at build
        // time.
        let cache_index = self.word32_and_2_word32_ts(
            TNode::from_t_node_uint32_t(hash),
            self.int32_sub_word32_t(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_int32_t(self.int32_constant(1)),
            ),
        );
        let cache_index_intptr =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(cache_index)));
        // Check if the cached map matches, and if it does, go immediately to handler
        // execution.
        let element = self.load_weak_fixed_array_element(
            self.reinterpret_cast::<WeakFixedArray>(array.to_node_ptr()),
            cache_index_intptr,
            0,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_maybe_object(element),
                TNode::from_t_node_heap_object_weak(self.make_weak(TNode::from_t_node_map(lookup_start_object_map))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1115_VALUE.p() }),
            )),
            execute_handler,
            GotoHint::None,
        );
        let handler_value = self.smi_to_int32(handler);
        // Decode handler info needed for execution/checks.
        let descriptor_index = self
            .decode_word32::<{ BIT_FIELD_SHIFT_19 }, { BitField::<u32, 19, 11, u32>::MASK_U32 }>(
                TNode::from_t_node_int32_t(handler_value),
            );
        // Special handling for special descriptor index values.
        // TODO(leszeks): Make this a single check or a different IC type.
        rt::object!(
            if_array_len =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_string_len =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.is_equal_in_word32::<u32, { BitField::<u32, 19, 11, u32>::MASK_U32 }, 19, 11, { BitField::<u32, 19, 11, u32>::MAX }, { BIT_FIELD_SHIFT_19 }>(TNode::from_t_node_int32_t(handler_value), LoadHandler::ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX)), if_array_len, GotoHint::None);
        // Fallback checks -- decode the handler, and validate against the incoming
        // map's descriptor array.

        // Only field handlers are supported, this is ensured in ic.cc
        // Check that the descriptor index is in-bounds. This will also miss for
        // dictionary maps.
        self.goto_if_not(
            TNode::from_t_node(self.uint32_less_than(
                TNode::from_t_node_uint32_t(descriptor_index),
                TNode::from_t_node_int32_t(self.load_number_of_own_descriptors(lookup_start_object_map)),
            )),
            miss,
            GotoHint::None,
        );
        // Reject special receivers. Access checks and named interceptors imply
        // special receiver.
        self.goto_if(TNode::from_t_node(self.is_special_receiver_map(lookup_start_object_map)), miss, GotoHint::None);
        // Load the descriptor at the index and verify that the key matches the
        // loaded name.
        let descriptors = self.load_map_descriptors(lookup_start_object_map);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_name(self.load_key_by_descriptor_entry(
                    descriptors,
                    self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                        self.change_uint32_to_word(TNode::from_t_node_uint32_t(descriptor_index)),
                    )),
                )),
                TNode::from_t_node_name(name),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2019_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        // Load the descriptor details and verify it against the handler.
        let entry = self.load_details_by_descriptor_entry(
            descriptors,
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_uint32_t(descriptor_index)),
            )),
        );
        // Check that this is indeed a data field.
        self.goto_if_not(
            TNode::from_t_node(self.are_equal_in_word32(
                TNode::from_t_node_uint32_t(entry),
                PropertyKind::Data,
                PropertyLocation::Field,
            )),
            miss,
            GotoHint::None,
        );
        // Check is_double flag.
        let is_double =
            self.is_set_word32::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(handler_value));
        let repr_is_double = self.is_equal_in_word32::<u32, { BitField::<u32, 6, 3, u32>::MASK_U32 }, 6, 3, { BitField::<u32, 6, 3, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(TNode::from_t_node_uint32_t(entry), RepresentationKind::Double as u32);
        self.goto_if(
            TNode::from_t_node(
                self.word32_not_equal(TNode::from_t_node(repr_is_double), TNode::from_t_node(is_double)),
            ),
            miss,
            GotoHint::None,
        );
        // Check is_inbobject flag and field offset. These are carefully structured
        // so that they have the same (shifted) mask in both the handler and
        // property details, so that we can compare them both with a single compare.
        let load_handler_mask = (<BitField<bool, 17, 1>>::MASK_BOOL | BitField::<u32, 6, 11, u32>::MASK_U32) as i32;
        let details_mask = (<BitField<bool, 30, 1>>::MASK_BOOL | <BitField<u16, 19, 11>>::MASK_U16) as i32;
        // We only need to shift one of the values, whichever has the higher shift.
        let load_handler_shift: i32 = 0;
        let details_shift: i32 = 13;
        // Make sure that the masks are actually the same after shifting, in both
        // shift directions.
        let inobject_and_offset = TNode::<Word32T>::from_t_node_uint32_t(self.decode_word32_with_shift(
            TNode::from_t_node_int32_t(handler_value),
            load_handler_shift as u32,
            load_handler_mask as u32,
        ));
        let details_inobject_and_offset = TNode::<Word32T>::from_t_node_uint32_t(self.decode_word32_with_shift(
            TNode::from_t_node_uint32_t(entry),
            details_shift as u32,
            details_mask as u32,
        ));
        self.goto_if(
            TNode::from_t_node(self.word32_not_equal(details_inobject_and_offset, inobject_and_offset)),
            miss,
            GotoHint::None,
        );
        // Update Cache: Overwrite at hash.
        self.store_weak_fixed_array_element(
            self.reinterpret_cast::<WeakFixedArray>(array.to_node_ptr()),
            cache_index_intptr,
            TNode::from_t_node_heap_object_weak(self.make_weak(TNode::from_t_node_map(lookup_start_object_map))),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.goto(execute_handler);
        // 3. Execute.
        self.bind(execute_handler);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Float64T>,
                var_double_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                rebox_double =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.handle_load_field(
                cast!(self, lookup_start_object, Object, JSObject),
                TNode::from_t_node_int32_t(handler_value),
                var_double_value,
                rebox_double,
                miss,
                exit_point,
            );
            self.bind(rebox_double);
            exit_point.return_(TNode::from_t_node_heap_number(
                self.allocate_heap_number_with_value(var_double_value.value()),
            ));
        }
        self.bind(if_array_len);
        self.goto_if_not(TNode::from_t_node(self.is_js_array_map(lookup_start_object_map)), miss, GotoHint::None);
        exit_point.return_(TNode::from_t_node_number(
            self.base_torque_generated_exported_macros_assembler.LoadJSArrayLength(cast!(
                self,
                lookup_start_object,
                Object,
                JSArray
            )),
        ));
    }

    pub unsafe fn try_mega_dom_case(
        &self,
        caller_context: TNode<Context>,
        lookup_start_object: TNode<Object>,
        lookup_start_object_map: TNode<Map>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        vector: TNode<Object>,
        slot: TNode<TaggedIndex>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
    ) {
        // Check if the receiver is a JS_API_OBJECT
        self.goto_if_not(TNode::from_t_node(self.is_js_api_object_map(lookup_start_object_map)), miss, GotoHint::None);
        // Check if receiver requires access check
        self.goto_if(
            TNode::from_t_node(self.is_set_word32_2::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(
                TNode::from_t_node_int32_t(self.load_map_bit_field(lookup_start_object_map)),
            )),
            miss,
            GotoHint::None,
        );
        // In some cases, we load the
        let handler: TNode<MegaDomHandler> = if var_handler.is_bound() {
            cast!(self, var_handler.value(), MaybeObject, MegaDomHandler)
        } else {
            let maybe_handler = self.load_feedback_vector_slot::<TaggedIndex>(
                cast!(self, vector, Object, FeedbackVector),
                slot,
                TAGGED_SIZE,
            );
            cast!(self, maybe_handler, MaybeObject, MegaDomHandler)
        };
        // Check if dom protector cell is still valid
        self.goto_if(TNode::from_t_node(self.is_mega_dom_protector_cell_invalid()), miss, GotoHint::None);
        // Load the getter
        let maybe_getter = TNode::<MaybeObject>::from_t_node_heap_object_union_heap_object(
            self.base_torque_generated_exported_macros_assembler.LoadMegaDomHandlerAccessor(handler),
        );
        let getter = cast!(
            self,
            self.get_heap_object_assume_weak_with_if_cleared(maybe_getter, miss),
            HeapObject,
            FunctionTemplateInfo
        );
        // Load the accessor context
        let maybe_context = TNode::<MaybeObject>::from_t_node_heap_object_union_heap_object(
            self.base_torque_generated_exported_macros_assembler.LoadMegaDomHandlerContext(handler),
        );
        let context =
            cast!(self, self.get_heap_object_assume_weak_with_if_cleared(maybe_context, miss), HeapObject, Context);
        // TODO(gsathya): This builtin throws an exception on interface check fail but
        // we should miss to the runtime.
        exit_point.return_(self.call_builtin_with_4_args::<Object, FunctionTemplateInfo, Int32T, Context, Object>(
            builtin::CallFunctionTemplate_Generic,
            TNode::from_t_node_context(context),
            getter,
            self.int32_constant(1),
            caller_context,
            lookup_start_object,
        ));
    }

    pub unsafe fn try_enumerated_keyed_load(
        &self,
        p: Ptr<LoadICParameters>,
        lookup_start_object_map: TNode<Map>,
        exit_point: Ptr<ExitPoint>,
    ) {
        if !p.is_enumerated_keyed_load() {
            return;
        }
        rt::object!(
            no_enum_cache =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // |p->cache_type()| comes from the outer loop's for_in state.
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(p.cache_type()),
                TNode::from_t_node_map(lookup_start_object_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1486_VALUE.p() }),
            )),
            no_enum_cache,
            GotoHint::None,
        );
        // Use field index in EnumCache.
        let descriptors = self.load_map_descriptors(lookup_start_object_map);
        let enum_cache = self.load_object_field_as::<EnumCache, MachineTypeOf_2<EnumCache>>(
            TNode::from_t_node_descriptor_array(descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let enum_keys = self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_enum_cache(enum_cache),
            offset_of!(EnumCache, keys) as i32,
        );
        // |p->enum_index()| comes from the outer loop's for_in state.
        let key = self.load_fixed_array_element_t_node::<Smi>(enum_keys, p.enum_index(), 0, CheckBounds::Always);
        // Check if |p->name()| matches the key in enum cache. |p->name()| is the
        // "each" variable of a for-in loop, but it can be modified by debugger or
        // other bytecodes.
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(key),
                TNode::from_t_node_object(p.name()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1987_VALUE.p() }),
            )),
            no_enum_cache,
            GotoHint::None,
        );
        let enum_indices = self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_enum_cache(enum_cache),
            offset_of!(EnumCache, indices) as i32,
        );
        // Check if we have enum indices available.
        self.goto_if(
            TNode::from_t_node(self.is_empty_fixed_array(
                TNode::from_t_node_fixed_array(enum_indices),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_812_VALUE.p() }),
            )),
            no_enum_cache,
            GotoHint::None,
        );
        let mut field_index = self.smi_to_int32(cast!(
            self,
            self.load_fixed_array_element_t_node::<Smi>(enum_indices, p.enum_index(), 0, CheckBounds::Always),
            Object,
            Smi
        ));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_double = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                result.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if field is a mutable double field.
        let is_mutable_double_field_mask: u32 = 1;
        self.goto_if(
            TNode::from_t_node(
                self.is_set_word32_with_mask(TNode::from_t_node_int32_t(field_index), is_mutable_double_field_mask),
            ),
            if_double,
            GotoHint::None,
        );
        let zero = self.int32_constant(0);
        {
            rt::object!(
                if_outofobject =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // Check if field is in-object or out-of-object.
            self.goto_if(
                TNode::from_t_node(
                    self.int32_less_than(TNode::from_t_node_int32_t(field_index), TNode::from_t_node_int32_t(zero)),
                ),
                if_outofobject,
                GotoHint::None,
            );
            // The field is located in the {object} itself.
            let offset = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
                TNode::from_t_node_int32_t(self.int32_add(
                    self.word32_shl(field_index, self.int32_constant(TAGGED_SIZE_LOG2 - 1)),
                    self.int32_constant(JSObject::HEADER_SIZE),
                )),
            )));
            result.assign(self.load_object_field_int_ptr_t(
                cast!(self, p.receiver_and_lookup_start_object(), JSAny, HeapObject),
                offset,
            ));
            self.goto(done);
            // The field is located in the properties backing store of {object}.
            // The {index} is equal to the negated out of property index plus 1.
            self.bind(if_outofobject);
            let properties = cast!(
                self,
                self.load_fast_properties(cast!(self, p.receiver_and_lookup_start_object(), JSAny, JSReceiver), true),
                HeapObject,
                PropertyArray
            );
            let offset = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
                TNode::from_t_node_int32_t(self.int32_add(
                    self.word32_shl(self.int32_sub(zero, field_index), self.int32_constant(TAGGED_SIZE_LOG2 - 1)),
                    self.int32_constant(FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE)),
                )),
            )));
            result.assign(self.load_object_field_int_ptr_t(TNode::from_t_node_property_array(properties), offset));
            self.goto(done);
        }
        // The field is a Double field, either unboxed in the object on 64-bit
        // architectures, or a mutable HeapNumber.
        self.bind(if_double);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                field = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                loaded_field = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    field.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_outofobject =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            field_index = self.word32_sar(field_index, self.int32_constant(1));
            // Check if field is in-object or out-of-object.
            self.goto_if(
                TNode::from_t_node(
                    self.int32_less_than(TNode::from_t_node_int32_t(field_index), TNode::from_t_node_int32_t(zero)),
                ),
                if_outofobject,
                GotoHint::None,
            );
            // The field is located in the {object} itself.
            let offset = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
                TNode::from_t_node_int32_t(self.int32_add(
                    self.word32_shl(field_index, self.int32_constant(TAGGED_SIZE_LOG2)),
                    self.int32_constant(JSObject::HEADER_SIZE),
                )),
            )));
            field.assign(self.load_object_field_int_ptr_t(
                cast!(self, p.receiver_and_lookup_start_object(), JSAny, HeapObject),
                offset,
            ));
            self.goto(loaded_field);
            self.bind(if_outofobject);
            let properties = cast!(
                self,
                self.load_fast_properties(cast!(self, p.receiver_and_lookup_start_object(), JSAny, JSReceiver), true),
                HeapObject,
                PropertyArray
            );
            let offset = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
                TNode::from_t_node_int32_t(self.int32_add(
                    self.word32_shl(self.int32_sub(zero, field_index), self.int32_constant(TAGGED_SIZE_LOG2)),
                    self.int32_constant(FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE)),
                )),
            )));
            field.assign(self.load_object_field_int_ptr_t(TNode::from_t_node_property_array(properties), offset));
            self.goto(loaded_field);
            self.bind(loaded_field);
            // We may have transitioned in-place away from double, so check that
            // this is a HeapNumber -- otherwise the load is fine and we don't need
            // to copy anything anyway.
            rt::object!(
                if_not_double =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(field.value()))),
                if_not_double,
                GotoHint::None,
            );
            let double_field = cast!(self, field.value(), Object, HeapObject);
            let field_map = self.load_map(double_field);
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(field_map),
                    TNode::from_t_node_map_read_only(self.heap_number_map_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1856_VALUE.p() }),
                )),
                if_not_double,
                GotoHint::None,
            );
            let value = self.load_heap_number_value(double_field);
            result.assign(TNode::<Object>::from_t_node_heap_number(self.allocate_heap_number_with_value(value)));
            self.goto(done);
            self.bind(if_not_double);
            result.assign(field.value());
            self.goto(done);
        }
        self.bind(done);
        exit_point.return_(result.value());
        self.bind(no_enum_cache);
    }

    /// LoadIC implementation.
    pub unsafe fn handle_load_ic_handler_case(
        &self,
        p: Ptr<LazyLoadICParameters>,
        handler: TNode<MaybeObject>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
        ic_mode: ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: ElementSupport,
        access_mode: LoadAccessMode,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"have_handler".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1174_VALUE.p() }),
        ));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_holder = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_any(p.lookup_start_object()), self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_smi_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(handler, self.base_code_assembler.p())
        );
        rt::object!(
            if_smi_handler = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_holder.cast(), var_smi_handler.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            try_proto_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            call_code_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            call_getter = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(handler)),
            if_smi_handler,
            try_proto_handler,
            BranchHint::None,
        );
        self.bind(try_proto_handler);
        self.goto_if(TNode::from_t_node(self.is_weak_or_cleared(handler)), call_getter, GotoHint::None);
        self.goto_if(
            TNode::from_t_node(self.is_code(cast!(self, handler, MaybeObject, HeapObject))),
            call_code_handler,
            GotoHint::None,
        );
        self.handle_load_ic_proto_handler(
            p,
            cast!(self, handler, MaybeObject, DataHandler),
            var_holder,
            var_smi_handler,
            if_smi_handler,
            miss,
            exit_point,
            ic_mode,
            access_mode,
        );
        // |handler| is a Smi, encoding what to do. See SmiHandler methods
        // for the encoding format.
        self.bind(if_smi_handler);
        self.handle_load_ic_smi_handler_case(
            p,
            var_holder.value(),
            cast!(self, var_smi_handler.value(), MaybeObject, Smi),
            handler,
            miss,
            exit_point,
            ic_mode,
            on_nonexistent,
            support_elements,
            access_mode,
        );
        self.bind(call_getter);
        if matches!(access_mode, LoadAccessMode::Has) {
            exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        } else {
            let strong_handler = self.get_heap_object_assume_weak_with_if_cleared(handler, miss);
            let getter = cast!(
                self,
                self.load_accessor_pair_getter(cast!(self, strong_handler, HeapObject, AccessorPair)),
                Object,
                JSFunction
            );
            // LoadIC case: the receiver is definitely not null or undefined.
            // LoadSuperIC case: the receiver might be anything.
            let mode: ConvertReceiverMode = if p.lookup_start_object().to_node_ptr() == p.receiver().to_node_ptr() {
                ConvertReceiverMode::NotNullOrUndefined
            } else {
                ConvertReceiverMode::Any
            };
            exit_point.return_(TNode::from_t_node_js_any(self.call_function_context(
                p.context(),
                getter,
                mode,
                p.receiver(),
            )));
        }
        self.bind(call_code_handler);
        let code_handler = self.cast_to_code(handler);
        exit_point.return_call_stub(
            Ptr::to(&mut LoadWithVectorDescriptor::new().base.base),
            code_handler,
            p.context(),
            p.lookup_start_object(),
            p.name(),
            p.slot(),
            p.vector(),
        );
    }

    pub unsafe fn cast_to_code(&self, code_candidate: TNode<MaybeObject>) -> TNode<Code> {
        let mut code = self.trusted_cast::<Code, MaybeObject>(
            code_candidate,
            c"Type check below".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        // The `code_candidate` is a Code object retrieved from untrusted sandbox
        // memory, e.g. a StoreHandler. For sandbox builds we must validate that we
        // are indeed holding a valid code object. This can be done via retrieving the
        // code object via self-indirect reference.
        //
        // Ideally, the Code pointer would be a proper trusted pointer, which is hard
        // to consolidate with a union of a Smi. The use of
        // TaggedMember<UnionOf<Smi,Code>> requires manual validation of the Code
        // object here.
        code = self.load_code_pointer_from_object(
            TNode::from_t_node_code(code),
            offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32,
        );
        code
    }

    pub unsafe fn handle_load_callback_property(
        &self,
        p: Ptr<LazyLoadICParameters>,
        holder: TNode<JSObject>,
        handler_word: TNode<Word32T>,
        exit_point: Ptr<ExitPoint>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"native_data_property_load".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_882_VALUE.p() }),
        ));
        let descriptor = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 10, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 10, u32>::MASK_U32 }>(handler_word)));
        let accessor_info = cast!(
            self,
            self.load_descriptor_value(self.load_map(TNode::from_t_node_js_object(holder)), descriptor),
            Object,
            AccessorInfo
        );
        exit_point.return_call_builtin_with_3_args(
            builtin::LoadIC_NativeDataProperty,
            p.context(),
            p.name(),
            accessor_info,
            holder,
        );
    }

    pub unsafe fn handle_load_accessor(
        &self,
        p: Ptr<LazyLoadICParameters>,
        function_template_info: TNode<FunctionTemplateInfo>,
        handler_word: TNode<Word32T>,
        handler: TNode<DataHandler>,
        handler_kind: TNode<Uint32T>,
        exit_point: Ptr<ExitPoint>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"api_getter".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_221_VALUE.p() }),
        ));
        let maybe_context = self.load_handler_data_field(handler, 2);
        self.fast_check(self.is_not_cleared(maybe_context));
        let context = cast!(self, self.get_heap_object_assume_weak(maybe_context), HeapObject, NativeContext);
        let argc = self.int32_constant(0);
        let caller_context = p.context();
        exit_point.return_(self.call_builtin_with_4_args::<Object, Int32T, Context, FunctionTemplateInfo, JSAny>(
            builtin::CallApiCallbackGeneric,
            TNode::from_t_node_native_context(context),
            argc,
            caller_context,
            function_template_info,
            p.receiver(),
        ));
    }

    pub unsafe fn handle_load_field(
        &self,
        mut holder: TNode<JSObject>,
        handler_word: TNode<Word32T>,
        var_double_value: Ptr<TypedCodeAssemblerVariable<Float64T>>,
        rebox_double: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadField".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1574_VALUE.p() }),
        ));
        let offset_in_words = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 11, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 11, u32>::MASK_U32 }>(handler_word)));
        let offset = self.int_ptr_mul(offset_in_words, self.int_ptr_constant(TAGGED_SIZE as isize));
        let is_inobject = self.is_set_word32::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(handler_word);
        let property_storage: TNode<HeapObject> = {
            rt::object!(
                function_3<TNode<HeapObject>>,
                t = function_3::<TNode<HeapObject>>::construct::<HandleLoadFieldClosure>(HandleLoadFieldClosure {
                    holder: holder.p()
                })
            );
            rt::temp!(t_2, function_3<TNode<HeapObject>>);
            self.select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                is_inobject,
                t,
                {
                    let holder = holder.p();
                    *t_2.p().m() =
                        rt::function!(move || self.load_fast_properties(TNode::from_t_node_js_object(*holder), true));
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        rt::object!(
            is_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let value = self.load_object_field_int_ptr_t(property_storage, offset);
        self.goto_if(
            TNode::from_t_node(self.is_set_word32::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(handler_word)),
            is_double,
            GotoHint::None,
        );
        exit_point.return_(value);
        self.bind(is_double);
        // This is not an "old" Smi value from before a Smi->Double transition.
        // Rather, it's possible that since the last update of this IC, the Double
        // field transitioned to a Tagged field, and was then assigned a Smi.
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))), miss, GotoHint::None);
        self.goto_if_not(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsHeapNumber(cast!(self, value, Object, HeapObject)),
            ),
            miss,
            GotoHint::None,
        );
        var_double_value.assign(self.load_heap_number_value(cast!(self, value, Object, HeapObject)));
        self.goto(rebox_double);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleLoadFieldClosure {
    pub holder: Ptr<TNode<JSObject>>,
}

impl HandleLoadFieldClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<JSObject> { *self.holder }
}

impl AccessorAssembler {
    pub unsafe fn load_descriptor_value(&self, map: TNode<Map>, descriptor_entry: TNode<IntPtrT>) -> TNode<Object> {
        cast!(self, self.load_descriptor_value_or_field_type(map, descriptor_entry), MaybeObject, Object)
    }

    pub unsafe fn load_descriptor_value_or_field_type(
        &self,
        map: TNode<Map>,
        descriptor_entry: TNode<IntPtrT>,
    ) -> TNode<MaybeObject> {
        let descriptors = self.load_map_descriptors(map);
        self.load_field_type_by_descriptor_entry(descriptors, descriptor_entry)
    }

    pub unsafe fn handle_load_ic_smi_handler_case(
        &self,
        p: Ptr<LazyLoadICParameters>,
        holder: TNode<Object>,
        smi_handler: TNode<Smi>,
        handler: TNode<MaybeObject>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
        ic_mode: ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: ElementSupport,
        access_mode: LoadAccessMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_double_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            rebox_double = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_double_value.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let handler_word = self.smi_to_int32(smi_handler);
        let handler_kind = self
            .decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<LoadHandlerKind, 0, 4>>::MASK_LOAD_HANDLER_KIND }>(
                TNode::from_t_node_int32_t(handler_word),
            );
        if matches!(support_elements, ElementSupport::SupportElements) {
            rt::object!(
                if_element =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_transition =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_indexed_string =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_property =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_hole =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                unimplemented_elements_kind =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_oob = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                try_string_to_array_index =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                emit_element_load =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_intptr_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Element as i32)),
                )),
                if_element,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(
                        self.int32_constant(LoadHandlerKind::ElementWithTransition as i32),
                    ),
                )),
                if_transition,
                GotoHint::None,
            );
            if matches!(access_mode, LoadAccessMode::Has) {
                self.goto(if_property);
            } else {
                self.branch_integral_t(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(handler_kind),
                        TNode::<Word32T>::from_t_node_int32_t(
                            self.int32_constant(LoadHandlerKind::IndexedString as i32),
                        ),
                    )),
                    if_indexed_string,
                    if_property,
                    BranchHint::None,
                );
            }
            self.bind(if_element);
            {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"element_load".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_925_VALUE.p() }),
                ));
                rt::object!(
                    TypedCodeAssemblerVariable<Int32T>,
                    var_instance_type = TypedCodeAssemblerVariable::<Int32T>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                    >(self.base_code_assembler.p())
                );
                let intptr_index = self.try_to_intptr(p.name(), try_string_to_array_index, var_instance_type);
                var_intptr_index.assign(intptr_index);
                self.goto(emit_element_load);
                self.bind(try_string_to_array_index);
                self.goto_if_not(
                    TNode::from_t_node(self.is_string_instance_type(var_instance_type.value())),
                    miss,
                    GotoHint::None,
                );
                let function = self.external_constant(ExternalReference::string_to_array_index_function());
                let result = self.unchecked_cast::<Int32T>(self.call_c_function_with_carg::<Object>(
                    function.to_node_ptr(),
                    optional_3::from_value(MachineType::Int32()),
                    make_pair::<MachineType, TNode<Object>, _, _, MachineType, TNode<Object>>(
                        MachineType::AnyTagged(),
                        p.name(),
                    ),
                ));
                self.goto_if(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_int32_t(self.int32_constant(-1)),
                        TNode::from_t_node_int32_t(result),
                    )),
                    miss,
                    GotoHint::None,
                );
                var_intptr_index.assign(self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(result)));
                self.goto(emit_element_load);
                self.bind(emit_element_load);
                let is_jsarray_condition = self
                    .is_set_word32::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(handler_word));
                let elements_kind = self
                    .decode_word32::<{ BIT_FIELD_SHIFT_9 }, { <BitField<ElementsKind, 9, 8>>::MASK_ELEMENTS_KIND }>(
                        TNode::from_t_node_int32_t(handler_word),
                    );
                self.emit_element_load(
                    cast!(self, holder, Object, HeapObject),
                    TNode::from_t_node_uint32_t(elements_kind),
                    var_intptr_index.value(),
                    is_jsarray_condition,
                    if_hole,
                    rebox_double,
                    var_double_value,
                    unimplemented_elements_kind,
                    if_oob,
                    miss,
                    exit_point,
                    access_mode,
                );
            }
            self.bind(if_transition);
            let elements_kind = self
                .decode_word32::<{ BIT_FIELD_SHIFT_9 }, { <BitField<ElementsKind, 9, 8>>::MASK_ELEMENTS_KIND }>(
                    TNode::from_t_node_int32_t(handler_word),
                );
            self.call_runtime_with_2_args_2::<Object, JSAny, Smi>(
                FunctionId::TransitionElementsKindWithKind,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                self.smi_from_uint32(elements_kind),
            );
            self.goto(if_element);
            self.bind(unimplemented_elements_kind);
            // Smi handlers should only be installed for supported elements kinds.
            // Crash if we get here.
            self.debug_break();
            self.goto(miss);
            self.bind(if_oob);
            {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"out of bounds elements access".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_729_VALUE.p() }),
                ));
                rt::object!(
                    return_undefined = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                // Check if we're allowed to handle OOB accesses.
                let allow_out_of_bounds = self
                    .is_set_word32::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(handler_word));
                self.goto_if_not(TNode::from_t_node(allow_out_of_bounds), miss, GotoHint::None);
                // Negative indices aren't valid array indices (according to
                // the ECMAScript specification), and are stored as properties
                // in V8, not elements. So we cannot handle them here, except
                // in case of typed arrays, where integer indexed properties
                // aren't looked up in the prototype chain.
                self.goto_if(
                    TNode::from_t_node(self.is_js_typed_array(cast!(self, holder, Object, HeapObject))),
                    return_undefined,
                    GotoHint::None,
                );
                if self.is64() {
                    self.goto_if_not(
                        TNode::from_t_node(self.uint_ptr_less_than_or_equal(
                            TNode::from_t_node_int_ptr_t(var_intptr_index.value()),
                            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(JSObject::MAX_ELEMENT_INDEX as isize)),
                        )),
                        miss,
                        GotoHint::None,
                    );
                } else {
                    self.goto_if(
                        TNode::from_t_node(self.int_ptr_less_than(
                            TNode::from_t_node_int_ptr_t(var_intptr_index.value()),
                            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                        )),
                        miss,
                        GotoHint::None,
                    );
                }
                // For all other receivers we need to check that the prototype chain
                // doesn't contain any elements.
                self.branch_if_prototypes_have_no_elements(
                    self.load_map(cast!(self, holder, Object, HeapObject)),
                    return_undefined,
                    miss,
                );
                self.bind(return_undefined);
                exit_point.return_(if matches!(access_mode, LoadAccessMode::Has) {
                    TNode::<Object>::from_t_node_false_read_only(self.false_constant())
                } else {
                    TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant())
                });
            }
            self.bind(if_hole);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"read hole and convert to undefined".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1275_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(
                    self.is_set_word32::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(
                        handler_word,
                    )),
                ),
                miss,
                GotoHint::None,
            );
            self.goto_if(TNode::from_t_node(self.is_no_elements_protector_cell_invalid()), miss, GotoHint::None);
            exit_point.return_(if matches!(access_mode, LoadAccessMode::Has) {
                TNode::<Object>::from_t_node_false_read_only(self.false_constant())
            } else {
                TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant())
            });
            if !matches!(access_mode, LoadAccessMode::Has) {
                self.bind(if_indexed_string);
                rt::object!(
                    if_oob_string =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"indexed string".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_827_VALUE.p() }),
                ));
                let string_holder = cast!(self, holder, Object, String);
                let index = self.try_to_intptr(p.name(), miss, Ptr::null());
                let length =
                    self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.load_string_length_as_word(string_holder)));
                self.goto_if(
                    TNode::from_t_node(self.uint_ptr_greater_than_or_equal(
                        TNode::from_t_node_int_ptr_t(index),
                        TNode::from_t_node_uint_ptr_t(length),
                    )),
                    if_oob_string,
                    GotoHint::None,
                );
                let code =
                    self.string_char_code_at(string_holder, self.unsigned_word_t(TNode::from_t_node_int_ptr_t(index)));
                let result = self.string_from_single_char_code_uint16_t(code);
                self.return_(TNode::from_t_node_string(result));
                self.bind(if_oob_string);
                if self.is64() {
                    // Indices >= 4294967295 are stored as named properties; handle them
                    // in the runtime.
                    self.goto_if_not(
                        TNode::from_t_node(self.uint_ptr_less_than_or_equal(
                            TNode::from_t_node_int_ptr_t(index),
                            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(JSObject::MAX_ELEMENT_INDEX as isize)),
                        )),
                        miss,
                        GotoHint::None,
                    );
                } else {
                    self.goto_if(
                        TNode::from_t_node(self.int_ptr_less_than(
                            TNode::from_t_node_int_ptr_t(index),
                            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                        )),
                        miss,
                        GotoHint::None,
                    );
                }
                let allow_out_of_bounds = self
                    .is_set_word32::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(handler_word));
                self.goto_if_not(TNode::from_t_node(allow_out_of_bounds), miss, GotoHint::None);
                self.goto_if(TNode::from_t_node(self.is_no_elements_protector_cell_invalid()), miss, GotoHint::None);
                self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
            }
            self.bind(if_property);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"property_load".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_284_VALUE.p() }),
            ));
        }
        if matches!(access_mode, LoadAccessMode::Has) {
            self.handle_load_ic_smi_handler_has_named_case(p, holder, handler_kind, miss, exit_point, ic_mode);
        } else {
            self.handle_load_ic_smi_handler_load_named_case(
                p,
                holder,
                handler_kind,
                TNode::from_t_node_int32_t(handler_word),
                rebox_double,
                var_double_value,
                handler,
                miss,
                exit_point,
                ic_mode,
                on_nonexistent,
                support_elements,
            );
        }
    }

    /// Finds {name} with the index that {handler_word} of the kind Normal has, or
    /// by a search.
    pub unsafe fn lookup_normal_handler(
        &self,
        properties: TNode<HeapObject>,
        name: TNode<Name>,
        handler_word: TNode<Word32T>,
        if_found: Ptr<CodeAssemblerLabel>,
        var_name_index: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        if_not_found: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            lookup = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut encoding = <BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Normal);
        encoding = BitField::<u32, 7, 23, u32>::update::<
            { BitField::<u32, 7, 23, u32>::MASK_U32 },
            { BitField::<u32, 7, 23, u32>::MAX },
            { BIT_FIELD_SHIFT_7 },
        >(encoding, BitField::<u32, 7, 23, u32>::MAX);
        let max_normal_handler = self.uint32_constant(encoding);
        self.goto_if(
            TNode::from_t_node(
                self.word32_equal_word32_t(handler_word, TNode::from_t_node_uint32_t(max_normal_handler)),
            ),
            lookup,
            GotoHint::None,
        );
        let index =
            self.decode_word32::<{ BIT_FIELD_SHIFT_7 }, { BitField::<u32, 7, 23, u32>::MASK_U32 }>(handler_word);
        let index_ptr = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(index)),
        ));
        let element_index = self.entry_to_index::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }>(index_ptr);
        let properties_length = self.load_fixed_array_base_length(cast!(self, properties, HeapObject, FixedArrayBase));
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(element_index),
                TNode::from_t_node_int_ptr_t(properties_length),
            )),
            lookup,
            GotoHint::None,
        );
        const { assert!(ENTRY_KEY_INDEX == 0) };
        let key = self.load_fixed_array_element_t_node::<IntPtrT>(
            cast!(self, properties, HeapObject, FixedArray),
            element_index,
            0,
            CheckBounds::Always,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(key),
                TNode::from_t_node_name(name),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_226_VALUE.p() }),
            )),
            lookup,
            GotoHint::None,
        );
        var_name_index.assign(element_index);
        self.goto(if_found);
        self.bind(lookup);
        self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(cast!(self, properties, HeapObject, NameDictionary), name, if_found, var_name_index, if_not_found, LookupMode::FindExisting);
    }

    pub unsafe fn handle_load_ic_smi_handler_load_named_case(
        &self,
        p: Ptr<LazyLoadICParameters>,
        holder: TNode<Object>,
        handler_kind: TNode<Uint32T>,
        handler_word: TNode<Word32T>,
        rebox_double: Ptr<CodeAssemblerLabel>,
        var_double_value: Ptr<TypedCodeAssemblerVariable<Float64T>>,
        handler: TNode<MaybeObject>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
        ic_mode: ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: ElementSupport,
    ) {
        rt::object!(
            constant = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            field = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            normal = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            interceptor = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            nonexistent =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            accessor = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            global = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            module_export =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            proxy = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            native_data_property =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            api_getter = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Field as i32)),
            )),
            field,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(
                    self.int32_constant(LoadHandlerKind::ConstantFromPrototype as i32),
                ),
            )),
            constant,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::NonExistent as i32)),
            )),
            nonexistent,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Normal as i32)),
            )),
            normal,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(
                    self.int32_constant(LoadHandlerKind::AccessorFromPrototype as i32),
                ),
            )),
            accessor,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::NativeDataProperty as i32)),
            )),
            native_data_property,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::ApiGetter as i32)),
            )),
            api_getter,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Global as i32)),
            )),
            global,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Slow as i32)),
            )),
            slow,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Proxy as i32)),
            )),
            proxy,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::ModuleExport as i32)),
            )),
            module_export,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Interceptor as i32)),
            )),
            interceptor,
            generic,
            BranchHint::None,
        );
        self.bind(field);
        self.handle_load_field(
            cast!(self, holder, Object, JSObject),
            handler_word,
            var_double_value,
            rebox_double,
            miss,
            exit_point,
        );
        self.bind(nonexistent);
        // This is a handler for a load of a non-existent value.
        if matches!(on_nonexistent, OnNonExistent::ThrowReferenceError) {
            exit_point.return_call_runtime_context(FunctionId::ThrowReferenceError, p.context(), p.name());
        } else {
            rt::dcheck!(matches!(on_nonexistent, OnNonExistent::ReturnUndefined));
            exit_point.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        }
        self.bind(constant);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"constant_load".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1805_VALUE.p() }),
        ));
        exit_point.return_(holder);
        self.bind(normal);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"load_normal".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1862_VALUE.p() }),
            ));
            let properties = self.load_slow_properties(cast!(self, holder, Object, JSReceiver));
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                found =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.lookup_normal_handler(
                properties,
                cast!(self, p.name(), Object, Name),
                handler_word,
                found,
                var_name_index,
                miss,
            );
            self.bind(found);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            self.load_property_from_dictionary_name_dictionary(
                cast!(self, properties, HeapObject, NameDictionary),
                var_name_index.value(),
                var_details,
                var_value,
            );
            let expected_receiver_mode: ExpectedReceiverMode = if p.is_load_super_ic() {
                ExpectedReceiverMode::ExpectingAnyReceiver
            } else {
                ExpectedReceiverMode::ExpectingJSReceiver
            };
            let value = self.call_getter_if_accessor_and_bailout_on_lazy_closures(
                var_value.value(),
                optional_3::<TNode<JSReceiver>>::from_value_checked_node(Ptr::to(
                    &mut self.cast_t_node::<Object>(holder, Ptr::new(rt::EMPTY.as_ptr())),
                )),
                var_details.value(),
                p.context(),
                p.receiver(),
                expected_receiver_mode,
                p.name(),
                miss,
                GetOwnPropertyMode::CallJSGetterDontUseCachedName,
            );
            exit_point.return_(value);
        }
        self.bind(accessor);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"accessor_load".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_871_VALUE.p() }),
        ));
        // The "holder" slot (data1) in the from-prototype LoadHandler is instead
        // directly the getter function.
        let getter = cast!(self, holder, Object, HeapObject);
        exit_point.return_(TNode::from_t_node_js_any(self.call_js_any_2::<HeapObject>(
            p.context(),
            getter,
            p.receiver(),
        )));
        self.bind(native_data_property);
        self.handle_load_callback_property(p, cast!(self, holder, Object, JSObject), handler_word, exit_point);
        self.bind(api_getter);
        if p.receiver().to_node_ptr() != p.lookup_start_object().to_node_ptr() {
            // Force super ICs using API getters into the slow path, so that we get
            // the correct receiver checks.
            self.goto(slow);
        } else {
            self.handle_load_accessor(
                p,
                cast!(self, holder, Object, FunctionTemplateInfo),
                handler_word,
                cast!(self, handler, MaybeObject, DataHandler),
                handler_kind,
                exit_point,
            );
        }
        self.bind(proxy);
        {
            // TODO(mythria): LoadGlobals don't use this path. LoadGlobals need special
            // handling with proxies which is currently not supported by builtins. So
            // for such cases, we should install a slow path and never reach here. Fix
            // it to not generate this for LoadGlobals.
            rt::object!(
                slow_proxy =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(TNode::from_t_node(self.tagged_is_smi(handler)), slow_proxy, GotoHint::None);
            let handler_object = cast!(self, handler, MaybeObject, HeapObject);
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(self.load_map(handler_object)),
                    TNode::from_t_node_map_read_only(self.load_handler5_map_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_960_VALUE.p() }),
                )),
                slow_proxy,
                GotoHint::None,
            );
            let data_handler = cast!(self, handler_object, HeapObject, DataHandler);
            let proxy_obj = cast!(self, p.lookup_start_object(), JSAny, JSProxy);
            let result = self.call_builtin_with_4_args::<Object, JSProxy, Object, JSAny, DataHandler>(
                builtin::ProxyGetPropertyFastPath,
                TNode::from_t_node_context(p.context()),
                proxy_obj,
                p.name(),
                p.receiver(),
                data_handler,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(result),
                    TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_172_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            exit_point.return_(result);
            self.bind(slow_proxy);
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_index =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_unique_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                to_name_failed =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            if matches!(support_elements, ElementSupport::SupportElements) {
                rt::dcheck!(!matches!(on_nonexistent, OnNonExistent::ThrowReferenceError));
                self.try_to_name(
                    p.name(),
                    if_index,
                    var_index,
                    if_unique_name,
                    var_unique,
                    to_name_failed,
                    Ptr::null(),
                );
                self.bind(if_unique_name);
                exit_point.return_call_builtin_with_4_args(
                    builtin::ProxyGetProperty,
                    p.context(),
                    holder,
                    var_unique.value(),
                    p.receiver(),
                    self.smi_constant_on_non_existent(on_nonexistent),
                );
                self.bind(if_index);
                // TODO(mslekova): introduce try_to_name that doesn't try to compute
                // the intptr index value
                self.goto(to_name_failed);
                self.bind(to_name_failed);
                // TODO(duongn): use GetPropertyWithReceiver builtin once
                // |lookup_element_in_holder| supports elements.
                exit_point.return_call_runtime_js_any(
                    FunctionId::GetPropertyWithReceiver,
                    p.context(),
                    holder,
                    p.name(),
                    p.receiver(),
                    self.smi_constant_on_non_existent(on_nonexistent),
                );
            } else {
                exit_point.return_call_builtin_with_4_args(
                    builtin::ProxyGetProperty,
                    p.context(),
                    holder,
                    p.name(),
                    p.receiver(),
                    self.smi_constant_on_non_existent(on_nonexistent),
                );
            }
        }
        self.bind(global);
        // Ensure the property cell doesn't contain the hole.
        let value = self.base_torque_generated_exported_macros_assembler.LoadPropertyCellValue(cast!(
            self,
            holder,
            Object,
            PropertyCell
        ));
        self.goto_if(
            TNode::from_t_node(self.is_property_cell_hole(
                value,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1242_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let details = self.unsigned(TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
            cast!(self, holder, Object, HeapObject),
            offset_of!(PropertyCell, property_details_raw) as i32,
        )));
        let expected_receiver_mode: ExpectedReceiverMode = if p.is_load_super_ic() {
            ExpectedReceiverMode::ExpectingAnyReceiver
        } else {
            ExpectedReceiverMode::ExpectingJSReceiver
        };
        exit_point.return_(self.call_getter_if_accessor_and_bailout_on_lazy_closures(
            value,
            optional_3::from_nullopt_t(NULLOPT),
            details,
            p.context(),
            p.receiver(),
            expected_receiver_mode,
            p.name(),
            miss,
            GetOwnPropertyMode::CallJSGetterDontUseCachedName,
        ));
        self.bind(interceptor);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"load_interceptor".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1900_VALUE.p() }),
            ));
            rt::object!(
                if_not_intercepted =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let interceptor_info = cast!(
                self,
                self.load_handler_data_field(cast!(self, handler, MaybeObject, DataHandler), 2),
                MaybeObject,
                InterceptorInfo
            );
            // Handlers for interceptors are always complex even when holder is a
            // lookup start object because we are interested in caching interceptor
            // info in the data handler.
            let the_holder = self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.is_null(
                    holder,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_184_VALUE.p() }),
                ),
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || if matches!(
                        ic_mode,
                        ICMode::GlobalIC
                    ) {
                        // In case of LoadGlobalIC the lookup start object is JSGlobalObject
                        // and receiver is JSGlobalProxy, so instead of loading the global
                        // proxy from the former we just use the latter.
                        TNode::<Object>::from_t_node_js_any(p.receiver())
                    } else {
                        TNode::<Object>::from_t_node_js_any(p.lookup_start_object())
                    }))
                    .0,
                ),
                Ptr::to(&mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || holder)).0),
                BranchHint::None,
            );
            let result = self.call_builtin_with_3_args::<Object, Object, InterceptorInfo, Object>(
                builtin::CallNamedInterceptorGetter,
                TNode::from_t_node_context(p.context()),
                p.name(),
                interceptor_info,
                the_holder,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_not_intercepted_sentinel(result)),
                if_not_intercepted,
                GotoHint::None,
            );
            exit_point.return_(result);
            self.bind(if_not_intercepted);
            rt::object!(
                if_masking =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_non_masking =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let non_masking = self.is_set_word32::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(handler_word);
            self.branch_integral_t(TNode::from_t_node(non_masking), if_non_masking, if_masking, BranchHint::None);
            self.bind(if_non_masking);
            // The lookup is over, property was not found.
            if matches!(on_nonexistent, OnNonExistent::ThrowReferenceError) {
                exit_point.return_call_runtime_context(FunctionId::ThrowReferenceError, p.context(), p.name());
            } else {
                rt::dcheck!(matches!(on_nonexistent, OnNonExistent::ReturnUndefined));
                exit_point.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
            }
            self.bind(if_masking);
            // Proceed lookup past interceptor.
            exit_point.return_call_runtime_object_object(
                FunctionId::LoadPropertyPastInterceptor,
                p.context(),
                p.name(),
                p.receiver(),
                the_holder,
                interceptor_info,
                p.slot(),
                p.vector(),
            );
        }
        self.bind(slow);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"load_slow".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1761_VALUE.p() }),
        ));
        if matches!(ic_mode, ICMode::GlobalIC) {
            exit_point.return_call_runtime_t_node(
                FunctionId::LoadGlobalIC_Slow,
                p.context(),
                p.name(),
                p.slot(),
                p.vector(),
            );
        } else {
            exit_point.return_call_runtime_t_node(
                FunctionId::GetProperty,
                p.context(),
                p.lookup_start_object(),
                p.name(),
                p.receiver(),
            );
        }
        self.bind(generic);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"load_generic".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1684_VALUE.p() }),
        ));
        exit_point.return_call_builtin_with_4_args(
            builtin::KeyedLoadIC_Megamorphic,
            p.context(),
            p.receiver(),
            p.name(),
            p.slot(),
            p.vector(),
        );
        self.bind(module_export);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"module export".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1931_VALUE.p() }),
            ));
            let index = self.decode_word_from_word32::<u32, 6, 25, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 25, u32>::MASK_U32 }>(handler_word);
            let module = self.load_object_field_as::<Module, MachineTypeOf_2<Module>>(
                cast!(self, holder, Object, HeapObject),
                offset_of!(JSModuleNamespace, module) as i32,
            );
            let exports = self.load_object_field_as::<ObjectHashTable, MachineTypeOf_2<ObjectHashTable>>(
                TNode::<HeapObject>::from_t_node_module(module),
                offset_of!(Module, exports) as i32,
            );
            let cell = cast!(
                self,
                self.load_fixed_array_element_t_node_uint_ptr_t(
                    TNode::<FixedArray>::from_t_node_object_hash_table(exports),
                    index,
                    0,
                    CheckBounds::Always
                ),
                Object,
                Cell
            );
            // The handler is only installed for exports that exist.
            let value = self.load_cell_value(cell);
            rt::object!(
                is_the_hole =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if(
                TNode::from_t_node(self.is_tdz_hole(
                    value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_936_VALUE.p() }),
                )),
                is_the_hole,
                GotoHint::None,
            );
            exit_point.return_(value);
            self.bind(is_the_hole);
            exit_point.return_call_runtime_context(FunctionId::ThrowReferenceError, p.context(), p.name());
        }
        self.bind(rebox_double);
        exit_point
            .return_(TNode::from_t_node_heap_number(self.allocate_heap_number_with_value(var_double_value.value())));
    }

    pub unsafe fn handle_load_ic_smi_handler_has_named_case(
        &self,
        p: Ptr<LazyLoadICParameters>,
        holder: TNode<Object>,
        handler_kind: TNode<Uint32T>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
        ic_mode: ICMode,
    ) {
        rt::object!(
            return_true =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_lookup =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            normal = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            global = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Field as i32)),
            )),
            return_true,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(
                    self.int32_constant(LoadHandlerKind::ConstantFromPrototype as i32),
                ),
            )),
            return_true,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::NonExistent as i32)),
            )),
            return_false,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Normal as i32)),
            )),
            normal,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(
                    self.int32_constant(LoadHandlerKind::AccessorFromPrototype as i32),
                ),
            )),
            return_true,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::NativeDataProperty as i32)),
            )),
            return_true,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::ApiGetter as i32)),
            )),
            return_true,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Slow as i32)),
            )),
            slow,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Global as i32)),
            )),
            global,
            return_lookup,
            BranchHint::None,
        );
        self.bind(return_true);
        exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        exit_point.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        self.bind(return_lookup);
        exit_point.return_call_builtin_with_2_args(builtin::HasProperty, p.context(), p.receiver(), p.name());
        self.bind(normal);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"has_normal".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_347_VALUE.p() }),
            ));
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, holder, Object, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                found =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, cast!(self, p.name(), Object, Name), found, var_name_index, miss, LookupMode::FindExisting);
            self.bind(found);
            exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        }
        self.bind(global);
        // Ensure the property cell doesn't contain the hole.
        let value =
            self.load_object_field(cast!(self, holder, Object, HeapObject), offset_of!(PropertyCell, value) as i32);
        self.goto_if(
            TNode::from_t_node(self.is_property_cell_hole(
                value,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(slow);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"load_slow".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_598_VALUE.p() }),
        ));
        if matches!(ic_mode, ICMode::GlobalIC) {
            exit_point.return_call_runtime_t_node(
                FunctionId::LoadGlobalIC_Slow,
                p.context(),
                p.name(),
                p.slot(),
                p.vector(),
            );
        } else {
            exit_point.return_call_runtime_function_id(FunctionId::HasProperty, p.context(), p.receiver(), p.name());
        }
    }

    /// Performs actions common to both load and store handlers:
    /// 1. Checks prototype validity cell.
    /// 2. If |on_code_handler| is provided, then it checks if the sub handler is
    ///    a smi or code and if it's a code then it calls |on_code_handler| to
    ///    generate a code that handles Code handlers.
    ///    If |on_code_handler| is not provided, then only smi sub handler are
    ///    expected.
    /// 3. Does access check on lookup start object if
    ///    ICHandler::DoAccessCheckOnLookupStartObjectBits bit is set in the smi
    ///    handler.
    /// 4. Does dictionary lookup on receiver if
    ///    ICHandler::LookupOnLookupStartObjectBits bit is set in the smi handler. If
    ///    |on_found_on_lookup_start_object| is provided then it calls it to
    ///    generate a code that handles the "found on receiver case" or just misses
    ///    if the |on_found_on_lookup_start_object| is not provided.
    /// 5. Falls through in a case of a smi handler which is returned from this
    ///    function (tagged!).
    /// TODO(ishell): Remove templatezation once we move common bits from
    /// Load/StoreHandler to the base class.
    pub unsafe fn handle_proto_handler_load_handler(
        &self,
        p: Ptr<LazyLoadICParameters>,
        handler: TNode<DataHandler>,
        on_code_handler: Ptr<function<*const __policy_storage, *mut TNode<Code>>>,
        on_found_on_lookup_start_object: Ptr<function_36>,
        miss: Ptr<CodeAssemblerLabel>,
        ic_mode: ICMode,
    ) -> TNode<Object> {
        //
        // Check prototype validity cell.
        //
        let maybe_validity_cell = self.load_object_field(
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(LoadHandler, base.validity_cell) as i32,
        );
        let validity_cell_value = self.check_prototype_validity_cell(maybe_validity_cell, miss);
        // check_prototype_validity_cell guarantees that the returned value is not
        // a cleared weak reference value.
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = self.load_object_field(
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(LoadHandler, base.smi_handler) as i32,
        );
        if on_code_handler.to_bool() {
            rt::object!(
                if_smi_handler =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(smi_or_code_handler))),
                if_smi_handler,
                GotoHint::None,
            );
            let code = self.cast_to_code(TNode::from_t_node_object(smi_or_code_handler));
            on_code_handler.call_2(code);
            self.bind(if_smi_handler);
        }
        let handler_flags = self.smi_untag(cast!(self, smi_or_code_handler, Object, Smi));
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (<BitField<bool, 5, 1>>::MASK_BOOL | <BitField<bool, 4, 1>>::MASK_BOOL) as i32;
        if !matches!(ic_mode, ICMode::GlobalIC) {
            // DCHECK_EQ(ICMode::NonGlobalIC, ic_mode);
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_do_access_check =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_lookup_on_lookup_start_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.is_clear_word(TNode::from_t_node_int_ptr_t(handler_flags), mask as u32)),
                done,
                GotoHint::None,
            );
            // Only one of the bits can be set at a time.
            self.branch_integral_t(
                TNode::from_t_node(self.is_set_word(TNode::from_t_node_int_ptr_t(handler_flags))),
                if_do_access_check,
                if_lookup_on_lookup_start_object,
                BranchHint::None,
            );
            self.bind(if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context =
                cast!(self, self.get_heap_object_assume_weak(validity_cell_value), HeapObject, NativeContext);
            self.emit_access_check(
                expected_native_context,
                p.context(),
                TNode::from_t_node_js_any(p.lookup_start_object()),
                done,
                miss,
            );
            self.bind(if_lookup_on_lookup_start_object);
            {
                // Dictionary lookup on lookup start object is not necessary for
                // Load/StoreGlobalIC (which is the only case when the
                // lookup_start_object can be a JSGlobalObject) because prototype
                // validity cell check already guards modifications of the global
                // object.
                let properties = cast!(
                    self,
                    self.load_slow_properties(cast!(self, p.lookup_start_object(), JSAny, JSReceiver)),
                    HeapObject,
                    NameDictionary
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    found = CodeAssemblerLabel::construct_with_merged_variable(
                        self.base_code_assembler.p(),
                        var_name_index.cast(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, cast!(self, p.name(), Object, Name), found, var_name_index, done, LookupMode::FindExisting);
                self.bind(found);
                if on_found_on_lookup_start_object.to_bool() {
                    on_found_on_lookup_start_object.call_2(properties, var_name_index.value());
                } else {
                    self.goto(miss);
                }
            }
            self.bind(done);
        }
        smi_or_code_handler
    }

    pub unsafe fn handle_proto_handler_store_handler(
        &self,
        p: Ptr<StoreICParameters>,
        handler: TNode<DataHandler>,
        on_code_handler: Ptr<function<*const __policy_storage, *mut TNode<Code>>>,
        on_found_on_lookup_start_object: Ptr<function_36>,
        miss: Ptr<CodeAssemblerLabel>,
        ic_mode: ICMode,
    ) -> TNode<Object> {
        //
        // Check prototype validity cell.
        //
        let maybe_validity_cell = self.load_object_field(
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(StoreHandler, base.validity_cell) as i32,
        );
        let validity_cell_value = self.check_prototype_validity_cell(maybe_validity_cell, miss);
        // check_prototype_validity_cell guarantees that the returned value is not
        // a cleared weak reference value.
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = self.load_object_field(
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(StoreHandler, base.smi_handler) as i32,
        );
        if on_code_handler.to_bool() {
            rt::object!(
                if_smi_handler =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(smi_or_code_handler))),
                if_smi_handler,
                GotoHint::None,
            );
            let code = self.cast_to_code(TNode::from_t_node_object(smi_or_code_handler));
            on_code_handler.call_2(code);
            self.bind(if_smi_handler);
        }
        let handler_flags = self.smi_untag(cast!(self, smi_or_code_handler, Object, Smi));
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (<BitField<bool, 5, 1>>::MASK_BOOL | <BitField<bool, 4, 1>>::MASK_BOOL) as i32;
        if !matches!(ic_mode, ICMode::GlobalIC) {
            // DCHECK_EQ(ICMode::NonGlobalIC, ic_mode);
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_do_access_check =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_lookup_on_lookup_start_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.is_clear_word(TNode::from_t_node_int_ptr_t(handler_flags), mask as u32)),
                done,
                GotoHint::None,
            );
            // Only one of the bits can be set at a time.
            self.branch_integral_t(
                TNode::from_t_node(self.is_set_word(TNode::from_t_node_int_ptr_t(handler_flags))),
                if_do_access_check,
                if_lookup_on_lookup_start_object,
                BranchHint::None,
            );
            self.bind(if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context =
                cast!(self, self.get_heap_object_assume_weak(validity_cell_value), HeapObject, NativeContext);
            self.emit_access_check(expected_native_context, p.context(), p.lookup_start_object(), done, miss);
            self.bind(if_lookup_on_lookup_start_object);
            {
                // Dictionary lookup on lookup start object is not necessary for
                // Load/StoreGlobalIC (which is the only case when the
                // lookup_start_object can be a JSGlobalObject) because prototype
                // validity cell check already guards modifications of the global
                // object.
                let properties = cast!(
                    self,
                    self.load_slow_properties(cast!(self, p.lookup_start_object(), Object, JSReceiver)),
                    HeapObject,
                    NameDictionary
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    found = CodeAssemblerLabel::construct_with_merged_variable(
                        self.base_code_assembler.p(),
                        var_name_index.cast(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, cast!(self, p.name(), Object, Name), found, var_name_index, done, LookupMode::FindExisting);
                self.bind(found);
                if on_found_on_lookup_start_object.to_bool() {
                    on_found_on_lookup_start_object.call_2(properties, var_name_index.value());
                } else {
                    self.goto(miss);
                }
            }
            self.bind(done);
        }
        smi_or_code_handler
    }

    pub unsafe fn handle_load_ic_proto_handler(
        &self,
        p: Ptr<LazyLoadICParameters>,
        handler: TNode<DataHandler>,
        var_holder: Ptr<TypedCodeAssemblerVariable<Object>>,
        var_smi_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_smi_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
        ic_mode: ICMode,
        access_mode: LoadAccessMode,
    ) {
        // Code sub-handlers are not expected in LoadICs, so no |on_code_handler|.
        // on_found_on_lookup_start_object
        let smi_handler = cast!(
            self,
            self.handle_proto_handler_load_handler(
                p,
                handler,
                Ptr::to(
                    &mut rt::scoped(
                        function::<*const __policy_storage, *mut TNode<Code>>::from_ptrrtcvoid(Ptr::null())
                    )
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped::<function_36>(rt::function!(
                        move |properties: *mut TNode<NameDictionary>, name_index: *mut TNode<IntPtrT>| {
                            let properties = *properties;
                            let name_index = *name_index;
                            if matches!(access_mode, LoadAccessMode::Has) {
                                exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
                            } else {
                                rt::object!(
                                    TypedCodeAssemblerVariable<Uint32T>,
                                    var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<
                                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                                    >(self.base_code_assembler.p())
                                );
                                rt::object!(
                                    TypedCodeAssemblerVariable<Object>,
                                    var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                                        { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                                    >(self.base_code_assembler.p())
                                );
                                self.load_property_from_dictionary_name_dictionary(
                                    properties,
                                    name_index,
                                    var_details,
                                    var_value,
                                );
                                let expected_receiver_mode: ExpectedReceiverMode = if p.is_load_super_ic() {
                                    ExpectedReceiverMode::ExpectingAnyReceiver
                                } else {
                                    ExpectedReceiverMode::ExpectingJSReceiver
                                };
                                let value = self.call_getter_if_accessor_and_bailout_on_lazy_closures(
                                    var_value.value(),
                                    optional_3::<TNode<JSReceiver>>::from_value_checked_node(Ptr::to(
                                        &mut self
                                            .cast_t_node::<Object>(var_holder.value(), Ptr::new(rt::EMPTY.as_ptr())),
                                    )),
                                    var_details.value(),
                                    p.context(),
                                    p.receiver(),
                                    expected_receiver_mode,
                                    p.name(),
                                    miss,
                                    GetOwnPropertyMode::CallJSGetterDontUseCachedName,
                                );
                                exit_point.return_(value);
                            }
                        }
                    ))
                    .0
                ),
                miss,
                ic_mode
            ),
            Object,
            Smi
        );
        let maybe_holder_or_constant = self.load_handler_data_field(handler, 1);
        rt::object!(
            load_from_cached_holder =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(maybe_holder_or_constant)), is_smi, GotoHint::None);
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_maybe_object(maybe_holder_or_constant),
                TNode::from_t_node_null_read_only(self.null_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_723_VALUE.p() }),
            )),
            done,
            load_from_cached_holder,
            BranchHint::None,
        );
        self.bind(is_smi);
        // If the "maybe_holder_or_constant" in the handler is a smi, then it's
        // guaranteed that it's not a holder object, but a constant value.
        if matches!(access_mode, LoadAccessMode::Has) {
            exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        } else {
            exit_point.return_(cast!(self, maybe_holder_or_constant, MaybeObject, Object));
        }
        self.bind(load_from_cached_holder);
        // For regular holders, having passed the receiver map check and
        // the validity cell check implies that |holder| is
        // alive. However, for global object receivers, |maybe_holder| may
        // be cleared.
        let holder = self.get_heap_object_assume_weak_with_if_cleared(maybe_holder_or_constant, miss);
        var_holder.assign(TNode::<Object>::from_t_node_heap_object(holder));
        self.goto(done);
        self.bind(done);
        var_smi_handler.assign(TNode::<MaybeObject>::from_t_node_smi(smi_handler));
        self.goto(if_smi_handler);
    }

    pub unsafe fn emit_access_check(
        &self,
        expected_native_context: TNode<NativeContext>,
        context: TNode<Context>,
        lookup_start_object: TNode<Object>,
        can_access: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        let native_context = self.load_native_context(context);
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_native_context(expected_native_context),
                TNode::from_t_node_native_context(native_context),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1065_VALUE.p() }),
            )),
            can_access,
            GotoHint::None,
        );
        // If the |lookup_start_object| is primitive then we have to take a slow
        // path because primitive maps are context-independent and thus the data
        // handler can encode the prototype chain state only for one native context
        // (namely for the |expected_native_context|) while the data handler can
        // be used in another native context via megamorphic stub cache.
        // TODO(ishell): consider jumping to |slow| case instead of |miss|.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(lookup_start_object))),
            miss,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.js_any_is_primitive(cast!(self, lookup_start_object, Object, HeapObject))),
            miss,
            GotoHint::None,
        );
        // For |lookup_start_object|s bound to a native context we can proceed
        // with comparing security tokens of current and expected native contexts.
        let expected_token = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(expected_native_context),
            ContextField::SECURITY_TOKEN_INDEX as i32,
        );
        let current_token = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::SECURITY_TOKEN_INDEX as i32,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(expected_token),
                TNode::from_t_node_object(current_token),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1591_VALUE.p() }),
            )),
            can_access,
            miss,
            BranchHint::None,
        );
    }

    /// Jumps if the property is what define_named_own_ic makes: writable, enumerable
    /// and configurable data. Such a property only gets the new value.
    pub unsafe fn jump_if_plain_data_property(&self, details: TNode<Uint32T>, plain: Ptr<CodeAssemblerLabel>) {
        const { assert!(PropertyKind::Data as i32 == 0) };
        const { assert!(NONE as i32 == 0) };
        self.goto_if(
            TNode::from_t_node(self.is_not_set_word32(
                TNode::from_t_node_uint32_t(details),
                <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
                    | BitField::<PropertyAttributes, 2, 3, u32>::MASK_PROPERTY_ATTRIBUTES,
            )),
            plain,
            GotoHint::None,
        );
    }

    pub unsafe fn jump_if_data_property(
        &self,
        details: TNode<Uint32T>,
        writable: Ptr<CodeAssemblerLabel>,
        readonly: Ptr<CodeAssemblerLabel>,
    ) {
        if !readonly.is_null() {
            // Accessor properties never have the READ_ONLY attribute set.
            self.goto_if(
                TNode::from_t_node(self.is_set_word32_with_mask(
                    TNode::from_t_node_uint32_t(details),
                    PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
                )),
                readonly,
                GotoHint::None,
            );
        }
        let kind = self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND }>(
            TNode::from_t_node_uint32_t(details),
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(kind),
                TNode::from_t_node_int32_t(self.int32_constant(PropertyKind::Data as i32)),
            )),
            writable,
            GotoHint::None,
        );
        // Fall through if it's an accessor property.
    }

    /// Stores {value} as the length of {array} if that takes nothing but the
    /// removal of elements at its end.
    pub unsafe fn try_shrink_fast_array(
        &self,
        context: TNode<Context>,
        array: TNode<JSArray>,
        map: TNode<Map>,
        value: TNode<Object>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        // This is what Accessors::array_length_setter() does with an array that doesn't
        // grow. If ElementsAccessorBase::SetLengthImpl() would copy the backing store
        // or trim it, go to {bailout}.
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            store_length =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(self.tagged_is_positive_smi(value)), bailout, GotoHint::None);
        let new_length = cast!(self, value, Object, Smi);
        let elements_kind = self.load_map_elements_kind(map);
        self.goto_if_not(
            TNode::from_t_node(self.is_fast_elements_kind_int32_t(elements_kind)),
            bailout,
            GotoHint::None,
        );
        self.base_torque_generated_exported_macros_assembler.EnsureArrayLengthWritable(context, map, bailout);
        self.goto_if(
            TNode::from_t_node(self.smi_equal(new_length, self.smi_constant_i32(0))),
            if_empty,
            GotoHint::None,
        );
        let length = self.load_fast_js_array_length(array);
        self.goto_if(TNode::from_t_node(self.smi_equal(new_length, length)), done, GotoHint::None);
        self.goto_if(TNode::from_t_node(self.smi_above(new_length, length)), bailout, GotoHint::None);
        let elements = self.load_elements(TNode::from_t_node_js_array(array));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(self.load_map(TNode::from_t_node_fixed_array_base(elements))),
                TNode::from_t_node_map_read_only(self.fixed_cow_array_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_881_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        let capacity = self.load_fixed_array_base_length(elements);
        let first = self.positive_smi_untag(new_length);
        self.goto_if(
            TNode::from_t_node(
                self.int_ptr_greater_than(TNode::from_t_node_int_ptr_t(first), TNode::from_t_node_int_ptr_t(capacity)),
            ),
            bailout,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than_or_equal(
                TNode::from_t_node_int_ptr_t(self.int_ptr_add(
                    self.int_ptr_add(first, first),
                    self.int_ptr_constant(JSObject::MIN_ADDED_ELEMENTS_CAPACITY as isize),
                )),
                TNode::from_t_node_int_ptr_t(capacity),
            )),
            bailout,
            GotoHint::None,
        );
        let end = self.int_ptr_min(self.positive_smi_untag(length), capacity);
        self.goto_if(
            TNode::from_t_node(self.is_double_elements_kind_int32_t(elements_kind)),
            if_double,
            GotoHint::None,
        );
        self.fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
            ElementsKind::HOLEY_ELEMENTS,
            elements,
            first,
            end,
            RootIndex::TheHoleValue,
        );
        self.goto(store_length);
        self.bind(if_double);
        self.fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            elements,
            first,
            end,
            RootIndex::TheHoleValue,
        );
        self.goto(store_length);
        self.bind(if_empty);
        // See JSObject::initialize_elements().
        self.store_object_field_root(
            TNode::from_t_node_js_array(array),
            offset_of!(JSArray, base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.goto(store_length);
        self.bind(store_length);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_array(array),
            offset_of!(JSArray, length) as i32,
            new_length,
        );
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn handle_store_ic_native_data_property(
        &self,
        p: Ptr<StoreICParameters>,
        holder: TNode<HeapObject>,
        handler_word: TNode<Word32T>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"native_data_property_store".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1662_VALUE.p() }),
        ));
        let descriptor = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 10, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 10, u32>::MASK_U32 }>(handler_word)));
        let holder_map = self.load_map(holder);
        let accessor_info = cast!(self, self.load_descriptor_value(holder_map, descriptor), Object, AccessorInfo);
        rt::object!(
            call_setter =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_array_length_accessor(
                TNode::from_t_node_accessor_info(accessor_info),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_673_VALUE.p() }),
            )),
            call_setter,
            GotoHint::None,
        );
        self.try_shrink_fast_array(
            p.context(),
            cast!(self, holder, HeapObject, JSArray),
            holder_map,
            p.value(),
            call_setter,
        );
        self.return_(p.value());
        self.bind(call_setter);
        self.tail_call_runtime_accessor_info(
            FunctionId::StoreCallbackProperty,
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            holder,
            accessor_info,
            p.name(),
            p.value(),
        );
    }

    pub unsafe fn handle_store_ic_handler_case(
        &self,
        p: Ptr<StoreICParameters>,
        handler: TNode<MaybeObject>,
        miss: Ptr<CodeAssemblerLabel>,
        ic_mode: ICMode,
        support_elements: ElementSupport,
    ) {
        rt::object!(
            if_smi_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_nonsmi_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_proto_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            store_transition_or_accessor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(handler)),
            if_smi_handler,
            if_nonsmi_handler,
            BranchHint::None,
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_generic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // |handler| is a Smi, encoding what to do. See SmiHandler methods
        // for the encoding format.
        self.bind(if_smi_handler);
        {
            let holder = TNode::<Object>::from_t_node_js_any(p.receiver());
            let handler_word = self.smi_to_int32(cast!(self, handler, MaybeObject, Smi));
            rt::object!(
                if_fast_smi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_proxy =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            const { assert!(StoreHandlerKind::GlobalProxy as isize + 1 == StoreHandlerKind::Normal as isize) };
            const { assert!(StoreHandlerKind::Normal as isize + 1 == StoreHandlerKind::Interceptor as isize) };
            const { assert!(StoreHandlerKind::Interceptor as isize + 1 == StoreHandlerKind::Slow as isize) };
            const { assert!(StoreHandlerKind::Slow as isize + 1 == StoreHandlerKind::Proxy as isize) };
            const { assert!(StoreHandlerKind::Proxy as isize + 1 == StoreHandlerKind::Generic as isize) };
            const { assert!(StoreHandlerKind::Generic as isize + 1 == StoreHandlerKind::KindsNumber as isize) };
            let handler_kind = self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<StoreHandlerKind, 0, 4>>::MASK_STORE_HANDLER_KIND }>(TNode::from_t_node_int32_t(handler_word));
            self.goto_if(
                TNode::from_t_node(self.int32_less_than(
                    TNode::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::GlobalProxy as i32)),
                )),
                if_fast_smi,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Proxy as i32)),
                )),
                if_proxy,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Slow as i32)),
                )),
                if_slow,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Generic as i32)),
                )),
                if_generic,
                GotoHint::None,
            );
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, holder, Object, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // When dealing with class fields defined with define_keyed_own_ic, use the
            // slow path to check the existing property.
            if p.is_define_keyed_own() {
                self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, cast!(self, p.name(), Object, Name), if_slow, Ptr::null(), miss, LookupMode::FindExisting);
            } else {
                self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, cast!(self, p.name(), Object, Name), dictionary_found, var_name_index, miss, LookupMode::FindExisting);
                self.bind(dictionary_found);
                let mut if_not_overwritten = miss;
                if p.is_any_define_named_own() {
                    // The boilerplate of an object literal has the properties with
                    // computed values already, so all of them come here.
                    rt::object!(
                        plain_data = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    self.jump_if_plain_data_property(self.load_details_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_DETAILS_INDEX }>(properties, var_name_index.value()), plain_data);
                    self.goto(if_slow);
                    self.bind(plain_data);
                    if_not_overwritten = if_slow;
                }
                self.store_to_dictionary_and_return(properties, var_name_index.value(), p.value(), if_not_overwritten);
            }
            self.bind(if_fast_smi);
            {
                rt::object!(
                    data = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    native_data_property = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(handler_kind),
                        TNode::<Word32T>::from_t_node_int32_t(
                            self.int32_constant(StoreHandlerKind::NativeDataProperty as i32),
                        ),
                    )),
                    native_data_property,
                    data,
                    BranchHint::None,
                );
                self.bind(native_data_property);
                self.handle_store_ic_native_data_property(
                    p,
                    cast!(self, holder, Object, HeapObject),
                    TNode::from_t_node_int32_t(handler_word),
                );
                self.bind(data);
                // Handle non-transitioning field stores.
                self.handle_store_ic_smi_handler_case(
                    TNode::from_t_node_int32_t(handler_word),
                    cast!(self, holder, Object, JSObject),
                    p.value(),
                    p.mode(),
                    miss,
                );
            }
            self.bind(if_proxy);
            self.handle_store_to_proxy(p, cast!(self, holder, Object, JSProxy), miss, support_elements);
            self.bind(if_slow);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"store_slow".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_235_VALUE.p() }),
            ));
            // The slow case calls into the runtime to complete the store without
            // causing an IC miss that would otherwise cause a transition to the
            // generic stub.
            if matches!(ic_mode, ICMode::GlobalIC) {
                self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
                    FunctionId::StoreGlobalIC_Slow,
                    TNode::from_t_node_context(p.context()),
                    p.value(),
                    p.slot(),
                    p.vector(),
                    p.receiver(),
                    p.name(),
                );
            } else {
                let mut id = FunctionId::DebugBreakOnBytecode;
                if p.is_any_define_named_own() {
                    id = FunctionId::DefineNamedOwnIC_Slow;
                } else if p.is_define_keyed_own() {
                    id = FunctionId::DefineKeyedOwnIC_Slow;
                } else {
                    id = FunctionId::KeyedStoreIC_Slow;
                }
                self.tail_call_runtime_object_function_id_object(
                    id,
                    TNode::from_t_node_context(p.context()),
                    p.value(),
                    p.receiver(),
                    p.name(),
                );
            }
            self.bind(if_generic);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"store_generic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1153_VALUE.p() }),
            ));
            self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, HeapObject>(
                builtin::KeyedStoreIC_Megamorphic,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                p.name(),
                p.value(),
                p.slot(),
                p.vector(),
            );
        }
        self.bind(if_nonsmi_handler);
        let ref_handler = cast!(self, handler, MaybeObject, HeapObjectReference);
        self.goto_if(
            TNode::from_t_node(self.is_weak_or_cleared_heap_object_reference(ref_handler)),
            store_transition_or_accessor,
            GotoHint::None,
        );
        let strong_handler = cast!(self, handler, MaybeObject, HeapObject);
        let handler_map = self.load_map(strong_handler);
        self.branch_integral_t(
            TNode::from_t_node(self.is_code_map(
                TNode::from_t_node_map(handler_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1318_VALUE.p() }),
            )),
            call_handler,
            if_proto_handler,
            BranchHint::None,
        );
        self.bind(if_proto_handler);
        // Note, although DefineOwnICs don't reqiure checking for prototype
        // chain modifications the proto handlers shape is still used for
        // StoreHandler::store_element_transition in order to store both Code
        // handler and transition target map.
        self.handle_store_ic_proto_handler(
            p,
            cast!(self, strong_handler, HeapObject, StoreHandler),
            if_slow,
            miss,
            ic_mode,
            support_elements,
        );
        // |handler| is a heap object. Must be code, call it.
        self.bind(call_handler);
        let code_handler = self.cast_to_code(TNode::from_t_node_heap_object(strong_handler));
        self.tail_call_stub_with_5_args::<JSAny, Object, Object, TaggedIndex, HeapObject>(
            Ptr::to(&mut StoreWithVectorDescriptor::new().base.base),
            code_handler,
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.name(),
            p.value(),
            p.slot(),
            p.vector(),
        );
        self.bind(store_transition_or_accessor);
        // Load value or miss if the {handler} weak cell is cleared.
        let strong_handler = self.get_heap_object_assume_weak_with_if_cleared(handler, miss);
        rt::object!(
            store_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            store_accessor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let strong_handler_map = self.load_map(strong_handler);
        self.branch_integral_t(
            TNode::from_t_node(self.is_accessor_pair_map(
                TNode::from_t_node_map(strong_handler_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1998_VALUE.p() }),
            )),
            store_accessor,
            store_transition,
            BranchHint::None,
        );
        self.bind(store_accessor);
        let pair = cast!(self, strong_handler, HeapObject, AccessorPair);
        let setter = cast!(self, self.load_accessor_pair_setter(pair), Object, JSFunction);
        // As long as this code path is not used for StoreSuperIC the receiver
        // is known to be neither undefined nor null.
        let mode = ConvertReceiverMode::NotNullOrUndefined;
        self.return_(TNode::from_t_node_js_any(self.call_function::<Object>(
            p.context(),
            setter,
            mode,
            p.receiver(),
            p.value(),
        )));
        self.bind(store_transition);
        let map = cast!(self, strong_handler, HeapObject, Map);
        self.handle_store_ic_transition_map_handler_case(
            p,
            map,
            miss,
            if p.is_any_define_own() {
                StoreTransitionMapFlags::DontCheckPrototypeValidity
            } else {
                StoreTransitionMapFlags::CheckPrototypeValidity
            },
        );
        self.return_(p.value());
    }

    /// Misses if the property at {name_index} can't simply be overwritten.
    pub unsafe fn store_to_dictionary_and_return(
        &self,
        properties: TNode<NameDictionary>,
        name_index: TNode<IntPtrT>,
        value: TNode<Object>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        let details = self
            .load_details_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                properties, name_index,
            );
        // Check that the property is a writable data property (no accessor).
        let type_and_read_only_mask =
            <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND as i32 | PropertyDetails::ATTRIBUTES_READ_ONLY_MASK;
        const { assert!(PropertyKind::Data as i32 == 0) };
        self.goto_if(
            TNode::from_t_node(
                self.is_set_word32_with_mask(TNode::from_t_node_uint32_t(details), type_and_read_only_mask as u32),
            ),
            miss,
            GotoHint::None,
        );
        self.store_value_by_key_index(properties, name_index, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.return_(value);
    }

    pub unsafe fn handle_store_ic_transition_map_handler_case(
        &self,
        p: Ptr<StoreICParameters>,
        transition_map: TNode<Map>,
        miss: Ptr<CodeAssemblerLabel>,
        flags: StoreTransitionMapFlags,
    ) {
        rt::dcheck!(0 == (flags as i32 & !(StoreTransitionMapFlags::StoreTransitionMapFlagsMask as i32)));
        if (flags as i32 & StoreTransitionMapFlags::CheckPrototypeValidity as i32) != 0 {
            let maybe_validity_cell = self.load_object_field(
                TNode::from_t_node_map(transition_map),
                offset_of!(Map, prototype_validity_cell) as i32,
            );
            self.check_prototype_validity_cell(maybe_validity_cell, miss);
        }
        let bitfield3 = self.load_map_bit_field3(transition_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(bitfield3)),
            ),
            miss,
            GotoHint::None,
        );
        // Load last descriptor details.
        let nof = self
            .decode_word_from_word32::<i32, 10, 10, u32, { BIT_FIELD_SHIFT_10 }, { <BitField<i32, 10, 10>>::MASK_I32 }>(
                TNode::from_t_node_uint32_t(bitfield3),
            );
        let descriptors = self.load_map_descriptors(transition_map);
        let factor = self.int_ptr_constant(DescriptorArray::ENTRY_SIZE as isize);
        let last_key_index = self.unchecked_cast_t_node::<IntPtrT, WordT>(self.int_ptr_add_word_t(
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(DescriptorArray::to_key_index(-1) as isize)),
            self.int_ptr_mul_word_t(TNode::from_t_node_uint_ptr_t(nof), TNode::from_t_node_int_ptr_t(factor)),
        ));
        if (flags as i32 & StoreTransitionMapFlags::ValidateTransitionHandler as i32) != 0 {
            let key = self.load_key_by_key_index(descriptors, last_key_index);
            self.goto_if(
                TNode::from_t_node(self.tagged_not_equal(
                    TNode::from_t_node_name(key),
                    TNode::from_t_node_object(p.name()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1159_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
        }
        let details = self.load_details_by_key_index(descriptors, last_key_index);
        if (flags as i32 & StoreTransitionMapFlags::ValidateTransitionHandler as i32) != 0 {
            // Follow transitions only in the following cases:
            // 1) name is a non-private symbol and attributes equal to NONE,
            // 2) name is a private symbol and attributes equal to DONT_ENUM.
            rt::object!(
                attributes_ok =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let kind_and_attributes_dont_delete_read_only_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
                as i32
                | PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK
                | PropertyDetails::ATTRIBUTES_READ_ONLY_MASK;
            const { assert!(PropertyKind::Data as i32 == 0) };
            // Both DontDelete and ReadOnly attributes must not be set and it has to be
            // a Data property.
            self.goto_if(
                TNode::from_t_node(self.is_set_word32_with_mask(
                    TNode::from_t_node_uint32_t(details),
                    kind_and_attributes_dont_delete_read_only_mask as u32,
                )),
                miss,
                GotoHint::None,
            );
            // DontEnum attribute is allowed only for private symbols and vice versa.
            self.branch_integral_t(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node(self.is_set_word32_with_mask(
                        TNode::from_t_node_uint32_t(details),
                        PropertyDetails::ATTRIBUTES_DONT_ENUM_MASK as u32,
                    )),
                    TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(cast!(
                        self,
                        p.name(),
                        Object,
                        HeapObject
                    ))),
                )),
                attributes_ok,
                miss,
                BranchHint::None,
            );
            self.bind(attributes_ok);
        }
        self.overwrite_existing_fast_data_property(
            cast!(self, p.receiver(), JSAny, HeapObject),
            transition_map,
            descriptors,
            last_key_index,
            details,
            p.value(),
            miss,
            true,
        );
    }

    pub unsafe fn check_field_type(
        &self,
        descriptors: TNode<DescriptorArray>,
        name_index: TNode<IntPtrT>,
        representation: TNode<Word32T>,
        value: TNode<Object>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            r_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            r_double = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            r_heapobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            all_fine = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                representation,
                TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::Smi as i32)),
            )),
            r_smi,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                representation,
                TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::Double as i32)),
            )),
            r_double,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                representation,
                TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::HeapObject as i32)),
            )),
            r_heapobject,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                representation,
                TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::None as i32)),
            )),
            bailout,
            GotoHint::None,
        );
        self.goto(all_fine);
        self.bind(r_smi);
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            all_fine,
            bailout,
            BranchHint::None,
        );
        self.bind(r_double);
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            all_fine,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsHeapNumber(cast!(self, value, Object, HeapObject)),
            ),
            all_fine,
            bailout,
            BranchHint::None,
        );
        self.bind(r_heapobject);
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))), bailout, GotoHint::None);
        self.check_heap_object_matches_field_type(
            self.load_field_type_by_key_index(descriptors, name_index),
            cast!(self, value, Object, HeapObject),
            bailout,
        );
        self.goto(all_fine);
        self.bind(all_fine);
    }

    pub unsafe fn is_property_details_const(&self, details: TNode<Uint32T>) -> TNode<BoolT> {
        self.word32_equal_word32_t(TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_1 }, { <BitField<PropertyConstness, 1, 1>>::MASK_PROPERTY_CONSTNESS }>(TNode::from_t_node_uint32_t(details))), TNode::from_t_node_int32_t(self.int32_constant(PropertyConstness::Const as i32)))
    }

    pub unsafe fn overwrite_existing_fast_data_property(
        &self,
        object: TNode<HeapObject>,
        object_map: TNode<Map>,
        descriptors: TNode<DescriptorArray>,
        descriptor_name_index: TNode<IntPtrT>,
        details: TNode<Uint32T>,
        value: TNode<Object>,
        slow: Ptr<CodeAssemblerLabel>,
        do_transitioning_store: bool,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_field = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_descriptor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(TNode::from_t_node(self.word32_equal_word32_t(TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_5 }, { <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION }>(TNode::from_t_node_uint32_t(details))), TNode::from_t_node_int32_t(self.int32_constant(PropertyLocation::Field as i32)))), if_field, if_descriptor, BranchHint::None);
        self.bind(if_field);
        {
            let representation = self.decode_word32::<{ BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 3, u32>::MASK_U32 }>(
                TNode::from_t_node_uint32_t(details),
            );
            self.check_field_type(
                descriptors,
                descriptor_name_index,
                TNode::from_t_node_uint32_t(representation),
                value,
                slow,
            );
            let field_word_offset = self.decode_word_from_word32::<u16, 19, 11, u32, { BIT_FIELD_SHIFT_19 }, { <BitField<u16, 19, 11>>::MASK_U16 }>(TNode::from_t_node_uint32_t(details));
            let is_in_object =
                self.is_set_word32::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(details));
            rt::object!(
                inobject =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                backing_store =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(TNode::from_t_node(is_in_object), inobject, backing_store, BranchHint::None);
            self.bind(inobject);
            {
                let field_offset = self
                    .signed_word_t(TNode::from_t_node_uint_ptr_t(self.times_tagged_size_uint_ptr_t(field_word_offset)));
                rt::object!(
                    tagged_rep = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    double_rep = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(representation),
                        TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::Double as i32)),
                    )),
                    double_rep,
                    tagged_rep,
                    BranchHint::None,
                );
                self.bind(double_rep);
                let double_value = self.change_number_to_float64(cast!(self, value, Object, Number));
                if do_transitioning_store {
                    let heap_number = self.allocate_heap_number_with_value(double_value);
                    self.store_map(object, object_map);
                    self.store_object_field_int_ptr_t_object(
                        object,
                        field_offset,
                        TNode::from_t_node_heap_number(heap_number),
                    );
                } else {
                    self.goto_if(TNode::from_t_node(self.is_property_details_const(details)), slow, GotoHint::None);
                    let heap_number = cast!(self, self.load_object_field_int_ptr_t(object, field_offset), Object, Union<HeapNumber, UninitializedHeapNumber>);
                    self.store_heap_number_value(heap_number, double_value);
                    // Migrate UninitializedHeapNumber to mutable HeapNumber.
                    self.store_map_no_write_barrier(
                        TNode::<HeapObject>::from_t_node_heap_number_union(heap_number),
                        RootIndex::HeapNumberMap,
                    );
                }
                self.goto(done);
                self.bind(tagged_rep);
                if do_transitioning_store {
                    self.store_map(object, object_map);
                } else {
                    self.goto_if(TNode::from_t_node(self.is_property_details_const(details)), slow, GotoHint::None);
                }
                self.store_object_field_int_ptr_t_object(object, field_offset, value);
                self.goto(done);
            }
            self.bind(backing_store);
            // TODO(leszeks): The field_word_offset already represents the offset
            // inside the property array, we could do a direct (scaled) access to the
            // property array.
            let backing_store_index = self.signed_word_t(self.int_ptr_sub_word_t(
                TNode::from_t_node_uint_ptr_t(field_word_offset),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_constant((PropertyArray::offset_of_data_start() / TAGGED_SIZE) as isize),
                ),
            ));
            if do_transitioning_store {
                // Allocate mutable heap number before extending properties backing
                // store to ensure that heap verifier will not see the heap in
                // inconsistent state.
                rt::object!(
                    TypedCodeAssemblerVariable<Object>,
                    var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                    >(value, self.base_code_assembler.p())
                );
                {
                    rt::object!(
                        cont = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    self.goto_if(
                        TNode::from_t_node(self.word32_not_equal(
                            TNode::from_t_node_uint32_t(representation),
                            TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::Double as i32)),
                        )),
                        cont,
                        GotoHint::None,
                    );
                    let double_value = self.change_number_to_float64(cast!(self, value, Object, Number));
                    var_value.assign(TNode::<Object>::from_t_node_heap_number(
                        self.allocate_heap_number_with_value(double_value),
                    ));
                    self.goto(cont);
                    self.bind(cont);
                }
                let properties = self.extend_properties_backing_store(object, backing_store_index);
                self.store_property_array_element(properties, backing_store_index, var_value.value());
                self.store_map(object, object_map);
                self.goto(done);
            } else {
                rt::object!(
                    tagged_rep = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    double_rep = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let properties = cast!(
                    self,
                    self.load_fast_properties(cast!(self, object, HeapObject, JSReceiver), true),
                    HeapObject,
                    PropertyArray
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(representation),
                        TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::Double as i32)),
                    )),
                    double_rep,
                    tagged_rep,
                    BranchHint::None,
                );
                self.bind(double_rep);
                self.goto_if(TNode::from_t_node(self.is_property_details_const(details)), slow, GotoHint::None);
                let heap_number = cast!(self, self.load_property_array_element(properties, backing_store_index), Object, Union<HeapNumber, UninitializedHeapNumber>);
                let double_value = self.change_number_to_float64(cast!(self, value, Object, Number));
                self.store_heap_number_value(heap_number, double_value);
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                self.store_map_no_write_barrier(
                    TNode::<HeapObject>::from_t_node_heap_number_union(heap_number),
                    RootIndex::HeapNumberMap,
                );
                self.goto(done);
                self.bind(tagged_rep);
                self.goto_if(TNode::from_t_node(self.is_property_details_const(details)), slow, GotoHint::None);
                self.store_property_array_element(properties, backing_store_index, value);
                self.goto(done);
            }
        }
        self.bind(if_descriptor);
        // Check that constant matches value.
        let constant = self.load_value_by_key_index(descriptors, descriptor_name_index);
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(value),
                TNode::from_t_node_object(constant),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1768_VALUE.p() }),
            )),
            slow,
            GotoHint::None,
        );
        if do_transitioning_store {
            self.store_map(object, object_map);
        }
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn check_prototype_validity_cell(
        &self,
        maybe_validity_cell: TNode<Object>,
        miss: Ptr<CodeAssemblerLabel>,
    ) -> TNode<MaybeObject> {
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_cell_value = TypedCodeAssemblerVariable::<MaybeObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(
                TNode::<MaybeObject>::from_t_node_smi(self.smi_constant_smi(Map::NO_VALIDITY_CELL_SENTINEL)),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(maybe_validity_cell),
                TNode::from_t_node_smi(self.smi_constant_smi(Map::NO_VALIDITY_CELL_SENTINEL)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1941_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        let cell_value = TNode::<MaybeObject>::from_t_node_heap_object_union_heap_object(
            self.base_torque_generated_exported_macros_assembler.LoadCellMaybeValue(cast!(
                self,
                maybe_validity_cell,
                Object,
                Cell
            )),
        );
        var_cell_value.assign(cell_value);
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_maybe_object(cell_value),
                TNode::from_t_node_maybe_object(self.prototype_chain_invalid_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_304_VALUE.p() }),
            )),
            miss,
            done,
            BranchHint::None,
        );
        self.bind(done);
        var_cell_value.value()
    }

    // StoreIC implementation.

    pub unsafe fn handle_store_ic_proto_handler(
        &self,
        p: Ptr<StoreICParameters>,
        handler: TNode<StoreHandler>,
        slow: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
        ic_mode: ICMode,
        support_elements: ElementSupport,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"HandleStoreICProtoHandler".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_545_VALUE.p() }),
        ));
        rt::scoped!(
            function<*const __policy_storage, *mut TNode<Code>>,
            on_code_handler = function::<*const __policy_storage, *mut TNode<Code>>::new()
        );
        if matches!(support_elements, ElementSupport::SupportElements) {
            // Code sub-handlers are expected only in KeyedStoreICs.
            on_code_handler.assign_move_(Ptr::to(&mut HandleStoreICProtoHandlerClosure {
                this_: self.p(),
                handler,
                p,
                miss,
            }));
        }
        // on_found_on_lookup_start_object
        let smi_handler = self.handle_proto_handler_store_handler(
            p,
            TNode::from_t_node_store_handler(handler),
            on_code_handler.p(),
            Ptr::to(
                &mut rt::scoped::<function_36>(rt::function!(
                    move |properties: *mut TNode<NameDictionary>, name_index: *mut TNode<IntPtrT>| {
                        let properties = *properties;
                        let name_index = *name_index;
                        self.store_to_dictionary_and_return(properties, name_index, p.value(), miss);
                    }
                ))
                .0,
            ),
            miss,
            ic_mode,
        );
        rt::object!(
            if_add_normal =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_store_global_proxy =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_api_setter =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_accessor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_native_data_property =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_interceptor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let handler_word = self.smi_to_int32(cast!(self, smi_handler, Object, Smi));
        let handler_kind = self
            .decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<StoreHandlerKind, 0, 4>>::MASK_STORE_HANDLER_KIND }>(
                TNode::from_t_node_int32_t(handler_word),
            );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Normal as i32)),
            )),
            if_add_normal,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Slow as i32)),
            )),
            slow,
            GotoHint::None,
        );
        let maybe_holder = self.load_handler_data_field(TNode::from_t_node_store_handler(handler), 1);
        let holder = self.get_heap_object_assume_weak_with_if_cleared(maybe_holder, miss);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::GlobalProxy as i32)),
            )),
            if_store_global_proxy,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(
                    self.int32_constant(StoreHandlerKind::AccessorFromPrototype as i32),
                ),
            )),
            if_accessor,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::NativeDataProperty as i32)),
            )),
            if_native_data_property,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::ApiSetter as i32)),
            )),
            if_api_setter,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Interceptor as i32)),
            )),
            if_interceptor,
            GotoHint::None,
        );
        self.handle_store_to_proxy(p, cast!(self, holder, HeapObject, JSProxy), miss, support_elements);
        self.bind(if_interceptor);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"store_interceptor".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1457_VALUE.p() }),
            ));
            rt::object!(
                if_not_intercepted =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let receiver = cast!(self, p.receiver(), JSAny, JSObject);
            // Handlers for interceptors are always complex even when holder is a
            // lookup start object because we are interested in caching interceptor
            // info in the data handler.
            let interceptor_info = cast!(
                self,
                self.load_handler_data_field(TNode::from_t_node_store_handler(handler), 2),
                MaybeObject,
                InterceptorInfo
            );
            let result = self.call_builtin_with_5_args::<Object, Object, InterceptorInfo, JSObject, Smi, Object>(
                builtin::CallNamedInterceptorSetter,
                TNode::from_t_node_context(p.context()),
                p.name(),
                interceptor_info,
                receiver,
                self.smi_constant_smi(Smi::from_int(Internals::INFER_SHOULD_THROW_MODE)),
                p.value(),
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_not_intercepted_sentinel(result)),
                if_not_intercepted,
                GotoHint::None,
            );
            self.return_(result);
            self.bind(if_not_intercepted);
            self.tail_call_runtime_object_interceptor_info_js_object(
                FunctionId::StorePropertyPastInterceptor,
                TNode::from_t_node_context(p.context()),
                p.value(),
                receiver,
                p.name(),
                interceptor_info,
            );
        }
        self.bind(if_add_normal);
        {
            // This is a case of "transitioning store" to a dictionary mode object
            // when the property does not exist. The "existing property" case is
            // covered above by LookupOnLookupStartObject bit handling of the smi
            // handler.
            rt::object!(
                slow_runtime_call =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let receiver_map = self.load_map(cast!(self, p.receiver(), JSAny, HeapObject));
            self.invalidate_validity_cell_if_prototype(receiver_map, optional_3::from_nullopt_t(NULLOPT));
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, p.receiver(), JSAny, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            let name = cast!(self, p.name(), Object, Name);
            self.add_to_dictionary(properties, name, p.value(), slow_runtime_call, optional_3::from_nullopt_t(NULLOPT));
            self.return_(p.value());
            self.bind(slow_runtime_call);
            self.tail_call_runtime_object_function_id_t_node::<JSAny>(
                FunctionId::AddDictionaryProperty,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                p.name(),
                p.value(),
            );
        }
        self.bind(if_accessor);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"accessor_store".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1922_VALUE.p() }),
        ));
        // The "holder" slot (data1) in the from-prototype StoreHandler is
        // instead directly the setter function.
        let setter = cast!(self, holder, HeapObject, JSFunction);
        // As long as this code path is not used for StoreSuperIC the receiver
        // is known to be neither undefined nor null.
        let mode = ConvertReceiverMode::NotNullOrUndefined;
        self.return_(TNode::from_t_node_js_any(self.call_function::<Object>(
            p.context(),
            setter,
            mode,
            p.receiver(),
            p.value(),
        )));
        self.bind(if_native_data_property);
        self.handle_store_ic_native_data_property(p, holder, TNode::from_t_node_int32_t(handler_word));
        self.bind(if_api_setter);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"api_setter".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_786_VALUE.p() }),
        ));
        let function_template_info = cast!(self, holder, HeapObject, FunctionTemplateInfo);
        let maybe_context = self.load_handler_data_field(TNode::from_t_node_store_handler(handler), 2);
        self.fast_check(self.is_not_cleared(maybe_context));
        let context = cast!(self, self.get_heap_object_assume_weak(maybe_context), HeapObject, NativeContext);
        let argc = self.int32_constant(1);
        let caller_context = p.context();
        self.return_(self.call_builtin_with_5_args::<Object, Int32T, Context, FunctionTemplateInfo, JSAny, Object>(
            builtin::CallApiCallbackGeneric,
            TNode::from_t_node_native_context(context),
            argc,
            caller_context,
            function_template_info,
            p.receiver(),
            p.value(),
        ));
        self.bind(if_store_global_proxy);
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        // store_global_ic_property_cell_case doesn't properly handle private names
        // but they are not expected here anyway.
        self.store_global_ic_property_cell_case(
            cast!(self, holder, HeapObject, PropertyCell),
            p.value(),
            direct_exit.p(),
            miss,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleStoreICProtoHandlerClosure {
    pub this_: Ptr<AccessorAssembler>,
    pub handler: TNode<StoreHandler>,
    pub p: Ptr<StoreICParameters>,
    pub miss: Ptr<CodeAssemblerLabel>,
}

impl HandleStoreICProtoHandlerClosure {
    #[inline]
    pub unsafe fn call(&self, code_handler: TNode<Code>) {
        // This is either element store or transitioning element store.
        rt::object!(
            if_element_store =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_transitioning_element_store =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.branch_integral_t(
            TNode::from_t_node(self.this_.is_store_handler0_map(
                TNode::from_t_node_map(self.this_.load_map(TNode::from_t_node_store_handler(self.handler))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1191_VALUE.p() }),
            )),
            if_element_store,
            if_transitioning_element_store,
            BranchHint::None,
        );
        self.this_.bind(if_element_store);
        self.this_.tail_call_stub_with_5_args::<JSAny, Object, Object, TaggedIndex, HeapObject>(
            Ptr::to(&mut StoreWithVectorDescriptor::new().base.base),
            code_handler,
            TNode::from_t_node_context(self.p.context()),
            self.p.receiver(),
            self.p.name(),
            self.p.value(),
            self.p.slot(),
            self.p.vector(),
        );
        self.this_.bind(if_transitioning_element_store);
        let maybe_transition_map =
            self.this_.load_handler_data_field(TNode::from_t_node_store_handler(self.handler), 1);
        let transition_map = cast_2!(
            self,
            self.this_.get_heap_object_assume_weak_with_if_cleared(maybe_transition_map, self.miss),
            HeapObject,
            Map
        );
        self.this_.goto_if(TNode::from_t_node(self.this_.is_deprecated_map(transition_map)), self.miss, GotoHint::None);
        self.this_.tail_call_stub::<JSAny, Map, Object, TaggedIndex, HeapObject>(
            Ptr::to(&mut StoreTransitionDescriptor::new().base.base),
            code_handler,
            TNode::from_t_node_context(self.p.context()),
            self.p.receiver(),
            self.p.name(),
            transition_map,
            self.p.value(),
            self.p.slot(),
            self.p.vector(),
        );
    }
}

impl AccessorAssembler {
    pub unsafe fn handle_store_to_proxy(
        &self,
        p: Ptr<StoreICParameters>,
        proxy: TNode<JSProxy>,
        miss: Ptr<CodeAssemblerLabel>,
        support_elements: ElementSupport,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_unique = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_index = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_unique_name =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            to_name_failed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        if matches!(support_elements, ElementSupport::SupportElements) {
            self.try_to_name(p.name(), if_index, var_index, if_unique_name, var_unique, to_name_failed, Ptr::null());
            self.bind(if_unique_name);
            self.call_builtin_with_4_args::<Object, JSProxy, Name, Object, JSAny>(
                builtin::ProxySetProperty,
                TNode::from_t_node_context(p.context()),
                proxy,
                var_unique.value(),
                p.value(),
                p.receiver(),
            );
            self.return_(p.value());
            // The index case is handled earlier by the runtime.
            self.bind(if_index);
            // TODO(mslekova): introduce try_to_name that doesn't try to compute
            // the intptr index value
            self.goto(to_name_failed);
            self.bind(to_name_failed);
            self.tail_call_runtime_object_js_any(
                FunctionId::SetPropertyWithReceiver,
                TNode::from_t_node_context(p.context()),
                proxy,
                p.name(),
                p.value(),
                p.receiver(),
            );
        } else {
            let name = self.call_builtin_with_arg::<Object, Object>(
                builtin::ToName,
                TNode::from_t_node_context(p.context()),
                p.name(),
            );
            self.tail_call_builtin_with_4_args::<JSProxy, Object, Object, JSAny>(
                builtin::ProxySetProperty,
                TNode::from_t_node_context(p.context()),
                proxy,
                name,
                p.value(),
                p.receiver(),
            );
        }
    }

    pub unsafe fn handle_store_ic_smi_handler_case(
        &self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        value: TNode<Object>,
        mode: StoreICMode,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"field store".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1948_VALUE.p() }),
        ));
        let field_representation = self.decode_word32::<{ BIT_FIELD_SHIFT_17 }, { <BitField<RepresentationKind, 17, 3>>::MASK_REPRESENTATION_KIND }>(handler_word);
        rt::object!(
            if_smi_field =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_double_field =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_heap_object_field =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_any_heap_object_field =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_tagged_field =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut case_values: [i32; 4] = [
            RepresentationKind::Tagged as i32,
            RepresentationKind::HeapObject as i32,
            RepresentationKind::Smi as i32,
            StoreHandler::ANY_HEAP_OBJECT as i32,
        ];
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 4] =
            [if_tagged_field, if_heap_object_field, if_smi_field, if_any_heap_object_field];
        self.switch_i32(
            field_representation.to_node_ptr(),
            if_double_field,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_values),
        );
        self.bind(if_tagged_field);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"store tagged field".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1560_VALUE.p() }),
        ));
        self.handle_store_field_and_return(
            handler_word,
            holder,
            value,
            optional_3::from_nullopt_t(NULLOPT),
            Representation::tagged(),
            mode,
            miss,
        );
        self.bind(if_heap_object_field);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"heap object field checks".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_971_VALUE.p() }),
        ));
        self.check_heap_object_type_matches_descriptor(handler_word, holder, value, mode, miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"store heap object field".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_727_VALUE.p() }),
        ));
        self.handle_store_field_and_return(
            handler_word,
            holder,
            value,
            optional_3::from_nullopt_t(NULLOPT),
            Representation::heap_object(),
            mode,
            miss,
        );
        self.bind(if_any_heap_object_field);
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))), miss, GotoHint::None);
        self.handle_store_field_and_return(
            handler_word,
            holder,
            value,
            optional_3::from_nullopt_t(NULLOPT),
            Representation::heap_object(),
            mode,
            miss,
        );
        self.bind(if_smi_field);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"smi field checks".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2081_VALUE.p() }),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            miss,
            GotoHint::None,
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"store smi field".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1801_VALUE.p() }),
        ));
        self.handle_store_field_and_return(
            handler_word,
            holder,
            value,
            optional_3::from_nullopt_t(NULLOPT),
            Representation::smi(),
            mode,
            miss,
        );
        self.bind(if_double_field);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"double field checks".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2073_VALUE.p() }),
        ));
        // V8_ENABLE_UNDEFINED_DOUBLE
        let double_value = self.try_tagged_to_float64(value, Ptr::null(), miss);
        self.check_descriptor_considers_numbers_mutable(self.load_map(TNode::from_t_node_js_object(holder)), self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 10, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 10, u32>::MASK_U32 }>(handler_word))), miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"store double field".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1090_VALUE.p() }),
        ));
        self.handle_store_field_and_return(
            handler_word,
            holder,
            value,
            optional_3::from_value_2(double_value),
            Representation::double(),
            mode,
            miss,
        );
    }

    pub unsafe fn check_heap_object_type_matches_descriptor(
        &self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        value: TNode<Object>,
        mode: StoreICMode,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))), bailout, GotoHint::None);
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        match mode {
            StoreICMode::Default => {
                // Skip field type check in favor of constant value check when storing
                // to constant field.
                self.goto_if(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, {
                            <BitField<StoreHandlerKind, 0, 4>>::MASK_STORE_HANDLER_KIND
                        }>(handler_word)),
                        TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::ConstField as i32)),
                    )),
                    done,
                    GotoHint::None,
                );
            }
            StoreICMode::DefineNamedOwn | StoreICMode::DefineNamedOwnInLiteral | StoreICMode::DefineKeyedOwn => {}
        }
        let descriptor = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 10, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 10, u32>::MASK_U32 }>(handler_word)));
        self.check_heap_object_matches_field_type(
            self.load_descriptor_value_or_field_type(self.load_map(TNode::from_t_node_js_object(holder)), descriptor),
            cast!(self, value, Object, HeapObject),
            bailout,
        );
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn check_heap_object_matches_field_type(
        &self,
        field_type: TNode<MaybeObject>,
        value: TNode<HeapObject>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let any_type = FieldType::any().base.ptr();
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_maybe_object(field_type),
                TNode::from_t_node_object(
                    self.bitcast_word_to_tagged(TNode::from_t_node_int_ptr_t(self.int_ptr_constant(any_type as isize))),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_594_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        // Check that value type matches the field type.
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object_weak(self.make_weak(TNode::from_t_node_map(self.load_map(value)))),
                TNode::from_t_node_maybe_object(field_type),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_667_VALUE.p() }),
            )),
            done,
            bailout,
            BranchHint::None,
        );
        self.bind(done);
    }

    /// Double fields store double values in a mutable box, where stores are
    /// writes into this box rather than HeapNumber assignment.
    pub unsafe fn check_descriptor_considers_numbers_mutable(
        &self,
        holder_map: TNode<Map>,
        descriptor_entry: TNode<IntPtrT>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        // We have to check that the representation is Double. Checking the value
        // (either in the field or being assigned) is not enough, as we could have
        // transitioned to Tagged but still be holding a HeapNumber, which would no
        // longer be allowed to be mutable.

        // TODO(leszeks): We could skip the representation check in favor of a
        // constant value check in handle_store_field_and_return here, but then
        // handle_store_field_and_return would need an IsHeapNumber check in case both the
        // representation changed and the value is no longer a HeapNumber.
        let details = self.load_details_by_descriptor_entry(self.load_map_descriptors(holder_map), descriptor_entry);
        self.goto_if_not(TNode::from_t_node(self.is_equal_in_word32::<u32, { BitField::<u32, 6, 3, u32>::MASK_U32 }, 6, 3, { BitField::<u32, 6, 3, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(TNode::from_t_node_uint32_t(details), RepresentationKind::Double as u32)), bailout, GotoHint::None);
    }

    pub unsafe fn goto_if_not_same_number_bit_pattern(
        &self,
        left: TNode<Float64T>,
        right: TNode<Float64T>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        if self.is64() {
            // Single 64-bit compare on 64-bit archs (x64, arm64): bit-cast both
            // values to a 64-bit integer and compare. Replaces the previous two
            // 32-bit Word32Equal checks (with two sequential branches) by one
            // word64_equal + one branch on the store_field ConstField fast path
            // (every redundant constant double store hits this).
            self.goto_if_not(
                TNode::from_t_node(self.word64_equal(
                    TNode::from_t_node_int64_t(self.bitcast_float64_to_int64(left)),
                    TNode::from_t_node_int64_t(self.bitcast_float64_to_int64(right)),
                )),
                miss,
                GotoHint::None,
            );
        } else {
            let lhs_hi = self.float64_extract_high_word32(left);
            let rhs_hi = self.float64_extract_high_word32(right);
            self.goto_if_not(
                TNode::from_t_node(
                    self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(lhs_hi),
                        TNode::from_t_node_uint32_t(rhs_hi),
                    ),
                ),
                miss,
                GotoHint::None,
            );
            let lhs_lo = self.float64_extract_low_word32(left);
            let rhs_lo = self.float64_extract_low_word32(right);
            self.goto_if_not(
                TNode::from_t_node(
                    self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(lhs_lo),
                        TNode::from_t_node_uint32_t(rhs_lo),
                    ),
                ),
                miss,
                GotoHint::None,
            );
        }
    }

    pub unsafe fn handle_store_field_and_return(
        &self,
        handler_word: TNode<Word32T>,
        mut holder: TNode<JSObject>,
        value: TNode<Object>,
        double_value: optional_3<TNode<Float64T>>,
        representation: Representation,
        mode: StoreICMode,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        let store_value_as_double = representation.is_double();
        let maybe_initializing_store: bool = match mode {
            StoreICMode::DefineNamedOwn | StoreICMode::DefineNamedOwnInLiteral | StoreICMode::DefineKeyedOwn => true,
            StoreICMode::Default => false,
        };
        let is_inobject = self.is_set_word32::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(handler_word);
        let mut property_storage: TNode<HeapObject> = {
            rt::object!(
                function_3<TNode<HeapObject>>,
                t = function_3::<TNode<HeapObject>>::construct::<HandleStoreFieldAndReturnClosure>(
                    HandleStoreFieldAndReturnClosure { holder: holder.p() }
                )
            );
            rt::temp!(t_2, function_3<TNode<HeapObject>>);
            self.select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                is_inobject,
                t,
                {
                    let holder = holder.p();
                    *t_2.p().m() =
                        rt::function!(move || self.load_fast_properties(TNode::from_t_node_js_object(*holder), true));
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        let offset_in_words = self.decode_word_from_word32::<u32, 20, 11, u32, { BIT_FIELD_SHIFT_20 }, { BitField::<u32, 20, 11, u32>::MASK_U32 }>(handler_word);
        let mut offset =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.times_tagged_size_uint_ptr_t(offset_in_words)));
        // For Double fields, we want to mutate the current double-value
        // field rather than changing it to point at a new HeapNumber.
        if store_value_as_double {
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                actual_property_storage = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(property_storage, self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                actual_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(offset, self.base_code_assembler.p())
            );
            rt::object!(
                property_and_offset_ready =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // Store the double value directly into the mutable HeapNumber.
            let field = self.load_object_field_int_ptr_t(property_storage, offset);
            actual_property_storage.assign(cast!(self, field, Object, HeapObject));
            actual_offset.assign(self.int_ptr_constant(offset_of!(HeapNumber, value) as isize));
            self.goto(property_and_offset_ready);
            self.bind(property_and_offset_ready);
            property_storage = actual_property_storage.value();
            offset = actual_offset.value();
        }
        // Do constant value check if necessary. In
        // StoreICMode::DefineNamedOwnInLiteral, we can store to const fields without
        // invalidating the constness because the freshly created literal object is
        // not yet observable.
        rt::object!(
            do_store = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        match mode {
            StoreICMode::DefineNamedOwnInLiteral => {
                self.goto(do_store);
            }
            StoreICMode::Default | StoreICMode::DefineNamedOwn | StoreICMode::DefineKeyedOwn => {
                self.goto_if_not(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, {
                            <BitField<StoreHandlerKind, 0, 4>>::MASK_STORE_HANDLER_KIND
                        }>(handler_word)),
                        TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::ConstField as i32)),
                    )),
                    do_store,
                    GotoHint::None,
                );
                if store_value_as_double {
                    let current_value = self.load_object_field_int_ptr_t_as::<Float64T>(property_storage, offset);
                    self.goto_if_not_same_number_bit_pattern(current_value, *double_value.deref_mut_2(), miss);
                    self.return_(value);
                } else {
                    let current_value = self.load_object_field_int_ptr_t(property_storage, offset);
                    self.goto_if_not(
                        TNode::from_t_node(self.tagged_equal(
                            TNode::from_t_node_object(current_value),
                            TNode::from_t_node_object(value),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1273_VALUE.p() }),
                        )),
                        miss,
                        GotoHint::None,
                    );
                    self.return_(value);
                }
            }
        }
        self.bind(do_store);
        // Do the store.
        if store_value_as_double {
            self.store_object_field_no_write_barrier::<Float64T, { MachineRepresentationOf_3::<Float64T>::VALUE as u8 }>(property_storage, offset, *double_value.deref_mut_2());
            if maybe_initializing_store {
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                self.store_map_no_write_barrier(property_storage, RootIndex::HeapNumberMap);
            }
        } else if representation.is_smi() {
            let value_smi = cast!(self, value, Object, Smi);
            self.store_object_field_no_write_barrier::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                property_storage,
                offset,
                value_smi,
            );
        } else {
            self.store_object_field_int_ptr_t_object(property_storage, offset, value);
        }
        self.return_(value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleStoreFieldAndReturnClosure {
    pub holder: Ptr<TNode<JSObject>>,
}

impl HandleStoreFieldAndReturnClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<JSObject> { *self.holder }
}

impl AccessorAssembler {
    /// Extends properties backing store by JSObject::FIELDS_ADDED elements,
    /// returns updated properties backing store.
    pub unsafe fn extend_properties_backing_store(
        &self,
        object: TNode<HeapObject>,
        index: TNode<IntPtrT>,
    ) -> TNode<PropertyArray> {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"[ Extend storage".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_577_VALUE.p() }),
        ));
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_properties = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_encoded_hash = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_length = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        let properties = self.load_object_field(object, offset_of!(JSObject, base.properties_or_hash) as i32);
        rt::object!(
            if_smi_hash =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_property_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            extend_store =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(properties))),
            if_smi_hash,
            if_property_array,
            BranchHint::None,
        );
        self.bind(if_smi_hash);
        let hash = self.smi_to_int32(cast!(self, properties, Object, Smi));
        let encoded_hash = self.word32_shl(hash, self.int32_constant(BIT_FIELD_SHIFT_10));
        var_encoded_hash.assign(encoded_hash);
        var_length.assign(self.int_ptr_constant(0));
        var_properties
            .assign(TNode::<HeapObject>::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
        self.goto(extend_store);
        self.bind(if_property_array);
        var_properties.assign(cast!(self, properties, Object, HeapObject));
        let length_and_hash_int32 = self.load_and_untag_to_word32_object_field(
            var_properties.value(),
            offset_of!(PropertyArray, length_and_hash) as i32,
        );
        var_encoded_hash.assign(
            self.word32_and(length_and_hash_int32, self.int32_constant(<BitField<i32, 10, 20>>::MASK_I32 as i32)),
        );
        var_length.assign(self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(
            self.word32_and(length_and_hash_int32, self.int32_constant(<BitField<i32, 0, 10>>::MASK_I32 as i32)),
        )));
        self.goto(extend_store);
        self.bind(extend_store);
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_new_properties = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(var_properties.value(), self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Previous property deletion could have left behind unused backing store
        // capacity even for a map that think it doesn't have any unused fields.
        // Perform a bounds check to see if we actually have to grow the array.
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(index),
                TNode::from_t_node_int_ptr_t(self.parameter_to_int_ptr_int_ptr_t(var_length.value())),
            )),
            done,
            GotoHint::None,
        );
        let delta = self.int_ptr_constant(JSObject::FIELDS_ADDED as isize);
        let new_capacity = self.int_ptr_add(var_length.value(), delta);
        // Grow properties array.
        rt::dcheck!(
            MAX_NUMBER_OF_DESCRIPTORS + JSObject::FIELDS_ADDED
                < FixedArrayBase::get_max_length_for_new_space_allocation(ElementsKind::PACKED_ELEMENTS)
        );
        // The size of a new properties backing store is guaranteed to be small
        // enough that the new backing store will be allocated in new space.
        let new_properties = self.allocate_property_array(new_capacity);
        var_new_properties.assign(TNode::<HeapObject>::from_t_node_property_array(new_properties));
        self.fill_property_array_with_undefined(new_properties, var_length.value(), new_capacity);
        // |new_properties| is guaranteed to be in new space, so we can skip
        // the write barrier.
        self.copy_property_array_values(
            var_properties.value(),
            new_properties,
            var_length.value(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::new(true),
        );
        let new_capacity_int32 = self.truncate_int_ptr_to_int32(new_capacity);
        let new_length_and_hash_int32 = self.word32_or(var_encoded_hash.value(), new_capacity_int32);
        self.store_object_field(
            TNode::from_t_node_property_array(new_properties),
            offset_of!(PropertyArray, length_and_hash) as i32,
            self.smi_from_int32(new_length_and_hash_int32),
        );
        self.store_object_field_object(
            object,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            TNode::from_t_node_property_array(new_properties),
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"] Extend storage".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_81_VALUE.p() }),
        ));
        self.goto(done);
        self.bind(done);
        cast!(self, var_new_properties.value(), HeapObject, PropertyArray)
    }

    pub unsafe fn emit_fast_elements_bounds_check(
        &self,
        object: TNode<JSObject>,
        elements: TNode<FixedArrayBase>,
        intptr_index: TNode<IntPtrT>,
        is_jsarray_condition: TNode<BoolT>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_length = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Fast elements bounds check".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1873_VALUE.p() }),
        ));
        rt::object!(
            if_array = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            length_loaded = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_length.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto_if(TNode::from_t_node(is_jsarray_condition), if_array, GotoHint::None);
        var_length.assign(self.load_fixed_array_base_length(elements));
        self.goto(length_loaded);
        self.bind(if_array);
        var_length
            .assign(self.positive_smi_untag(self.load_fast_js_array_length(cast!(self, object, JSObject, JSArray))));
        self.goto(length_loaded);
        self.bind(length_loaded);
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(intptr_index),
                TNode::from_t_node_int_ptr_t(var_length.value()),
            )),
            miss,
            GotoHint::None,
        );
    }

    pub unsafe fn emit_element_load(
        &self,
        object: TNode<HeapObject>,
        elements_kind: TNode<Word32T>,
        intptr_index: TNode<IntPtrT>,
        is_jsarray_condition: TNode<BoolT>,
        if_hole: Ptr<CodeAssemblerLabel>,
        rebox_double: Ptr<CodeAssemblerLabel>,
        var_double_value: Ptr<TypedCodeAssemblerVariable<Float64T>>,
        unimplemented_elements_kind: Ptr<CodeAssemblerLabel>,
        out_of_bounds: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
        access_mode: LoadAccessMode,
    ) {
        rt::object!(
            if_rab_gsab_typed_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_typed_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast_packed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast_holey =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast_holey_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_nonfast =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_dictionary =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.int32_greater_than(
                elements_kind,
                TNode::from_t_node_int32_t(
                    self.int32_constant(ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND as i32),
                ),
            )),
            if_nonfast,
            if_fast,
            BranchHint::None,
        );
        self.bind(if_fast);
        {
            let elements = self
                .base_torque_generated_exported_macros_assembler
                .LoadJSObjectElements(cast!(self, object, HeapObject, JSObject));
            self.emit_fast_elements_bounds_check(
                cast!(self, object, HeapObject, JSObject),
                elements,
                intptr_index,
                is_jsarray_condition,
                out_of_bounds,
            );
            // Handled by if_fast_packed.
            // Handled by if_fast_holey.
            // Handled by if_fast_double.
            // Handled by if_fast_holey_double.
            let mut kinds: [i32; 12] = [
                ElementsKind::PACKED_SMI_ELEMENTS as i32,
                ElementsKind::PACKED_ELEMENTS as i32,
                ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS as i32,
                ElementsKind::PACKED_SEALED_ELEMENTS as i32,
                ElementsKind::PACKED_FROZEN_ELEMENTS as i32,
                ElementsKind::HOLEY_SMI_ELEMENTS as i32,
                ElementsKind::HOLEY_ELEMENTS as i32,
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS as i32,
                ElementsKind::HOLEY_FROZEN_ELEMENTS as i32,
                ElementsKind::HOLEY_SEALED_ELEMENTS as i32,
                ElementsKind::PACKED_DOUBLE_ELEMENTS as i32,
                ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            ];
            // FAST_{SMI,}_ELEMENTS
            // FAST_HOLEY_{SMI,}_ELEMENTS
            // PACKED_DOUBLE_ELEMENTS
            // HOLEY_DOUBLE_ELEMENTS
            let mut labels: [Ptr<CodeAssemblerLabel>; 12] = [
                if_fast_packed,
                if_fast_packed,
                if_fast_packed,
                if_fast_packed,
                if_fast_packed,
                if_fast_holey,
                if_fast_holey,
                if_fast_holey,
                if_fast_holey,
                if_fast_holey,
                if_fast_double,
                if_fast_holey_double,
            ];
            self.switch_i32(
                elements_kind.to_node_ptr(),
                unimplemented_elements_kind,
                kinds.p().cast(),
                labels.p().cast(),
                arraysize!(kinds),
            );
            self.bind(if_fast_packed);
            {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"fast packed elements".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1102_VALUE.p() }),
                ));
                let mut t = rt::room!(CodeAssemblerCheckedNode<FixedArrayBase, true>);
                exit_point.return_(if matches!(access_mode, LoadAccessMode::Has) {
                    TNode::<Object>::from_t_node_true_read_only(self.true_constant())
                } else {
                    self.unsafe_load_fixed_array_element(
                        ({
                            t = self.cast_t_node::<FixedArrayBase>(elements, Ptr::new(rt::EMPTY.as_ptr()));
                            t.p()
                        })
                        .to_t_node::<FixedArray>(),
                        intptr_index,
                        0,
                    )
                });
            }
            self.bind(if_fast_holey);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"fast holey elements".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1723_VALUE.p() }),
            ));
            let element = self.unsafe_load_fixed_array_element(
                cast!(self, elements, FixedArrayBase, FixedArray),
                intptr_index,
                0,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(element),
                    TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1255_VALUE.p() }),
                )),
                if_hole,
                GotoHint::None,
            );
            exit_point.return_(if matches!(access_mode, LoadAccessMode::Has) {
                TNode::<Object>::from_t_node_true_read_only(self.true_constant())
            } else {
                element
            });
            self.bind(if_fast_double);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"packed double elements".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1129_VALUE.p() }),
            ));
            if matches!(access_mode, LoadAccessMode::Has) {
                exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
            } else {
                var_double_value.assign(self.load_fixed_double_array_element(
                    cast!(self, elements, FixedArrayBase, FixedDoubleArray),
                    intptr_index,
                    Ptr::null(),
                    Ptr::null(),
                    MachineType::Float64(),
                ));
                self.goto(rebox_double);
            }
            self.bind(if_fast_holey_double);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"holey double elements".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1305_VALUE.p() }),
            ));
            if matches!(access_mode, LoadAccessMode::Has) {
                self.load_fixed_double_array_element(
                    cast!(self, elements, FixedArrayBase, FixedDoubleArray),
                    intptr_index,
                    Ptr::null(),
                    if_hole,
                    MachineType::None_(),
                );
                exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
            } else {
                var_double_value.assign(self.load_fixed_double_array_element(
                    cast!(self, elements, FixedArrayBase, FixedDoubleArray),
                    intptr_index,
                    if_hole,
                    if_hole,
                    MachineType::Float64(),
                ));
                self.goto(rebox_double);
            }
        }
        self.bind(if_nonfast);
        rt::object!(
            uint8_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            int8_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            uint16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            int16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            uint32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            int32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            float32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            float64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            bigint64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            biguint64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            float16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        const {
            assert!(
                ElementsKind::LAST_ELEMENTS_KIND as i32
                    == ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than_or_equal(
                elements_kind,
                TNode::from_t_node_int32_t(
                    self.int32_constant(ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32),
                ),
            )),
            if_rab_gsab_typed_array,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than_or_equal(
                elements_kind,
                TNode::from_t_node_int32_t(
                    self.int32_constant(ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32),
                ),
            )),
            if_typed_array,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                elements_kind,
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::DICTIONARY_ELEMENTS as i32)),
            )),
            if_dictionary,
            GotoHint::None,
        );
        self.goto(unimplemented_elements_kind);
        self.bind(if_dictionary);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"dictionary elements".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1736_VALUE.p() }),
        ));
        if self.is64() {
            self.goto_if(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(JSObject::MAX_ELEMENT_INDEX as isize)),
                    TNode::from_t_node_int_ptr_t(intptr_index),
                )),
                out_of_bounds,
                GotoHint::None,
            );
        } else {
            self.goto_if(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(intptr_index),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                )),
                out_of_bounds,
                GotoHint::None,
            );
        }
        let elements = self
            .base_torque_generated_exported_macros_assembler
            .LoadJSObjectElements(cast!(self, object, HeapObject, JSObject));
        let value = TNode::<Object>::from_t_node_js_any(self.basic_load_number_dictionary_element(
            cast!(self, elements, FixedArrayBase, NumberDictionary),
            intptr_index,
            miss,
            if_hole,
        ));
        exit_point.return_(if matches!(access_mode, LoadAccessMode::Has) {
            TNode::<Object>::from_t_node_true_read_only(self.true_constant())
        } else {
            value
        });
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            data_ptr = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bind(if_rab_gsab_typed_array);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"rab gsab typed elements".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_278_VALUE.p() }),
            ));
            rt::object!(
                variable_length =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                normal =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                length_check_ok =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let array = cast!(self, object, HeapObject, JSTypedArray);
            let buffer = self.load_js_array_buffer_view_buffer(TNode::from_t_node_js_typed_array(array));
            // Bounds check (incl. detachedness check).
            let length = self.load_variable_length_js_typed_array_length(
                array,
                buffer,
                TypedArrayAccessMode::Read,
                miss,
                optional_3::from_nullopt_t(NULLOPT),
            );
            self.branch_integral_t(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(intptr_index),
                    TNode::from_t_node_uint_ptr_t(length),
                )),
                length_check_ok,
                out_of_bounds,
                BranchHint::None,
            );
            self.bind(length_check_ok);
            if matches!(access_mode, LoadAccessMode::Has) {
                exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
            } else {
                data_ptr.assign(self.load_js_typed_array_data_ptr(array));
                let mut elements_kind_labels: [Ptr<CodeAssemblerLabel>; 12] = [
                    uint8_elements,
                    uint8_elements,
                    int8_elements,
                    uint16_elements,
                    int16_elements,
                    uint32_elements,
                    int32_elements,
                    float32_elements,
                    float64_elements,
                    bigint64_elements,
                    biguint64_elements,
                    float16_elements,
                ];
                let mut elements_kinds: [i32; 12] = [
                    ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32,
                    ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32,
                ];
                let typed_elements_kind_count = (ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                    - ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                    + 1) as usize;
                rt::dcheck!(typed_elements_kind_count == rt::len(elements_kinds.p()));
                rt::dcheck!(typed_elements_kind_count == rt::len(elements_kind_labels.p()));
                self.switch_i32(
                    elements_kind.to_node_ptr(),
                    miss,
                    elements_kinds.p().cast(),
                    elements_kind_labels.p().cast(),
                    typed_elements_kind_count,
                );
            }
        }
        self.bind(if_typed_array);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"typed elements".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1323_VALUE.p() }),
        ));
        // Check if buffer has been detached.
        let buffer = self.load_js_array_buffer_view_buffer(cast!(self, object, HeapObject, JSArrayBufferView));
        self.goto_if(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsDetachedBuffer(buffer)),
            miss,
            GotoHint::None,
        );
        // Bounds check.
        let length = self.load_js_typed_array_length(
            cast!(self, object, HeapObject, JSTypedArray),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.goto_if_not(
            TNode::from_t_node(
                self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(intptr_index),
                    TNode::from_t_node_uint_ptr_t(length),
                ),
            ),
            out_of_bounds,
            GotoHint::None,
        );
        if matches!(access_mode, LoadAccessMode::Has) {
            exit_point.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        } else {
            data_ptr.assign(self.load_js_typed_array_data_ptr(cast!(self, object, HeapObject, JSTypedArray)));
            let mut elements_kind_labels: [Ptr<CodeAssemblerLabel>; 12] = [
                uint8_elements,
                uint8_elements,
                int8_elements,
                uint16_elements,
                int16_elements,
                uint32_elements,
                int32_elements,
                float32_elements,
                float64_elements,
                bigint64_elements,
                biguint64_elements,
                float16_elements,
            ];
            let mut elements_kinds: [i32; 12] = [
                ElementsKind::UINT8_ELEMENTS as i32,
                ElementsKind::UINT8_CLAMPED_ELEMENTS as i32,
                ElementsKind::INT8_ELEMENTS as i32,
                ElementsKind::UINT16_ELEMENTS as i32,
                ElementsKind::INT16_ELEMENTS as i32,
                ElementsKind::UINT32_ELEMENTS as i32,
                ElementsKind::INT32_ELEMENTS as i32,
                ElementsKind::FLOAT32_ELEMENTS as i32,
                ElementsKind::FLOAT64_ELEMENTS as i32,
                ElementsKind::BIGINT64_ELEMENTS as i32,
                ElementsKind::BIGUINT64_ELEMENTS as i32,
                ElementsKind::FLOAT16_ELEMENTS as i32,
            ];
            let typed_elements_kind_count = (ElementsKind::LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                + 1) as usize;
            rt::dcheck!(typed_elements_kind_count == rt::len(elements_kinds.p()));
            rt::dcheck!(typed_elements_kind_count == rt::len(elements_kind_labels.p()));
            self.switch_i32(
                elements_kind.to_node_ptr(),
                miss,
                elements_kinds.p().cast(),
                elements_kind_labels.p().cast(),
                typed_elements_kind_count,
            );
        }
        if !matches!(access_mode, LoadAccessMode::Has) {
            self.bind(uint8_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"UINT8_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_475_VALUE.p() }),
            )); // Handles UINT8_CLAMPED_ELEMENTS too.
            let element = TNode::<Int32T>::from_t_node_uint8_t(self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(intptr_index),
            ));
            exit_point.return_(TNode::from_t_node_smi(self.smi_from_int32(element)));
            self.bind(int8_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"INT8_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_367_VALUE.p() }),
            ));
            let element = TNode::<Int32T>::from_t_node_int8_t(self.load_with_offset::<Int8T, MachineTypeOf<Int8T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(intptr_index),
            ));
            exit_point.return_(TNode::from_t_node_smi(self.smi_from_int32(element)));
            self.bind(uint16_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"UINT16_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)));
            let element =
                TNode::<Int32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                    data_ptr.value().to_node_ptr(),
                    TNode::from_t_node_int_ptr_t(index),
                ));
            exit_point.return_(TNode::from_t_node_smi(self.smi_from_int32(element)));
            self.bind(int16_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"INT16_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1425_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)));
            let element = TNode::<Int32T>::from_t_node_int16_t(self.load_with_offset::<Int16T, MachineTypeOf<Int16T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(index),
            ));
            exit_point.return_(TNode::from_t_node_smi(self.smi_from_int32(element)));
            self.bind(uint32_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"UINT32_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1351_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)));
            let element = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(index),
            );
            exit_point.return_(TNode::from_t_node_number(self.change_uint32_to_tagged(element)));
            self.bind(int32_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"INT32_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1469_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)));
            let element = self.load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(index),
            );
            exit_point.return_(TNode::from_t_node_number(self.change_int32_to_tagged(element)));
            self.bind(float16_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"FLOAT16_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1602_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)));
            let raw_element = self.load_with_offset::<Float16RawBitsT, MachineTypeOf<Float16RawBitsT>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(index),
            );
            var_double_value.assign(self.change_float16_to_float64(raw_element));
            self.goto(rebox_double);
            self.bind(float32_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"FLOAT32_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1189_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)));
            let element = self.load_with_offset::<Float32T, MachineTypeOf<Float32T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(index),
            );
            var_double_value.assign(self.change_float32_to_float64(element));
            self.goto(rebox_double);
            self.bind(float64_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"FLOAT64_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_927_VALUE.p() }),
            ));
            let index = self.word_shl(intptr_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(3)));
            let element = self.load_with_offset::<Float64T, MachineTypeOf<Float64T>>(
                data_ptr.value().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(index),
            );
            var_double_value.assign(element);
            self.goto(rebox_double);
            self.bind(bigint64_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"BIGINT64_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_627_VALUE.p() }),
            ));
            exit_point.return_(TNode::from_t_node_numeric(self.load_fixed_typed_array_element_as_tagged(
                data_ptr.value(),
                self.unsigned_word_t(TNode::from_t_node_int_ptr_t(intptr_index)),
                ElementsKind::BIGINT64_ELEMENTS,
            )));
            self.bind(biguint64_elements);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"BIGUINT64_ELEMENTS".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1110_VALUE.p() }),
            ));
            exit_point.return_(TNode::from_t_node_numeric(self.load_fixed_typed_array_element_as_tagged(
                data_ptr.value(),
                self.unsigned_word_t(TNode::from_t_node_int_ptr_t(intptr_index)),
                ElementsKind::BIGUINT64_ELEMENTS,
            )));
        }
    }

    pub unsafe fn invalidate_validity_cell_if_prototype(
        &self,
        map: TNode<Map>,
        maybe_bitfield3: optional_3<TNode<Uint32T>>,
    ) {
        rt::object!(
            is_prototype =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            cont = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let bitfield3: TNode<Uint32T> =
            if maybe_bitfield3.to_bool() { *maybe_bitfield3.value_mut() } else { self.load_map_bit_field3(map) };
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_set_word32_with_mask(
                    TNode::from_t_node_uint32_t(bitfield3),
                    <BitField<bool, 20, 1>>::MASK_BOOL,
                ),
            ),
            is_prototype,
            cont,
            BranchHint::None,
        );
        self.bind(is_prototype);
        let maybe_prototype_info =
            self.load_object_field(TNode::from_t_node_map(map), offset_of!(Map, transitions_or_prototype_info) as i32);
        // If there's no prototype info then there's nothing to invalidate.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_prototype_info))),
            cont,
            GotoHint::None,
        );
        let function = self.external_constant(ExternalReference::invalidate_prototype_chains_function());
        self.call_c_function_with_carg::<Map>(
            function.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<Map>>, _, _, MachineType, TNode<Map>>(MachineType::AnyTagged(), map),
        );
        self.goto(cont);
        self.bind(cont);
    }

    // KeyedLoadIC_Generic implementation.

    pub unsafe fn generic_element_load(
        &self,
        lookup_start_object: TNode<JSAnyNotSmi>,
        lookup_start_object_map: TNode<Map>,
        lookup_start_object_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        slow: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"integer index".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_905_VALUE.p() }),
        ));
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            if_custom =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_element_hole =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_oob = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        self.goto_if(
            TNode::from_t_node(self.is_custom_elements_receiver_instance_type(lookup_start_object_instance_type)),
            if_custom,
            GotoHint::None,
        );
        let elements_kind = self.load_map_elements_kind(lookup_start_object_map);
        let is_jsarray_condition = self.is_js_array_instance_type(lookup_start_object_instance_type);
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_double_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            rebox_double = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_double_value.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Unimplemented elements kinds fall back to a runtime call.
        let unimplemented_elements_kind = slow;
        self.emit_element_load(
            TNode::from_t_node_js_any_not_smi(lookup_start_object),
            TNode::from_t_node_int32_t(elements_kind),
            index,
            is_jsarray_condition,
            if_element_hole,
            rebox_double,
            var_double_value,
            unimplemented_elements_kind,
            if_oob,
            slow,
            direct_exit.p(),
            LoadAccessMode::Load,
        );
        self.bind(rebox_double);
        self.return_(TNode::from_t_node_heap_number(self.allocate_heap_number_with_value(var_double_value.value())));
        self.bind(if_oob);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"out of bounds".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_301_VALUE.p() }),
        ));
        // On TypedArrays, all OOB loads (positive and negative) return undefined
        // without ever checking the prototype chain.
        self.goto_if(
            TNode::from_t_node(self.is_js_typed_array_instance_type(lookup_start_object_instance_type)),
            return_undefined,
            GotoHint::None,
        );
        // Positive OOB indices within elements index range are effectively the same
        // as hole loads. Larger keys and negative keys are named loads.
        if self.is64() {
            self.branch_integral_t(
                TNode::from_t_node(self.uint_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(JSObject::MAX_ELEMENT_INDEX as isize)),
                )),
                if_element_hole,
                slow,
                BranchHint::None,
            );
        } else {
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                )),
                slow,
                if_element_hole,
                BranchHint::None,
            );
        }
        self.bind(if_element_hole);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"found the hole".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_143_VALUE.p() }),
        ));
        self.branch_if_prototypes_have_no_elements(lookup_start_object_map, return_undefined, slow);
        self.bind(if_custom);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"check if string".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_934_VALUE.p() }),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.is_string_instance_type(lookup_start_object_instance_type)),
            slow,
            GotoHint::None,
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"load string character".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1092_VALUE.p() }),
        ));
        let length = self.load_string_length_as_word(cast!(self, lookup_start_object, JSAnyNotSmi, String));
        self.goto_if_not(
            TNode::from_t_node(
                self.uint_ptr_less_than(TNode::from_t_node_int_ptr_t(index), TNode::from_t_node_int_ptr_t(length)),
            ),
            slow,
            GotoHint::None,
        );
        self.tail_call_builtin_with_2_args::<JSAnyNotSmi, IntPtrT>(
            builtin::StringCharAt,
            TNode::from_t_node_smi(self.no_context_constant()),
            lookup_start_object,
            index,
        );
        self.bind(return_undefined);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    pub unsafe fn generic_property_load(
        &self,
        lookup_start_object: TNode<JSAnyNotSmi>,
        lookup_start_object_map: TNode<Map>,
        lookup_start_object_instance_type: TNode<Int32T>,
        p: Ptr<LoadICParameters>,
        slow: Ptr<CodeAssemblerLabel>,
        use_stub_cache: AccessorAssemblerUseStubCache,
    ) {
        // DCHECK_EQ(lookup_start_object, p->lookup_start_object());
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"key is unique name".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1104_VALUE.p() }),
        ));
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_holder_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_holder_instance_type = TypedCodeAssemblerVariable::<Int32T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_found_on_lookup_start_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_property_dictionary =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            lookup_prototype_chain =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            special_receiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            primitive_receiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            prototype_loop = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_holder_map.cast(), var_holder_instance_type.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        let name = cast!(self, p.name(), Object, Name);
        // Receivers requiring non-standard accesses (interceptors, access
        // checks) are handled in the runtime.
        self.goto_if(
            TNode::from_t_node(self.is_special_receiver_instance_type(lookup_start_object_instance_type)),
            special_receiver,
            GotoHint::None,
        );
        // Check if the lookup_start_object has fast or slow properties.
        let bitfield3 = self.load_map_bit_field3(lookup_start_object_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(bitfield3)),
            ),
            if_property_dictionary,
            GotoHint::None,
        );
        {
            // Try looking up the property on the lookup_start_object; if unsuccessful,
            // look for a handler in the stub cache. Its primary table was tried before,
            // see keyed_load_ic_megamorphic_fast().
            let stub_cache = self.isolate().load_stub_cache();
            let descriptors = self.load_map_descriptors(lookup_start_object_map);
            rt::object!(
                if_descriptor_found =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                try_stub_cache =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Int32T>,
                var_cached_index = TypedCodeAssemblerVariable::<Int32T>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(self.base_code_assembler.p())
            );
            let notfound: Ptr<CodeAssemblerLabel> =
                if matches!(use_stub_cache, AccessorAssemblerUseStubCache::UseStubCache) {
                    try_stub_cache
                } else {
                    lookup_prototype_chain
                };
            self.cached_descriptor_lookup(
                name,
                lookup_start_object_map,
                descriptors,
                bitfield3,
                if_descriptor_found,
                var_name_index,
                notfound,
                var_cached_index,
            );
            self.bind(if_descriptor_found);
            self.load_property_from_fast_object(
                TNode::from_t_node_js_any_not_smi(lookup_start_object),
                lookup_start_object_map,
                descriptors,
                var_name_index.value(),
                var_details,
                var_value,
            );
            if matches!(use_stub_cache, AccessorAssemblerUseStubCache::UseStubCache) {
                // Add a handler to the stub cache, but only at the second use, so that
                // names that are used once don't displace the others.
                self.goto_if(
                    TNode::from_t_node(self.int32_less_than(
                        TNode::from_t_node_int32_t(var_cached_index.value()),
                        TNode::from_t_node_int32_t(self.int32_constant(0)),
                    )),
                    if_found_on_lookup_start_object,
                    GotoHint::None,
                );
                self.goto_if(
                    TNode::from_t_node(self.is_undefined(
                        TNode::from_t_node_heap_object(p.vector()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_268_VALUE.p() }),
                    )),
                    if_found_on_lookup_start_object,
                    GotoHint::None,
                );
                self.update_stub_cache_for_field(
                    stub_cache,
                    lookup_start_object_map,
                    name,
                    var_cached_index.value(),
                    var_details.value(),
                );
            }
            self.goto(if_found_on_lookup_start_object);
            if matches!(use_stub_cache, AccessorAssemblerUseStubCache::UseStubCache) {
                // DCHECK_EQ(lookup_start_object, p->receiver_and_lookup_start_object());
                rt::object!(
                    probe_stub_cache = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.bind(try_stub_cache);
                // When there is no feedback vector don't use stub cache.
                self.goto_if_not(
                    TNode::from_t_node(self.is_undefined(
                        TNode::from_t_node_heap_object(p.vector()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_11_VALUE.p() }),
                    )),
                    probe_stub_cache,
                    GotoHint::None,
                );
                // Fall back to the slow path for private symbols.
                self.branch_integral_t(
                    TNode::from_t_node(
                        self.base_torque_generated_exported_macros_assembler
                            .IsPrivateSymbol(TNode::from_t_node_name(name)),
                    ),
                    slow,
                    lookup_prototype_chain,
                    BranchHint::None,
                );
                self.bind(probe_stub_cache);
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"stub cache probe for fast property load".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1140_VALUE.p() }),
                ));
                rt::object!(
                    TypedCodeAssemblerVariable<MaybeObject>,
                    var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    found_handler = CodeAssemblerLabel::construct_with_merged_variable(
                        self.base_code_assembler.p(),
                        var_handler.cast(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    stub_cache_miss = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.try_probe_stub_cache_table(
                    stub_cache,
                    AccessorAssemblerStubCacheTable::Secondary,
                    self.stub_cache_secondary_offset(name, lookup_start_object_map),
                    TNode::from_t_node_name(name),
                    lookup_start_object_map,
                    found_handler,
                    var_handler,
                    stub_cache_miss,
                );
                self.bind(found_handler);
                self.tail_call_builtin_with_5_args::<JSAny, Name, TaggedIndex, MaybeObject, HeapObject>(
                    builtin::LoadIC_Handler,
                    TNode::from_t_node_context(p.context()),
                    p.receiver_and_lookup_start_object(),
                    name,
                    p.slot(),
                    var_handler.value(),
                    p.vector(),
                );
                self.bind(stub_cache_miss);
                // TODO(jkummerow): Check if the property exists on the prototype
                // chain. If it doesn't, then there's no point in missing.
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"KeyedLoadGeneric_miss".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1345_VALUE.p() }),
                ));
                self.tail_call_runtime_with_4_args_2::<JSAny, Name, TaggedIndex, HeapObject>(
                    FunctionId::KeyedLoadIC_Miss,
                    TNode::from_t_node_context(p.context()),
                    p.receiver_and_lookup_start_object(),
                    name,
                    p.slot(),
                    p.vector(),
                );
            }
        }
        self.bind(if_property_dictionary);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"dictionary property load".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_730_VALUE.p() }),
            ));
            // We checked for LAST_CUSTOM_ELEMENTS_RECEIVER before, which rules out
            // seeing global objects here (which would need special handling).

            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, lookup_start_object, JSAnyNotSmi, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, name, dictionary_found, var_name_index, lookup_prototype_chain, LookupMode::FindExisting);
            self.bind(dictionary_found);
            self.load_property_from_dictionary_name_dictionary(
                properties,
                var_name_index.value(),
                var_details,
                var_value,
            );
            self.goto(if_found_on_lookup_start_object);
        }
        self.bind(if_found_on_lookup_start_object);
        let expected_receiver_mode: ExpectedReceiverMode = if p.is_load_super_ic() {
            ExpectedReceiverMode::ExpectingAnyReceiver
        } else {
            ExpectedReceiverMode::ExpectingJSReceiver
        };
        let value = cast!(
            self,
            self.call_getter_if_accessor_and_bailout_on_lazy_closures(
                var_value.value(),
                optional_3::<TNode<JSReceiver>>::from_value_checked_node(Ptr::to(
                    &mut self.cast_t_node::<JSAnyNotSmi>(lookup_start_object, Ptr::new(rt::EMPTY.as_ptr()))
                )),
                var_details.value(),
                p.context(),
                p.receiver(),
                expected_receiver_mode,
                p.name(),
                slow,
                GetOwnPropertyMode::CallJSGetterDontUseCachedName
            ),
            Object,
            JSAnyOrSharedFunctionInfo
        );
        self.goto_if_lazy_closure(value, slow);
        self.return_(TNode::from_t_node_js_any_or_shared_function_info(value));
        self.bind(special_receiver);
        self.goto_if(
            TNode::from_t_node(self.is_primitive_instance_type(lookup_start_object_instance_type)),
            primitive_receiver,
            GotoHint::None,
        );
        // TODO(ishell): Consider supporting WasmObjects.
        // TODO(jkummerow): Consider supporting JSModuleNamespace.
        self.goto_if_not(
            TNode::from_t_node(
                self.instance_type_equal(lookup_start_object_instance_type, instance_types::JS_PROXY_TYPE as i32),
            ),
            slow,
            GotoHint::None,
        );
        // Private field/symbol lookup is not supported.
        self.goto_if(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(TNode::from_t_node_name(name)),
            ),
            slow,
            GotoHint::None,
        );
        direct_exit.return_call_builtin_with_4_args(
            builtin::ProxyGetProperty,
            p.context(),
            lookup_start_object,
            name,
            p.receiver(),
            self.smi_constant_on_non_existent(OnNonExistent::ReturnUndefined),
        );
        self.bind(primitive_receiver);
        {
            // A string has its length itself (and its characters, but {name} isn't an
            // index). All else comes from the prototypes. The first of them is that of
            // the wrapper that the current native context would make, see
            // Map::get_prototype_chain_root_map().
            rt::object!(
                lookup_prototypes =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(TNode::from_t_node_name(name)),
                ),
                slow,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_name(name),
                    TNode::from_t_node_internalized_string_read_only(self.length_string_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1958_VALUE.p() }),
                )),
                lookup_prototypes,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_string_instance_type(lookup_start_object_instance_type)),
                lookup_prototypes,
                GotoHint::None,
            );
            self.return_(TNode::from_t_node_smi(self.load_string_length_as_smi(cast!(
                self,
                lookup_start_object,
                JSAnyNotSmi,
                String
            ))));
            self.bind(lookup_prototypes);
            let constructor_function_index = self.load_map_constructor_function_index(lookup_start_object_map);
            self.goto_if(
                TNode::from_t_node(self.int_ptr_equal(
                    TNode::from_t_node_int_ptr_t(constructor_function_index),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(Map::NO_CONSTRUCTOR_FUNCTION_INDEX as isize)),
                )),
                slow,
                GotoHint::None,
            );
            let constructor = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(
                    TNode::from_t_node_native_context(self.load_native_context(p.context())),
                    constructor_function_index
                ),
                Object,
                JSFunction
            );
            var_holder_map.assign(self.load_js_function_initial_map(constructor, slow));
            var_holder_instance_type.assign(self.int32_constant(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32));
            self.goto(prototype_loop);
        }
        self.bind(lookup_prototype_chain);
        rt::object!(
            return_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_private_symbol =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        var_holder_map.assign(lookup_start_object_map);
        var_holder_instance_type.assign(lookup_start_object_instance_type);
        self.goto_if(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(TNode::from_t_node_name(name)),
            ),
            is_private_symbol,
            GotoHint::None,
        );
        self.goto(prototype_loop);
        self.bind(prototype_loop);
        {
            // Bailout if it can be an integer indexed exotic case.
            self.goto_if(
                TNode::from_t_node(self.is_js_typed_array_instance_type(var_holder_instance_type.value())),
                slow,
                GotoHint::None,
            );
            let proto = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(var_holder_map.value()));
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(proto),
                    TNode::from_t_node_null_read_only(self.null_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1898_VALUE.p() }),
                )),
                return_undefined,
                GotoHint::None,
            );
            let proto_map = self.load_map(proto);
            let proto_instance_type = self.load_map_instance_type(proto_map);
            var_holder_map.assign(proto_map);
            var_holder_instance_type.assign(TNode::<Int32T>::from_t_node_uint16_t(proto_instance_type));
            rt::object!(
                next_proto =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                return_value = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_value.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                goto_slow =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.try_get_own_property(
                p.context(),
                p.receiver(),
                cast!(self, proto, HeapObject, JSReceiver),
                proto_map,
                TNode::from_t_node_uint16_t(proto_instance_type),
                name,
                return_value,
                var_value,
                next_proto,
                goto_slow,
                ExpectedReceiverMode::ExpectingAnyReceiver,
            );
            // This trampoline and the next are required to appease Turbofan's
            // variable merging.
            self.bind(next_proto);
            self.goto(prototype_loop);
            self.bind(goto_slow);
            self.goto(slow);
            self.bind(return_value);
            self.goto_if_lazy_closure(cast!(self, var_value.value(), Object, JSAnyOrSharedFunctionInfo), slow);
            self.return_(var_value.value());
        }
        self.bind(is_private_symbol);
        // For private names that don't exist on the receiver, we bail
        // to the runtime to throw. For private symbols, we just return
        // undefined.
        self.branch_integral_t(
            TNode::from_t_node(self.is_any_private_name(cast!(self, name, Name, Symbol))),
            slow,
            return_undefined,
            BranchHint::None,
        );
        self.bind(return_undefined);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    // Stub cache access helpers.

    pub unsafe fn stub_cache_primary_offset(&self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        // Compute the hash of the name (use entire hash field).
        let raw_hash_field = self.base_torque_generated_exported_macros_assembler.LoadNameRawHashField(name);
        self.stub_cache_primary_offset_uint32_t(raw_hash_field, map)
    }

    pub unsafe fn stub_cache_primary_offset_uint32_t(
        &self,
        raw_hash_field: TNode<Uint32T>,
        map: TNode<Map>,
    ) -> TNode<IntPtrT> {
        // Using only the low bits in 64-bit mode is unlikely to increase the
        // risk of collision even if the heap is spread over an area larger than
        // 4Gb (and not at all if it isn't). The bits that the shift would bring in
        // from the upper half are masked out below.
        const { assert!(2 * StubCache::PRIMARY_TABLE_BITS + StubCache::CACHE_INDEX_SHIFT <= 32) };
        let map_word = self.unsigned(TNode::from_t_node_int32_t(
            self.truncate_int_ptr_to_int32(self.bitcast_tagged_to_word(TNode::from_t_node_map(map))),
        ));
        let map32 = self.word32_xor(
            TNode::from_t_node_uint32_t(map_word),
            self.word32_shr_word32_t_i32(TNode::from_t_node_uint32_t(map_word), StubCache::PRIMARY_TABLE_BITS),
        );
        // Base the offset on a simple combination of name and map.
        let hash = self.int32_add_word32_t(TNode::from_t_node_uint32_t(raw_hash_field), map32);
        let mask = ((StubCache::PRIMARY_TABLE_SIZE - 1) << StubCache::CACHE_INDEX_SHIFT) as u32;
        let result = self.change_uint32_to_word(
            self.word32_and_2_word32_ts(hash, TNode::from_t_node_int32_t(self.int32_constant(mask as i32))),
        );
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(result))
    }

    pub unsafe fn stub_cache_secondary_offset(&self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        // See v8::internal::StubCache::secondary_offset().

        // Use the seed from the primary cache in the secondary cache.
        let name32 = self.truncate_int_ptr_to_int32(self.bitcast_tagged_to_word(TNode::from_t_node_name(name)));
        let map32 = self.truncate_int_ptr_to_int32(self.bitcast_tagged_to_word(TNode::from_t_node_map(map)));
        // Base the offset on a simple combination of name and map.
        let hash_a = TNode::<Word32T>::from_t_node_int32_t(self.int32_add(map32, name32));
        let hash_b = self.word32_shr_word32_t_i32(hash_a, StubCache::SECONDARY_TABLE_BITS);
        let hash = self.int32_add_word32_t(hash_a, hash_b);
        let mask = (StubCache::SECONDARY_TABLE_SIZE - 1) << StubCache::CACHE_INDEX_SHIFT;
        let result = self.change_uint32_to_word(
            self.word32_and_2_word32_ts(hash, TNode::from_t_node_int32_t(self.int32_constant(mask))),
        );
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(result))
    }

    pub unsafe fn try_probe_stub_cache_table(
        &self,
        stub_cache: Ptr<StubCache>,
        table_id: AccessorAssemblerStubCacheTable,
        mut entry_offset: TNode<IntPtrT>,
        name: TNode<Object>,
        map: TNode<Map>,
        if_handler: Ptr<CodeAssemblerLabel>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_miss: Ptr<CodeAssemblerLabel>,
    ) {
        let table = StubCacheTable::from_raw(table_id as u32);
        // The {table_offset} holds the entry offset times four (due to masking
        // and shifting optimizations).
        let multiplier = (size_of::<StubCacheEntry>() >> StubCache::CACHE_INDEX_SHIFT) as i32;
        entry_offset = self.int_ptr_mul(entry_offset, self.int_ptr_constant(multiplier as isize));
        let key_base = self.external_constant(ExternalReference::create_sc_table_reference(Ptr::to(
            &mut stub_cache.key_reference(table),
        )));
        // Check that the key in the entry matches the name. The key of an empty
        // entry is Smi zero, which never equals a name.
        const { assert!(0 == offset_of!(StubCacheEntry, key)) };
        let cached_key = self.load_with_offset::<Object, MachineTypeOfObject>(
            key_base.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(entry_offset),
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(name),
                TNode::from_t_node_object(cached_key),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_45_VALUE.p() }),
            )),
            if_miss,
            GotoHint::None,
        );
        // Check that the map in the entry matches.
        let cached_map = self.load_with_offset::<Object, MachineTypeOfObject>(
            key_base.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(
                self.int_ptr_add(entry_offset, self.int_ptr_constant(offset_of!(StubCacheEntry, map) as isize)),
            ),
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_map(map),
                TNode::from_t_node_object(cached_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_879_VALUE.p() }),
            )),
            if_miss,
            GotoHint::None,
        );
        let handler = self.reinterpret_cast::<MaybeObject>(
            self.load_machine_type_with_offset(
                MachineType::AnyTagged(),
                key_base.to_node_ptr(),
                self.int_ptr_add(entry_offset, self.int_ptr_constant(offset_of!(StubCacheEntry, value) as isize))
                    .to_node_ptr(),
            ),
        );
        // We found the handler.
        var_handler.assign(handler);
        self.goto(if_handler);
    }

    pub unsafe fn try_probe_stub_cache(
        &self,
        stub_cache: Ptr<StubCache>,
        lookup_start_object: TNode<JSAny>,
        lookup_start_object_map: TNode<Map>,
        name: TNode<Name>,
        if_handler: Ptr<CodeAssemblerLabel>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_miss: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            try_secondary =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let counters = self.isolate().counters();
        self.increment_counter(counters.megamorphic_stub_cache_probes(), 1);
        // Probe the primary table.
        let primary_offset = self.stub_cache_primary_offset(name, lookup_start_object_map);
        self.try_probe_stub_cache_table(
            stub_cache,
            AccessorAssemblerStubCacheTable::Primary,
            primary_offset,
            TNode::from_t_node_name(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            try_secondary,
        );
        self.bind(try_secondary);
        // Probe the secondary table.
        let secondary_offset = self.stub_cache_secondary_offset(name, lookup_start_object_map);
        self.try_probe_stub_cache_table(
            stub_cache,
            AccessorAssemblerStubCacheTable::Secondary,
            secondary_offset,
            TNode::from_t_node_name(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            miss,
        );
        self.bind(miss);
        self.increment_counter(counters.megamorphic_stub_cache_misses(), 1);
        self.goto(if_miss);
    }

    /// Adds a handler for an own property, if {details} say that it is a field.
    pub unsafe fn update_stub_cache_for_field(
        &self,
        stub_cache: Ptr<StubCache>,
        map: TNode<Map>,
        name: TNode<Name>,
        descriptor_index: TNode<Int32T>,
        details: TNode<Uint32T>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            update_primary =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Only data in fields. See LoadHandler::load_field().
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                self.word32_and_2_word32_ts(
                    TNode::from_t_node_uint32_t(details),
                    TNode::from_t_node_int32_t(self.int32_constant(
                        (<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
                            | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION)
                            as i32,
                    )),
                ),
                TNode::from_t_node_int32_t(self.int32_constant(
                    (<BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data)
                        | <BitField<PropertyLocation, 5, 1>>::encode(PropertyLocation::Field))
                        as i32,
                )),
            )),
            done,
            GotoHint::None,
        );
        let is_double = self.word32_equal_word32_t(
            TNode::from_t_node_uint32_t(
                self.decode_word32::<{ BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 3, u32>::MASK_U32 }>(
                    TNode::from_t_node_uint32_t(details),
                ),
            ),
            TNode::from_t_node_int32_t(self.int32_constant(RepresentationKind::Double as i32)),
        );
        let encode = move |value: TNode<Word32T>, shift: i32| {
            self.word32_shl_word32_t(value, TNode::from_t_node_int32_t(self.int32_constant(shift)))
        };
        let mut config = self.word32_or_word32_t(
            TNode::from_t_node_int32_t(
                self.int32_constant(<BitField<LoadHandlerKind, 0, 4>>::encode(LoadHandlerKind::Field) as i32),
            ),
            encode(
                TNode::<Word32T>::from_t_node_uint32_t(
                    self.decode_word32::<{ BIT_FIELD_SHIFT_19 }, { <BitField<u16, 19, 11>>::MASK_U16 }>(
                        TNode::from_t_node_uint32_t(details),
                    ),
                ),
                BIT_FIELD_SHIFT_6,
            ),
        );
        config = self.word32_or_word32_t(
            config,
            encode(
                TNode::<Word32T>::from_t_node_uint32_t(
                    self.decode_word32::<{ BIT_FIELD_SHIFT_30 }, { <BitField<bool, 30, 1>>::MASK_BOOL }>(
                        TNode::from_t_node_uint32_t(details),
                    ),
                ),
                BIT_FIELD_SHIFT_17,
            ),
        );
        config = self.word32_or_word32_t(config, encode(TNode::<Word32T>::from_t_node(is_double), BIT_FIELD_SHIFT_18));
        config = self.word32_or_word32_t(
            config,
            encode(TNode::<Word32T>::from_t_node_int32_t(descriptor_index), BIT_FIELD_SHIFT_19),
        );
        let handler = self.smi_from_int32(self.signed(config));
        // See StubCache::Set().
        let entry_offset = move |offset: TNode<IntPtrT>, field: usize| -> TNode<IntPtrT> {
            let multiplier = (size_of::<StubCacheEntry>() >> StubCache::CACHE_INDEX_SHIFT) as i32;
            self.int_ptr_add(
                self.int_ptr_mul(offset, self.int_ptr_constant(multiplier as isize)),
                self.int_ptr_constant(field as isize),
            )
        };
        let store = move |table: TNode<ExternalReference>,
                          offset: TNode<IntPtrT>,
                          key: TNode<Object>,
                          value: TNode<Object>,
                          map: TNode<Object>| {
            // No write barrier: the GC clears the cache.
            self.unsafe_store_no_write_barrier_with_value(
                MachineRepresentation::Tagged,
                table.to_node_ptr(),
                entry_offset(offset, offset_of!(StubCacheEntry, key)).to_node_ptr(),
                key.to_node_ptr(),
            );
            self.unsafe_store_no_write_barrier_with_value(
                MachineRepresentation::Tagged,
                table.to_node_ptr(),
                entry_offset(offset, offset_of!(StubCacheEntry, value)).to_node_ptr(),
                value.to_node_ptr(),
            );
            self.unsafe_store_no_write_barrier_with_value(
                MachineRepresentation::Tagged,
                table.to_node_ptr(),
                entry_offset(offset, offset_of!(StubCacheEntry, map)).to_node_ptr(),
                map.to_node_ptr(),
            );
        };
        let primary = self.external_constant(ExternalReference::create_sc_table_reference(Ptr::to(
            &mut stub_cache.key_reference(StubCacheTable::Primary),
        )));
        let secondary = self.external_constant(ExternalReference::create_sc_table_reference(Ptr::to(
            &mut stub_cache.key_reference(StubCacheTable::Secondary),
        )));
        let primary_offset = self.stub_cache_primary_offset(name, map);
        let old_map = self.load_with_offset::<Object, MachineTypeOfObject>(
            primary.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(entry_offset(primary_offset, offset_of!(StubCacheEntry, map))),
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(old_map))),
            update_primary,
            GotoHint::None,
        );
        let old_name = self.load_with_offset::<Object, MachineTypeOfObject>(
            primary.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(entry_offset(primary_offset, offset_of!(StubCacheEntry, key))),
        );
        let old_handler = self.unchecked_cast_t_node::<Object, MaybeObject>(self.reinterpret_cast::<MaybeObject>(
            self.load_machine_type_with_offset(
                MachineType::AnyTagged(),
                primary.to_node_ptr(),
                entry_offset(primary_offset, offset_of!(StubCacheEntry, value)).to_node_ptr(),
            ),
        ));
        store(
            secondary,
            self.stub_cache_secondary_offset(cast!(self, old_name, Object, Name), cast!(self, old_map, Object, Map)),
            old_name,
            old_handler,
            old_map,
        );
        self.goto(update_primary);
        self.bind(update_primary);
        store(
            primary,
            primary_offset,
            TNode::<Object>::from_t_node_name(name),
            TNode::<Object>::from_t_node_smi(handler),
            TNode::<Object>::from_t_node_map(map),
        );
        self.goto(done);
        self.bind(done);
    }

    /// These look for a handler in the stub cache, run it if it is one of the most
    /// frequent ones, and return the result.
    pub unsafe fn load_ic_megamorphic_fast(
        &self,
        context: TNode<Context>,
        mut receiver: TNode<JSAny>,
        name: TNode<Name>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut receiver_map = TNode::<Map>::new();
        let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(receiver));
        Ptr::to(&mut tie_with_2_args(receiver.p(), receiver_map.p())).assign_move::<TNode<Map>, _>(t.p());
        self.try_probe_stub_cache(
            self.isolate().load_stub_cache(),
            receiver,
            receiver_map,
            name,
            if_handler,
            var_handler,
            miss,
        );
        self.bind(if_handler);
        self.load_ic_frequent_handler(context, receiver, var_handler.value(), if_other_handler, miss);
    }

    pub unsafe fn keyed_load_ic_megamorphic_fast(
        &self,
        context: TNode<Context>,
        mut receiver: TNode<JSAny>,
        key: TNode<Object>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        if_not_found: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(key))),
            if_not_found,
            GotoHint::None,
        );
        let mut receiver_map = TNode::<Map>::new();
        let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(receiver));
        Ptr::to(&mut tie_with_2_args(receiver.p(), receiver_map.p())).assign_move::<TNode<Map>, _>(t.p());
        // The keys of the stub cache are unique names. So if {key} is there it is a
        // unique name, and it takes no other check to know that. If it's something
        // else, what is read here as its hash is some other field.
        let raw_hash_field = self
            .base_torque_generated_exported_macros_assembler
            .LoadNameRawHashField(self.unchecked_cast_t_node::<Name, Object>(key));
        self.try_probe_stub_cache_table(
            self.isolate().load_stub_cache(),
            AccessorAssemblerStubCacheTable::Primary,
            self.stub_cache_primary_offset_uint32_t(raw_hash_field, receiver_map),
            key,
            receiver_map,
            if_handler,
            var_handler,
            if_not_found,
        );
        self.bind(if_handler);
        self.load_ic_frequent_handler(context, receiver, var_handler.value(), if_other_handler, if_not_found);
    }

    /// Runs {handler} and returns the result: own fields that aren't doubles,
    /// constants and getters of prototypes, properties that don't exist. All
    /// others are for the builtin LoadIC_Handler.
    pub unsafe fn load_ic_frequent_handler(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        handler: TNode<MaybeObject>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        // Nothing here makes a call that isn't a tail call. So builtins that use this
        // need no frame, as long as they leave by tail calls, too.
        rt::object!(
            if_data_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(self.tagged_is_smi(handler)), if_data_handler, GotoHint::None);
        {
            // An own field, but not a double.
            rt::object!(
                if_in_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_out_of_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let handler_word = self.smi_to_int32(cast!(self, handler, MaybeObject, Smi));
            let offset = self.int_ptr_mul(self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 11, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 11, u32>::MASK_U32 }>(TNode::from_t_node_int32_t(handler_word)))), self.int_ptr_constant(TAGGED_SIZE as isize));
            let kind = TNode::<Word32T>::from_t_node_int32_t(self.word32_and(
                handler_word,
                self.int32_constant(
                    (<BitField<LoadHandlerKind, 0, 4>>::MASK_LOAD_HANDLER_KIND
                        | <BitField<bool, 17, 1>>::MASK_BOOL
                        | <BitField<bool, 18, 1>>::MASK_BOOL) as i32,
                ),
            ));
            let field: i32 = 5;
            let field_in_object: i32 = 131077;
            self.goto_if(
                TNode::from_t_node(
                    self.word32_equal_word32_t(kind, TNode::from_t_node_int32_t(self.int32_constant(field_in_object))),
                ),
                if_in_object,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(
                    self.word32_equal_word32_t(kind, TNode::from_t_node_int32_t(self.int32_constant(field))),
                ),
                if_out_of_object,
                if_other_handler,
                BranchHint::None,
            );
            self.bind(if_in_object);
            self.return_(self.load_object_field_int_ptr_t(cast!(self, receiver, JSAny, HeapObject), offset));
            self.bind(if_out_of_object);
            self.return_(self.load_object_field_int_ptr_t(
                self.load_fast_properties(cast!(self, receiver, JSAny, JSReceiver), true),
                offset,
            ));
        }
        self.bind(if_data_handler);
        // A constant or a getter from the prototype chain, or a property that isn't
        // there.
        self.goto_if(TNode::from_t_node(self.is_weak_or_cleared(handler)), if_other_handler, GotoHint::None);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(self.load_map(cast!(self, handler, MaybeObject, HeapObject))),
                TNode::from_t_node_map_read_only(self.load_handler1_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_570_VALUE.p() }),
            )),
            if_other_handler,
            GotoHint::None,
        );
        let data_handler = cast!(self, handler, MaybeObject, DataHandler);
        self.load_ic_prototype_handler(
            context,
            receiver,
            data_handler,
            self.load_object_field(
                TNode::<HeapObject>::from_t_node_data_handler(data_handler),
                offset_of!(LoadHandler, base.smi_handler) as i32,
            ),
            if_other_handler,
            miss,
        );
    }

    /// The part of it for {handler}s with a validity cell. {smi_handler} says what
    /// to do.
    pub unsafe fn load_ic_prototype_handler(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        mut handler: TNode<DataHandler>,
        mut smi_handler: TNode<Object>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_constant =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_non_existent =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_accessor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let check_validity_cell = {
            let handler = handler.p();
            move || {
                self.check_prototype_validity_cell(
                    self.load_object_field(
                        TNode::<HeapObject>::from_t_node_data_handler(*handler),
                        offset_of!(LoadHandler, base.validity_cell) as i32,
                    ),
                    miss,
                );
            }
        };
        // Handlers that need more than the check of the cell have other bits set.
        let smi_handler = smi_handler.p();
        let is_kind = move |kind: DirectHandle<Smi, Handle<Smi>>| {
            self.tagged_equal(
                TNode::from_t_node_object(*smi_handler),
                TNode::from_t_node_smi(self.smi_constant_smi(kind.deref_smi())),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_860_VALUE.p() }),
            )
        };
        self.goto_if(
            TNode::from_t_node(is_kind(DirectHandle::<Smi, Handle<Smi>>::from_handle(
                LoadHandler::load_constant_from_prototype(self.isolate()),
            ))),
            if_constant,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(is_kind(DirectHandle::<Smi, Handle<Smi>>::from_handle(LoadHandler::load_non_existent(
                self.isolate(),
            )))),
            if_non_existent,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(is_kind(LoadHandler::load_accessor_from_prototype(self.isolate()))),
            if_accessor,
            if_other_handler,
            BranchHint::None,
        );
        self.bind(if_constant);
        check_validity_cell();
        let constant = self.load_handler_data_field(handler, 1);
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(constant)), if_smi, GotoHint::None);
        self.return_(TNode::from_t_node_heap_object(self.get_heap_object_assume_weak_with_if_cleared(constant, miss)));
        self.bind(if_smi);
        self.return_(self.unchecked_cast_t_node::<Object, MaybeObject>(constant));
        self.bind(if_non_existent);
        check_validity_cell();
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(if_accessor);
        check_validity_cell();
        let getter = self.get_heap_object_assume_weak_with_if_cleared(self.load_handler_data_field(handler, 1), miss);
        self.tail_call_js(
            Builtins::CallFunction(ConvertReceiverMode::NotNullOrUndefined),
            context,
            TNode::from_t_node_heap_object(getter),
            TNode::from_t_node_js_any(receiver),
            initializer_list::new(),
        );
    }

    /// The same for receivers in dictionary mode: own properties, and what
    /// load_ic_prototype_handler can do.
    pub unsafe fn load_ic_dictionary_handler(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        name: TNode<Name>,
        handler: TNode<MaybeObject>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        // This needs no frame either, see load_ic_frequent_handler().
        rt::object!(
            if_own = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_data_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(handler)),
            if_own,
            if_data_handler,
            BranchHint::None,
        );
        self.bind(if_own);
        {
            let handler_word = self.smi_to_int32(cast!(self, handler, MaybeObject, Smi));
            self.goto_if_not(TNode::from_t_node(self.word32_equal_word32_t(TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<LoadHandlerKind, 0, 4>>::MASK_LOAD_HANDLER_KIND }>(TNode::from_t_node_int32_t(handler_word))), TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Normal as i32)))), if_other_handler, GotoHint::None);
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, receiver, JSAny, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                found = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_accessor =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.lookup_normal_handler(
                TNode::from_t_node_name_dictionary(properties),
                name,
                TNode::from_t_node_int32_t(handler_word),
                found,
                var_name_index,
                miss,
            );
            self.bind(found);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            self.load_property_from_dictionary_name_dictionary(
                properties,
                var_name_index.value(),
                var_details,
                var_value,
            );
            self.goto_if_not(TNode::from_t_node(self.word32_equal_word32_t(TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND }>(TNode::from_t_node_uint32_t(var_details.value()))), TNode::from_t_node_int32_t(self.int32_constant(PropertyKind::Data as i32)))), if_accessor, GotoHint::None);
            self.goto_if_lazy_closure(
                cast!(self, var_value.value(), Object, JSAnyOrSharedFunctionInfo),
                if_other_handler,
            );
            self.return_(var_value.value());
            self.bind(if_accessor);
            self.goto_if_not(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsAccessorPair(cast!(
                    self,
                    var_value.value(),
                    Object,
                    HeapObject
                ))),
                if_other_handler,
                GotoHint::None,
            );
            let getter = cast!(
                self,
                self.load_accessor_pair_getter(cast!(self, var_value.value(), Object, AccessorPair)),
                Object,
                HeapObject
            );
            // Not for a class: Call() throws if it gets one, call_function() runs it.
            self.goto_if_not(
                TNode::from_t_node(self.is_in_range_instance_type(
                    TNode::from_t_node_uint16_t(self.load_instance_type(getter)),
                    instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
                    instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
                )),
                if_other_handler,
                GotoHint::None,
            );
            self.tail_call_js(
                Builtins::CallFunction(ConvertReceiverMode::NotNullOrUndefined),
                context,
                TNode::from_t_node_heap_object(getter),
                TNode::from_t_node_js_any(receiver),
                initializer_list::new(),
            );
        }
        self.bind(if_data_handler);
        // Something from the prototype chain. The map doesn't say whether the
        // receiver has the property itself, so look in its dictionary first.
        self.goto_if(TNode::from_t_node(self.is_weak_or_cleared(handler)), if_other_handler, GotoHint::None);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(self.load_map(cast!(self, handler, MaybeObject, HeapObject))),
                TNode::from_t_node_map_read_only(self.load_handler1_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1647_VALUE.p() }),
            )),
            if_other_handler,
            GotoHint::None,
        );
        let data_handler = cast!(self, handler, MaybeObject, DataHandler);
        let smi_handler = self.load_object_field(
            TNode::<HeapObject>::from_t_node_data_handler(data_handler),
            offset_of!(LoadHandler, base.smi_handler) as i32,
        );
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(smi_handler))),
            if_other_handler,
            GotoHint::None,
        );
        let lookup: i32 = 32;
        self.goto_if_not(
            TNode::from_t_node(self.is_set_smi(cast!(self, smi_handler, Object, Smi), lookup)),
            if_other_handler,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(cast!(self, self.load_slow_properties(cast!(self, receiver, JSAny, JSReceiver)), HeapObject, NameDictionary), name, if_other_handler, var_name_index, not_found, LookupMode::FindExisting);
        self.bind(not_found);
        self.load_ic_prototype_handler(
            context,
            receiver,
            data_handler,
            TNode::from_t_node_smi(self.smi_xor(cast!(self, smi_handler, Object, Smi), self.smi_constant_i32(lookup))),
            if_other_handler,
            miss,
        );
    }

    /// The same for stores. {receiver} becomes one without garbage in the upper
    /// half of a Smi.
    pub unsafe fn store_ic_megamorphic_fast(
        &self,
        context: TNode<Context>,
        receiver: Ptr<TNode<JSAny>>,
        name: TNode<Name>,
        value: TNode<Object>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut receiver_map = TNode::<Map>::new();
        let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(*receiver));
        Ptr::to(&mut tie_with_2_args(receiver, receiver_map.p())).assign_move::<TNode<Map>, _>(t.p());
        self.try_probe_stub_cache(
            self.isolate().store_stub_cache(),
            *receiver,
            receiver_map,
            name,
            if_handler,
            var_handler,
            miss,
        );
        self.bind(if_handler);
        self.store_ic_frequent_handler(*receiver, receiver_map, value, var_handler.value(), if_other_handler, miss);
    }

    /// Runs {handler} and returns {value}: fields that aren't constant, and new
    /// fields. All others are for the builtin StoreIC_Handler.
    pub unsafe fn store_ic_frequent_handler(
        &self,
        receiver: TNode<JSAny>,
        receiver_map: TNode<Map>,
        value: TNode<Object>,
        handler: TNode<MaybeObject>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        // As in load_ic_frequent_handler(), nothing here makes a call, except for an
        // allocation for which there is no room. So builtins that use this need no
        // frame in the frequent cases.
        rt::object!(
            if_smi_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(handler)), if_smi_handler, GotoHint::None);
        self.branch_integral_t(
            TNode::from_t_node(self.is_weak_or_cleared(handler)),
            if_transition,
            if_other_handler,
            BranchHint::None,
        );
        self.bind(if_smi_handler);
        {
            // A field that isn't constant.
            rt::object!(
                if_smi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_heap_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_any_heap_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_double =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                store_tagged =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let mut handler_word = self.smi_to_int32(cast!(self, handler, MaybeObject, Smi));
            let kind = TNode::<Word32T>::from_t_node_int32_t(self.word32_and(
                handler_word,
                self.int32_constant(
                    (<BitField<StoreHandlerKind, 0, 4>>::MASK_STORE_HANDLER_KIND
                        | <BitField<RepresentationKind, 17, 3>>::MASK_REPRESENTATION_KIND) as i32,
                ),
            ));
            let is_field = move |representation: RepresentationKind| {
                self.word32_equal_word32_t(
                    kind,
                    TNode::from_t_node_int32_t(self.int32_constant(
                        (<BitField<StoreHandlerKind, 0, 4>>::encode(StoreHandlerKind::Field)
                            | <BitField<RepresentationKind, 17, 3>>::encode(representation))
                            as i32,
                    )),
                )
            };
            let storage = {
                let handler_word = handler_word.p();
                move || -> TNode<HeapObject> {
                    let holder = cast!(self, receiver, JSAny, JSObject);
                    let a = self.is_set_word32::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(
                        *handler_word,
                    ));
                    rt::object!(
                        function_3<TNode<HeapObject>>,
                        t = function_3::<TNode<HeapObject>>::construct::<StoreICFrequentHandlerClosure>(
                            StoreICFrequentHandlerClosure { holder }
                        )
                    );
                    rt::scoped!(
                        function_3<TNode<HeapObject>>,
                        t_2 = rt::function!(
                            move || self.load_fast_properties(TNode::from_t_node_js_object(holder), true)
                        )
                    );
                    self.select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                        a,
                        t,
                        t_2.p(),
                        BranchHint::None,
                    )
                }
            };
            let offset = {
                let handler_word = handler_word.p();
                move || {
                    self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.times_tagged_size_uint_ptr_t(self.decode_word_from_word32::<u32, 20, 11, u32, { BIT_FIELD_SHIFT_20 }, { BitField::<u32, 20, 11, u32>::MASK_U32 }>(TNode::from_t_node_int32_t(*handler_word)))))
                }
            };
            let handler_word = handler_word.p();
            let descriptor = move || {
                self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 10, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 10, u32>::MASK_U32 }>(TNode::from_t_node_int32_t(*handler_word))))
            };
            self.goto_if(
                TNode::from_t_node(is_field(StoreHandler::ANY_HEAP_OBJECT)),
                if_any_heap_object,
                GotoHint::None,
            );
            self.goto_if(TNode::from_t_node(is_field(RepresentationKind::Smi)), if_smi, GotoHint::None);
            self.goto_if(TNode::from_t_node(is_field(RepresentationKind::HeapObject)), if_heap_object, GotoHint::None);
            self.goto_if(TNode::from_t_node(is_field(RepresentationKind::Tagged)), store_tagged, GotoHint::None);
            self.branch_integral_t(
                TNode::from_t_node(is_field(RepresentationKind::Double)),
                if_double,
                if_other_handler,
                BranchHint::None,
            );
            self.bind(if_smi);
            self.goto_if_not(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
                miss,
                GotoHint::None,
            );
            self.store_object_field_no_write_barrier::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                storage(),
                offset(),
                cast!(self, value, Object, Smi),
            );
            self.return_(value);
            self.bind(if_heap_object);
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
                miss,
                GotoHint::None,
            );
            self.check_heap_object_matches_field_type(
                self.load_descriptor_value_or_field_type(receiver_map, descriptor()),
                cast!(self, value, Object, HeapObject),
                miss,
            );
            self.goto(store_tagged);
            self.bind(if_any_heap_object);
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
                miss,
                store_tagged,
                BranchHint::None,
            );
            self.bind(store_tagged);
            self.store_object_field_int_ptr_t_object(storage(), offset(), value);
            self.return_(value);
            self.bind(if_double);
            // V8_ENABLE_UNDEFINED_DOUBLE
            let number = self.try_tagged_to_float64(value, Ptr::null(), miss);
            self.check_descriptor_considers_numbers_mutable(receiver_map, descriptor(), miss);
            self.store_heap_number_value(cast!(self, self.load_object_field_int_ptr_t(storage(), offset()), Object, Union<HeapNumber, UninitializedHeapNumber>), number);
            self.return_(value);
        }
        self.bind(if_transition);
        // A new field.
        let target = self.get_heap_object_assume_weak_with_if_cleared(handler, miss);
        self.goto_if(
            TNode::from_t_node(self.is_accessor_pair_map(
                TNode::from_t_node_map(self.load_map(target)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() }),
            )),
            if_other_handler,
            GotoHint::None,
        );
        let transition_map = cast!(self, target, HeapObject, Map);
        self.store_ic_transition_handler(
            cast!(self, receiver, JSAny, JSObject),
            transition_map,
            value,
            if_other_handler,
            miss,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreICFrequentHandlerClosure {
    pub holder: TNode<JSObject>,
}

impl StoreICFrequentHandlerClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<JSObject> { self.holder }
}

impl AccessorAssembler {
    /// The part of it for new fields.
    pub unsafe fn store_ic_transition_handler(
        &self,
        receiver: TNode<JSObject>,
        transition_map: TNode<Map>,
        value: TNode<Object>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        // The same as handle_store_ic_transition_map_handler_case(). The order of the loads
        // keeps few values alive, so that the registers suffice.
        self.check_prototype_validity_cell(
            self.load_object_field(
                TNode::from_t_node_map(transition_map),
                offset_of!(Map, prototype_validity_cell) as i32,
            ),
            miss,
        );
        let bitfield3 = self.load_map_bit_field3(transition_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(bitfield3)),
            ),
            miss,
            GotoHint::None,
        );
        let nof = self
            .decode_word_from_word32::<i32, 10, 10, u32, { BIT_FIELD_SHIFT_10 }, { <BitField<i32, 10, 10>>::MASK_I32 }>(
                TNode::from_t_node_uint32_t(bitfield3),
            );
        let last_key_index = self.signed_word_t(self.int_ptr_add_word_t(
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(DescriptorArray::to_key_index(-1) as isize)),
            self.int_ptr_mul_word_t(
                TNode::from_t_node_uint_ptr_t(nof),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(DescriptorArray::ENTRY_SIZE as isize)),
            ),
        ));
        let descriptors = self.load_map_descriptors(transition_map);
        let details = self.load_details_by_key_index(descriptors, last_key_index);
        let field_type = self.load_field_type_by_key_index(descriptors, last_key_index);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, self.base_code_assembler.p())
        );
        rt::object!(
            if_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_heap_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            type_checked = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_value.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_in_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_out_of_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_set_word32_with_mask(
                TNode::from_t_node_uint32_t(details),
                <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION,
            )),
            if_other_handler,
            GotoHint::None,
        );
        let representation = self.word32_and_2_word32_ts(
            TNode::from_t_node_uint32_t(details),
            TNode::from_t_node_int32_t(self.int32_constant(BitField::<u32, 6, 3, u32>::MASK_U32 as i32)),
        );
        let is_representation = move |kind: RepresentationKind| {
            self.word32_equal_word32_t(
                representation,
                TNode::from_t_node_int32_t(self.int32_constant(BitField::<u32, 6, 3, u32>::encode::<
                    { BitField::<u32, 6, 3, u32>::MAX },
                    { BIT_FIELD_SHIFT_6 },
                >(kind as u32) as i32)),
            )
        };
        self.goto_if(
            TNode::from_t_node(is_representation(RepresentationKind::HeapObject)),
            if_heap_object,
            GotoHint::None,
        );
        self.goto_if(TNode::from_t_node(is_representation(RepresentationKind::Smi)), if_smi, GotoHint::None);
        self.goto_if(TNode::from_t_node(is_representation(RepresentationKind::Tagged)), type_checked, GotoHint::None);
        self.branch_integral_t(
            TNode::from_t_node(is_representation(RepresentationKind::Double)),
            if_double,
            if_other_handler,
            BranchHint::None,
        );
        self.bind(if_smi);
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            type_checked,
            miss,
            BranchHint::None,
        );
        self.bind(if_double);
        // V8_ENABLE_UNDEFINED_DOUBLE
        var_value.assign(TNode::<Object>::from_t_node_heap_number(
            self.allocate_heap_number_with_value(self.try_tagged_to_float64(value, Ptr::null(), miss)),
        ));
        self.goto(type_checked);
        self.bind(if_heap_object);
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))), miss, GotoHint::None);
        self.check_heap_object_matches_field_type(field_type, cast!(self, value, Object, HeapObject), miss);
        self.goto(type_checked);
        self.bind(type_checked);
        let offset_in_words = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u16, 19, 11, u32, { BIT_FIELD_SHIFT_19 }, { <BitField<u16, 19, 11>>::MASK_U16 }>(TNode::from_t_node_uint32_t(details))));
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(details)),
            ),
            if_in_object,
            if_out_of_object,
            BranchHint::None,
        );
        self.bind(if_in_object);
        self.store_map(TNode::from_t_node_js_object(receiver), transition_map);
        self.store_object_field_int_ptr_t_object(
            TNode::from_t_node_js_object(receiver),
            self.times_tagged_size(offset_in_words),
            var_value.value(),
        );
        self.return_(value);
        self.bind(if_out_of_object);
        let index = self.int_ptr_sub(
            offset_in_words,
            self.int_ptr_constant((PropertyArray::offset_of_data_start() / TAGGED_SIZE) as isize),
        );
        let properties = self.extend_properties_backing_store(TNode::from_t_node_js_object(receiver), index);
        self.store_property_array_element(properties, index, var_value.value());
        self.store_map(TNode::from_t_node_js_object(receiver), transition_map);
        self.return_(value);
    }

    /// Own properties of receivers in dictionary mode, and setters of prototypes.
    pub unsafe fn store_ic_dictionary_handler(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        name: TNode<Name>,
        value: TNode<Object>,
        handler: TNode<MaybeObject>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        // This needs no frame either, see store_ic_frequent_handler().
        rt::object!(
            if_not_smi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(self.tagged_is_smi(handler)), if_not_smi, GotoHint::None);
        {
            // An own property that is there already.
            let handler_word = self.smi_to_int32(cast!(self, handler, MaybeObject, Smi));
            self.goto_if_not(
                TNode::from_t_node(
                    self.word32_equal_word32_t(
                        TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, {
                            <BitField<StoreHandlerKind, 0, 4>>::MASK_STORE_HANDLER_KIND
                        }>(TNode::from_t_node_int32_t(
                            handler_word,
                        ))),
                        TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(StoreHandlerKind::Normal as i32)),
                    ),
                ),
                if_other_handler,
                GotoHint::None,
            );
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, receiver, JSAny, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                found = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, name, found, var_name_index, miss, LookupMode::FindExisting);
            self.bind(found);
            self.store_to_dictionary_and_return(properties, var_name_index.value(), value, miss);
        }
        self.bind(if_not_smi);
        // A setter of the prototype chain.
        self.goto_if(TNode::from_t_node(self.is_weak_or_cleared(handler)), if_other_handler, GotoHint::None);
        let strong_handler = cast!(self, handler, MaybeObject, HeapObject);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(self.load_map(strong_handler)),
                TNode::from_t_node_map_read_only(self.store_handler1_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1388_VALUE.p() }),
            )),
            if_other_handler,
            GotoHint::None,
        );
        let store_handler = cast!(self, strong_handler, HeapObject, StoreHandler);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(self.load_object_field(
                    TNode::from_t_node_store_handler(store_handler),
                    offset_of!(StoreHandler, base.smi_handler) as i32,
                )),
                TNode::from_t_node_smi(
                    self.smi_constant_smi(StoreHandler::store_accessor_from_prototype(self.isolate()).deref_smi()),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1820_VALUE.p() }),
            )),
            if_other_handler,
            GotoHint::None,
        );
        self.check_prototype_validity_cell(
            self.load_object_field(
                TNode::from_t_node_store_handler(store_handler),
                offset_of!(StoreHandler, base.validity_cell) as i32,
            ),
            miss,
        );
        let setter = self.get_heap_object_assume_weak_with_if_cleared(
            self.load_handler_data_field(TNode::from_t_node_store_handler(store_handler), 1),
            miss,
        );
        self.tail_call_js(
            Builtins::CallFunction(ConvertReceiverMode::NotNullOrUndefined),
            context,
            TNode::from_t_node_heap_object(setter),
            TNode::from_t_node_js_any(receiver),
            initializer_list::of(&[value]),
        );
    }

    // Entry points into private implementation (one per stub).

    /// Specialized LoadIC for inlined bytecode handler, hand-tuned to omit frame
    /// construction on common paths.
    pub unsafe fn load_ic_bytecode_handler(&self, p: Ptr<LazyLoadICParameters>, exit_point: Ptr<ExitPoint>) {
        // Must be kept in sync with LoadIC.

        // This function is hand-tuned to omit frame construction for common cases,
        // e.g.: monomorphic field and constant loads through smi handlers.
        // Polymorphic ICs with a hit in the first two entries also omit frames.
        // TODO(jgruber): Frame omission is fragile and can be affected by minor
        // changes in control flow and logic. We currently have no way of ensuring
        // that no frame is constructed, so it's easy to break this optimization by
        // accident.
        rt::object!(
            stub_call = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(p.vector()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1428_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        let lookup_start_object_map = p.receiver_and_lookup_start_object_map();
        // Inlined fast path.
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_fast".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_496_VALUE.p() }),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                try_polymorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let weak_lookup_start_object_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
                self.make_weak(TNode::from_t_node_map(lookup_start_object_map)),
            );
            let feedback = self.try_monomorphic_case(
                p.slot(),
                cast!(self, p.vector(), HeapObject, FeedbackVector),
                weak_lookup_start_object_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            self.bind(if_handler);
            self.handle_load_ic_handler_case(
                p,
                var_handler.value(),
                miss,
                exit_point,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
            self.bind(try_polymorphic);
            let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
            self.goto_if_not(
                TNode::from_t_node(self.is_weak_fixed_array_map(
                    TNode::from_t_node_map(self.load_map(strong_feedback)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1951_VALUE.p() }),
                )),
                stub_call,
                GotoHint::None,
            );
            self.handle_polymorphic_case(
                weak_lookup_start_object_map,
                cast!(self, strong_feedback, HeapObject, WeakFixedArray),
                if_handler,
                var_handler,
                miss,
            );
        }
        self.bind(stub_call);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadIC_BytecodeHandler_noninlined".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1364_VALUE.p() }),
        ));
        // Call into the stub that implements the non-inlined parts of LoadIC.
        exit_point.return_call_builtin_with_4_args(
            builtin::LoadIC_Noninlined,
            p.context(),
            p.receiver_and_lookup_start_object(),
            p.name(),
            p.slot(),
            p.vector(),
        );
        self.bind(no_feedback);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadIC_BytecodeHandler_nofeedback".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1623_VALUE.p() }),
        ));
        // Call into the stub that implements the non-inlined parts of LoadIC.
        exit_point.return_call_builtin_with_3_args(
            builtin::LoadIC_NoFeedback,
            p.context(),
            p.receiver(),
            p.name(),
            self.smi_constant_feedback_slot_kind(FeedbackSlotKind::LoadProperty),
        );
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadIC_BytecodeHandler_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1578_VALUE.p() }),
        ));
        exit_point.return_call_runtime(
            FunctionId::LoadIC_Miss,
            p.context(),
            p.receiver(),
            p.name(),
            p.slot(),
            p.vector(),
        );
    }

    // Stub generation entry points.

    /// LoadIC contains the full LoadIC logic, while load_ic_noninlined contains
    /// logic not inlined into Ignition bytecode handlers.
    pub unsafe fn load_ic(&self, p: Ptr<LoadICParameters>) {
        // Must be kept in sync with load_ic_bytecode_handler.

        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            non_inlined = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_polymorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let lookup_start_object_map = p.receiver_and_lookup_start_object_map();
        // Check monomorphic case.
        let weak_lookup_start_object_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
            self.make_weak(TNode::from_t_node_map(lookup_start_object_map)),
        );
        let feedback = self.try_monomorphic_case(
            p.slot(),
            cast!(self, p.vector(), HeapObject, FeedbackVector),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        self.bind(if_handler);
        self.load_ic_frequent_handler(
            p.context(),
            p.receiver_and_lookup_start_object(),
            var_handler.value(),
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        self.tail_call_builtin_with_5_args::<JSAny, Object, TaggedIndex, MaybeObject, HeapObject>(
            builtin::LoadIC_Handler,
            TNode::from_t_node_context(p.context()),
            p.receiver_and_lookup_start_object(),
            p.name(),
            p.slot(),
            var_handler.value(),
            p.vector(),
        );
        self.bind(try_polymorphic);
        let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
        // Check polymorphic case.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadIC_try_polymorphic".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1642_VALUE.p() }),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.is_weak_fixed_array_map(
                TNode::from_t_node_map(self.load_map(strong_feedback)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_191_VALUE.p() }),
            )),
            non_inlined,
            GotoHint::None,
        );
        self.handle_polymorphic_case(
            weak_lookup_start_object_map,
            cast!(self, strong_feedback, HeapObject, WeakFixedArray),
            if_handler,
            var_handler,
            miss,
        );
        self.bind(non_inlined);
        self.load_ic_noninlined(
            p,
            lookup_start_object_map,
            strong_feedback,
            var_handler,
            if_handler,
            miss,
            direct_exit.p(),
        );
        self.bind(miss);
        direct_exit.return_call_runtime(
            FunctionId::LoadIC_Miss,
            p.context(),
            p.receiver_and_lookup_start_object(),
            p.name(),
            p.slot(),
            p.vector(),
        );
    }

    pub unsafe fn load_super_ic(&self, p: Ptr<LoadICParameters>) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            no_feedback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            non_inlined = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_polymorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(p.vector()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2077_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = self.load_map(cast!(self, p.lookup_start_object(), JSAny, HeapObject));
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(lookup_start_object_map)), miss, GotoHint::None);
        let weak_lookup_start_object_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
            self.make_weak(TNode::from_t_node_map(lookup_start_object_map)),
        );
        let feedback = self.try_monomorphic_case(
            p.slot(),
            cast!(self, p.vector(), HeapObject, FeedbackVector),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        self.bind(if_handler);
        {
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            self.handle_load_ic_handler_case(
                lazy_p,
                var_handler.value(),
                miss,
                direct_exit.p(),
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
        }
        self.bind(no_feedback);
        self.load_super_ic_no_feedback(p);
        self.bind(try_polymorphic);
        let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadSuperIC_try_polymorphic".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1356_VALUE.p() }),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.is_weak_fixed_array_map(
                TNode::from_t_node_map(self.load_map(strong_feedback)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1696_VALUE.p() }),
            )),
            non_inlined,
            GotoHint::None,
        );
        self.handle_polymorphic_case(
            weak_lookup_start_object_map,
            cast!(self, strong_feedback, HeapObject, WeakFixedArray),
            if_handler,
            var_handler,
            miss,
        );
        self.bind(non_inlined);
        // load_ic_noninlined can be used here, since it handles the
        // lookup_start_object != receiver case gracefully.
        self.load_ic_noninlined(
            p,
            lookup_start_object_map,
            strong_feedback,
            var_handler,
            if_handler,
            miss,
            direct_exit.p(),
        );
        self.bind(miss);
        direct_exit.return_call_runtime_object_js_any(
            FunctionId::LoadWithReceiverIC_Miss,
            p.context(),
            p.receiver(),
            p.lookup_start_object(),
            p.name(),
            p.slot(),
            p.vector(),
        );
    }

    pub unsafe fn load_ic_field(
        &self,
        p: Ptr<LazyLoadICParameters>,
        field_location: FieldLocation,
        field_kind: FieldKind,
        field_index: i32,
    ) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut receiver = TNode::<Object>::from_t_node_js_any(p.receiver());
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver))), miss, GotoHint::None);
        let map = self.load_map(self.unchecked_cast_t_node::<HeapObject, Object>(receiver));
        let weak_map =
            TNode::<HeapObjectReference>::from_t_node_heap_object_weak(self.make_weak(TNode::from_t_node_map(map)));
        self.try_monomorphic_case(
            p.slot(),
            cast!(self, p.vector(), HeapObject, FeedbackVector),
            weak_map,
            if_handler,
            var_handler,
            miss,
        );
        self.bind(if_handler);
        let offset: TNode<IntPtrT>;
        let holder: TNode<HeapObject>;
        if field_index != Self::NOT_SPECIFIED_FIELD_INDEX {
            // Specified field index.
            rt::dcheck!(field_index >= 0);
            // Currently we only support handlers for loading non-double fields with
            // specified location and index.
            rt::dcheck!(matches!(field_kind, FieldKind::NonDouble));
            rt::dcheck!(!matches!(field_location, FieldLocation::NotSpecified));
            let field_offset: i32 = if matches!(field_location, FieldLocation::InObject) {
                JSObject::HEADER_SIZE.wrapping_add(field_index.wrapping_mul(TAGGED_SIZE))
            } else {
                PropertyArray::offset_of_element_at(field_index)
            };
            let target_handler = LoadHandler::load_field_i32(
                field_offset / TAGGED_SIZE,
                matches!(field_location, FieldLocation::InObject),
                false,
                InternalIndex::not_found(),
            );
            let mut mask = Smi::from31_bit_pattern(
                (<BitField<LoadHandlerKind, 0, 4>>::MASK_LOAD_HANDLER_KIND
                    | <BitField<bool, 17, 1>>::MASK_BOOL
                    | <BitField<bool, 18, 1>>::MASK_BOOL
                    | BitField::<u32, 6, 11, u32>::MASK_U32) as i32,
            )
            .ptr()
                | SMI_TAG_MASK as usize;
            if smi_values_are31_bits() {
                check_eq!(SMI_SHIFT_SIZE + SMI_TAG_SIZE, 1, c"kSmiShiftSize + kSmiTagSize == 1");
                let handler_word = TNode::<Word32T>::from_t_node_int32_t(self.truncate_int_ptr_to_int32(
                    self.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_maybe_object(
                        var_handler.value(),
                    )),
                ));
                self.goto_if_not(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        self.word32_and_2_word32_ts(
                            handler_word,
                            TNode::from_t_node_int32_t(self.int32_constant(mask as i32)),
                        ),
                        TNode::from_t_node_int32_t(self.int32_constant((target_handler.ptr() & mask) as i32)),
                    )),
                    miss,
                    GotoHint::None,
                );
            } else {
                self.goto_if_not(
                    TNode::from_t_node(self.word_equal(
                        TNode::from_t_node_int_ptr_t(self.word_and(
                            self.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_maybe_object(
                                var_handler.value(),
                            )),
                            self.int_ptr_constant(mask as isize),
                        )),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_constant((target_handler.ptr() & mask) as isize)),
                    )),
                    miss,
                    GotoHint::None,
                );
            }
            offset = self.int_ptr_constant(field_offset as isize);
            holder = if matches!(field_location, FieldLocation::InObject) {
                cast!(self, receiver, Object, HeapObject)
            } else {
                self.load_fast_properties(cast!(self, receiver, Object, JSReceiver), true)
            };
        } else {
            // Not specified field index.
            self.goto_if_not(TNode::from_t_node(self.tagged_is_smi(var_handler.value())), miss, GotoHint::None);
            let smi_handler = cast!(self, var_handler.value(), MaybeObject, Smi);
            let handler_word = self.smi_to_int32(smi_handler);
            let mut mask =
                (<BitField<LoadHandlerKind, 0, 4>>::MASK_LOAD_HANDLER_KIND | <BitField<bool, 18, 1>>::MASK_BOOL) as i32;
            // Only check field location if it is not NotSpecified.
            if !matches!(field_location, FieldLocation::NotSpecified) {
                // For non-double field, the field location must be specified since we
                // have handlers to deal with these situations.
                rt::dcheck!(matches!(field_kind, FieldKind::NonDouble));
                mask |= <BitField<bool, 17, 1>>::MASK_BOOL as i32;
            }
            // Compute target_handler.
            let target_handler = LoadHandler::load_field_i32(
                /* ignored */ 0,
                matches!(field_location, FieldLocation::InObject),
                matches!(field_kind, FieldKind::Double),
                InternalIndex::not_found(),
            );
            self.goto_if_not(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(self.word32_and(handler_word, self.int32_constant(mask))),
                    TNode::from_t_node_int32_t(self.int32_constant(target_handler.value())),
                )),
                miss,
                GotoHint::None,
            );
            let offset_in_words = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 11, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 11, u32>::MASK_U32 }>(TNode::from_t_node_int32_t(handler_word))));
            offset = self.times_tagged_size(offset_in_words);
            if matches!(field_location, FieldLocation::InObject) {
                holder = cast!(self, receiver, Object, HeapObject);
            } else if matches!(field_location, FieldLocation::OutOfObject) {
                holder = self.load_fast_properties(cast!(self, receiver, Object, JSReceiver), true);
            } else {
                let is_inobject = self
                    .is_set_word32::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(handler_word));
                rt::object!(
                    function_3<TNode<HeapObject>>,
                    t = function_3::<TNode<HeapObject>>::construct::<LoadICFieldClosure>(LoadICFieldClosure {
                        this_: self.p(),
                        receiver: receiver.p()
                    })
                );
                let receiver = receiver.p();
                rt::scoped!(
                    function_3<TNode<HeapObject>>,
                    t_2 = rt::function!(
                        move || self.load_fast_properties(cast!(self, *receiver, Object, JSReceiver), true)
                    )
                );
                holder = self.select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                    is_inobject,
                    t,
                    t_2.p(),
                    BranchHint::None,
                );
            }
        }
        // Load field by offset.
        let value = self.load_object_field_int_ptr_t(holder, offset);
        if matches!(field_kind, FieldKind::NonDouble) {
            direct_exit.return_(value);
        } else {
            // This is not an "old" Smi value from before a Smi->Double transition.
            // Rather, it's possible that since the last update of this IC, the Double
            // field transitioned to a Tagged field, and was then assigned a Smi.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
                miss,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler
                        .IsHeapNumber(cast!(self, value, Object, HeapObject)),
                ),
                miss,
                GotoHint::None,
            );
            // Rebox double.
            direct_exit.return_(TNode::from_t_node_heap_number(
                self.allocate_heap_number_with_value(
                    self.load_heap_number_value(cast!(self, value, Object, HeapObject)),
                ),
            ));
        }
        self.bind(miss);
        direct_exit.return_call_runtime(
            FunctionId::LoadIC_Miss_FromBaseline,
            p.context(),
            p.receiver(),
            p.name(),
            p.slot(),
            p.vector(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICFieldClosure {
    pub this_: Ptr<AccessorAssembler>,
    pub receiver: Ptr<TNode<Object>>,
}

impl LoadICFieldClosure {
    #[inline]
    pub unsafe fn call(&self) -> CodeAssemblerCheckedNode<Object, true> { cast!(self, *self.receiver) }
}

impl AccessorAssembler {
    /// Can be used in the receiver != lookup_start_object case.
    pub unsafe fn load_ic_noninlined(
        &self,
        p: Ptr<LoadICParameters>,
        lookup_start_object_map: TNode<Map>,
        feedback: TNode<HeapObject>,
        var_handler: Ptr<TypedCodeAssemblerVariable<MaybeObject>>,
        if_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
        exit_point: Ptr<ExitPoint>,
    ) {
        // Not monomorphic -- this cases is handled in the bytecode handler.
        rt::dcheck!(matches!(CodeAssemblerVariable::rep(&*var_handler), MachineRepresentation::Tagged));
        rt::object!(
            try_megamorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            try_homomorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            try_megadom =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(feedback),
                TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1924_VALUE.p() }),
            )),
            try_megamorphic,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_weak_homomorphic_fixed_array_map(
                TNode::from_t_node_map(self.load_map(feedback)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_782_VALUE.p() }),
            )),
            try_homomorphic,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(feedback),
                TNode::from_t_node_symbol_read_only(self.mega_dom_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_899_VALUE.p() }),
            )),
            try_megadom,
            GotoHint::None,
        );
        self.goto(miss);
        self.bind(try_megamorphic);
        self.try_probe_stub_cache(
            self.isolate().load_stub_cache(),
            p.lookup_start_object(),
            lookup_start_object_map,
            cast!(self, p.name(), Object, Name),
            if_handler,
            var_handler,
            miss,
        );
        self.bind(try_homomorphic);
        self.try_homomorphic_case(
            TNode::from_t_node_js_any(p.lookup_start_object()),
            lookup_start_object_map,
            cast!(self, p.name(), Object, Name),
            TNode::from_t_node_heap_object(p.vector()),
            p.slot(),
            miss,
            exit_point,
        );
        self.bind(try_megadom);
        self.try_mega_dom_case(
            p.context(),
            TNode::from_t_node_js_any(p.lookup_start_object()),
            lookup_start_object_map,
            var_handler,
            TNode::from_t_node_heap_object(p.vector()),
            p.slot(),
            miss,
            exit_point,
        );
    }

    pub unsafe fn load_ic_no_feedback(&self, p: Ptr<LoadICParameters>, ic_kind: TNode<Smi>) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let lookup_start_object = TNode::<Object>::from_t_node_js_any(p.receiver_and_lookup_start_object());
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(lookup_start_object))),
            miss,
            GotoHint::None,
        );
        let lookup_start_object_map = self.load_map(cast!(self, lookup_start_object, Object, HeapObject));
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(lookup_start_object_map)), miss, GotoHint::None);
        {
            // Special case for Function.prototype load, because it's very common
            // for ICs that are only executed once (MyFunc.prototype.foo = ...).
            rt::object!(
                not_function_prototype =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_prototype_string(
                    p.name(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_293_VALUE.p() }),
                )),
                not_function_prototype,
                GotoHint::None,
            );
            self.goto_if_prototype_requires_runtime_lookup(
                cast!(self, lookup_start_object, Object, HeapObject),
                lookup_start_object_map,
                not_function_prototype,
            );
            self.return_(TNode::from_t_node_js_any(self.load_js_function_prototype(
                cast!(self, lookup_start_object, Object, JSFunction),
                miss,
                Ptr::null(),
                Ptr::null(),
            )));
            self.bind(not_function_prototype);
        }
        let instance_type = self.load_map_instance_type(lookup_start_object_map);
        self.generic_property_load(
            cast!(self, lookup_start_object, Object, JSAnyNotSmi),
            lookup_start_object_map,
            TNode::from_t_node_uint16_t(instance_type),
            p,
            miss,
            AccessorAssemblerUseStubCache::DontUseStubCache,
        );
        self.bind(miss);
        self.tail_call_runtime_t_node_js_any::<Smi>(
            FunctionId::LoadNoFeedbackIC_Miss,
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.name(),
            ic_kind,
        );
    }

    pub unsafe fn load_super_ic_no_feedback(&self, p: Ptr<LoadICParameters>) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let lookup_start_object = TNode::<Object>::from_t_node_js_any(p.lookup_start_object());
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = self.load_map(cast!(self, lookup_start_object, Object, HeapObject));
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(lookup_start_object_map)), miss, GotoHint::None);
        let instance_type = self.load_map_instance_type(lookup_start_object_map);
        self.generic_property_load(
            cast!(self, lookup_start_object, Object, JSAnyNotSmi),
            lookup_start_object_map,
            TNode::from_t_node_uint16_t(instance_type),
            p,
            miss,
            AccessorAssemblerUseStubCache::DontUseStubCache,
        );
        self.bind(miss);
        self.tail_call_runtime_object_function_id_js_any::<JSAny>(
            FunctionId::LoadWithReceiverNoFeedbackIC_Miss,
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.lookup_start_object(),
            p.name(),
        );
    }

    pub unsafe fn load_global_ic(
        &self,
        maybe_feedback_vector: TNode<HeapObject>,
        lazy_slot: Ptr<function_3<TNode<TaggedIndex>>>,
        lazy_context: Ptr<function_3<TNode<Context>>>,
        lazy_name: Ptr<function_3<TNode<Name>>>,
        typeof_mode: TypeofMode,
        exit_point: Ptr<ExitPoint>,
    ) {
        rt::object!(
            try_handler = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_406_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        let slot = lazy_slot.call();
        let vector = cast!(self, maybe_feedback_vector, HeapObject, FeedbackVector);
        self.load_global_ic_try_property_cell_case(vector, slot, lazy_context, exit_point, try_handler, miss);
        self.bind(try_handler);
        self.load_global_ic_try_handler_case(vector, slot, lazy_context, lazy_name, typeof_mode, exit_point, miss);
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadGlobalIC_MissCase".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1973_VALUE.p() }),
        ));
        let context = lazy_context.call();
        let name = lazy_name.call();
        exit_point.return_call_runtime_heap_object(
            FunctionId::LoadGlobalIC_Miss,
            context,
            name,
            slot,
            maybe_feedback_vector,
            self.smi_constant_typeof_mode(typeof_mode),
        );
        self.bind(no_feedback);
        let ic_kind = if matches!(typeof_mode, TypeofMode::Inside) {
            FeedbackSlotKind::LoadGlobalInsideTypeof
        } else {
            FeedbackSlotKind::LoadGlobalNotInsideTypeof
        } as i32;
        exit_point.return_call_builtin_with_2_args(
            builtin::LoadGlobalIC_NoFeedback,
            lazy_context.call(),
            lazy_name.call(),
            self.smi_constant_i32(ic_kind),
        );
    }

    // LoadGlobalIC implementation.

    pub unsafe fn load_global_ic_try_property_cell_case(
        &self,
        vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        lazy_context: Ptr<function_3<TNode<Context>>>,
        exit_point: Ptr<ExitPoint>,
        try_handler: Ptr<CodeAssemblerLabel>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadGlobalIC_TryPropertyCellCase".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2057_VALUE.p() }),
        ));
        rt::object!(
            if_lexical_var =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_property_cell =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let maybe_weak_ref = self.load_feedback_vector_slot::<TaggedIndex>(vector, slot, 0);
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(maybe_weak_ref)),
            if_lexical_var,
            if_property_cell,
            BranchHint::None,
        );
        self.bind(if_property_cell);
        // This branch also handles the "handler mode": the weak reference is
        // cleared, the feedback extra is the handler. In that case we jump to
        // try_handler. (See FeedbackNexus::configure_handler_mode.)
        let property_cell = cast!(
            self,
            self.get_heap_object_assume_weak_with_if_cleared(maybe_weak_ref, try_handler),
            HeapObject,
            PropertyCell
        );
        let value = self
            .load_object_field(TNode::from_t_node_property_cell(property_cell), offset_of!(PropertyCell, value) as i32);
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(value),
                TNode::<UnionHeapObject>::from_t_node_property_cell_hole(self.property_cell_hole_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_287_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        exit_point.return_(value);
        self.bind(if_lexical_var);
        // This branch handles the "lexical variable mode": the feedback is a SMI
        // encoding the variable location. (See
        // FeedbackNexus::configure_lexical_var_mode.)
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Load lexical variable".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1228_VALUE.p() }),
        ));
        let lexical_handler = self.smi_untag(cast!(self, maybe_weak_ref, MaybeObject, Smi));
        let context_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.decode_word::<{ BIT_FIELD_SHIFT_0 }, { BitField::<u32, 0, 12, u32>::MASK_U32 }>(
                TNode::from_t_node_int_ptr_t(lexical_handler),
            ),
        ));
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.decode_word::<{ BIT_FIELD_SHIFT_12 }, { BitField::<u32, 12, 18, u32>::MASK_U32 }>(
                TNode::from_t_node_int_ptr_t(lexical_handler),
            ),
        ));
        let context = lazy_context.call();
        let script_context = self.load_script_context(context, context_index);
        let result =
            self.base_torque_generated_exported_macros_assembler.LoadContextElement(script_context, slot_index);
        exit_point.return_(result);
    }

    pub unsafe fn load_global_ic_try_handler_case(
        &self,
        vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        lazy_context: Ptr<function_3<TNode<Context>>>,
        lazy_name: Ptr<function_3<TNode<Name>>>,
        typeof_mode: TypeofMode,
        exit_point: Ptr<ExitPoint>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadGlobalIC_TryHandlerCase".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1205_VALUE.p() }),
        ));
        rt::object!(
            call_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            non_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let feedback_element = self.load_feedback_vector_slot::<TaggedIndex>(vector, slot, TAGGED_SIZE);
        let handler = cast!(self, feedback_element, MaybeObject, Object);
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(handler),
                TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_540_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let on_nonexistent: OnNonExistent = if matches!(typeof_mode, TypeofMode::NotInside) {
            OnNonExistent::ThrowReferenceError
        } else {
            OnNonExistent::ReturnUndefined
        };
        let context = lazy_context.call();
        let native_context = self.load_native_context(context);
        let receiver = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::GLOBAL_PROXY_INDEX as i32
            ),
            Object,
            JSGlobalProxy
        );
        let global = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::EXTENSION_INDEX as i32
            ),
            Object,
            JSAny
        );
        rt::local!(lazy_p, LazyLoadICParameters);
        {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            let a = TNode::<JSAny>::from_t_node_js_global_proxy(receiver);
            rt::scoped!(function_3<TNode<Name>>, t_2 = function_3::new_copy(lazy_name));
            rt::object!(
                function_3<TNode<Object>>,
                t_3 = function_3::<TNode<Object>>::construct_2::<function_3<TNode<Name>>, Ptr<function_3<TNode<Name>>>>(
                    t_2.p()
                )
            );
            rt::scoped!(function_3<TNode<TaggedIndex>>, t_4 = rt::function!(move || slot));
            self.make_lazy_load_ic_parameters(
                lazy_p,
                t.p(),
                a,
                t_3,
                t_4.p(),
                TNode::from_t_node_feedback_vector(vector),
                optional_3::from_value_2(global),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        self.handle_load_ic_handler_case(
            lazy_p,
            TNode::from_t_node_object(handler),
            miss,
            exit_point,
            ICMode::GlobalIC,
            on_nonexistent,
            ElementSupport::OnlyProperties,
            LoadAccessMode::Load,
        );
    }

    /// This is a copy of ScriptContextTable::lookup. They should be kept in sync.
    pub unsafe fn script_context_table_lookup(
        &self,
        name: TNode<Name>,
        native_context: TNode<NativeContext>,
        found_hole: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) {
        let script_context_table = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32
            ),
            Object,
            ScriptContextTable
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            context_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(-1), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                context_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let num_script_contexts = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
            TNode::from_t_node_uint32_t(self.load_object_field_as_2::<Uint32T>(
                TNode::from_t_node_script_context_table(script_context_table),
                offset_of!(ScriptContextTable, length) as i32,
            )),
        )));
        self.goto(loop_);
        self.bind(loop_);
        context_index.assign(self.int_ptr_add(context_index.value(), self.int_ptr_constant(1)));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(context_index.value()),
                TNode::from_t_node_int_ptr_t(num_script_contexts),
            )),
            not_found,
            GotoHint::None,
        );
        let script_context = self.load_array_element::<ScriptContextTable, IntPtrT, Context, MachineTypeOf_2<Context>>(
            script_context_table,
            context_index.value(),
            0,
        );
        let scope_info = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(script_context, ContextField::SCOPE_INFO_INDEX as i32),
            Object,
            ScopeInfo
        );
        let context_local_index = self.index_of_local_name(scope_info, name, loop_);
        let var_index =
            self.int_ptr_add(self.int_ptr_constant(ContextField::MIN_CONTEXT_SLOTS as isize), context_local_index);
        let result = self.base_torque_generated_exported_macros_assembler.LoadContextElement(script_context, var_index);
        self.goto_if(
            TNode::from_t_node(self.is_tdz_hole(
                result,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_991_VALUE.p() }),
            )),
            found_hole,
            GotoHint::None,
        );
        self.return_(result);
    }

    pub unsafe fn load_global_ic_no_feedback(
        &self,
        context: TNode<Context>,
        name: TNode<Object>,
        smi_typeof_mode: TNode<Smi>,
    ) {
        let native_context = self.load_native_context(context);
        rt::object!(
            regular_load =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            throw_reference_error =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_string(cast!(self, name, Object, HeapObject))),
            regular_load,
            GotoHint::None,
        );
        self.script_context_table_lookup(
            cast!(self, name, Object, Name),
            native_context,
            throw_reference_error,
            regular_load,
        );
        self.bind(throw_reference_error);
        self.return_(self.call_runtime_with_arg::<Object>(
            FunctionId::ThrowReferenceError,
            TNode::from_t_node_context(context),
            name,
        ));
        self.bind(regular_load);
        let global_object = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::EXTENSION_INDEX as i32
            ),
            Object,
            JSGlobalObject
        );
        self.tail_call_builtin_with_3_args::<JSGlobalObject, Object, Smi>(
            builtin::LoadIC_NoFeedback,
            TNode::from_t_node_context(context),
            global_object,
            name,
            smi_typeof_mode,
        );
    }

    pub unsafe fn keyed_load_ic(&self, p: Ptr<LoadICParameters>, access_mode: LoadAccessMode) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            try_polymorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_megamorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_uninitialized =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_polymorphic_name =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let lookup_start_object_map = p.receiver_and_lookup_start_object_map();
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(lookup_start_object_map)), miss, GotoHint::None);
        self.try_enumerated_keyed_load(p, lookup_start_object_map, direct_exit.p());
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(p.vector()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_700_VALUE.p() }),
            )),
            generic,
            GotoHint::None,
        );
        // Check monomorphic case.
        let weak_lookup_start_object_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
            self.make_weak(TNode::from_t_node_map(lookup_start_object_map)),
        );
        let feedback = self.try_monomorphic_case(
            p.slot(),
            cast!(self, p.vector(), HeapObject, FeedbackVector),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        self.bind(if_handler);
        if matches!(access_mode, LoadAccessMode::Has) {
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            self.handle_load_ic_handler_case(
                lazy_p,
                var_handler.value(),
                miss,
                direct_exit.p(),
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::SupportElements,
                access_mode,
            );
        } else {
            rt::object!(
                if_other_handler =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.keyed_load_ic_frequent_handler(
                TNode::from_t_node_js_any(p.receiver()),
                p.name(),
                var_handler.value(),
                if_other_handler,
            );
            self.bind(if_other_handler);
            self.tail_call_builtin_with_5_args::<JSAny, Object, TaggedIndex, MaybeObject, HeapObject>(
                builtin::KeyedLoadIC_Handler,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                p.name(),
                p.slot(),
                var_handler.value(),
                p.vector(),
            );
        }
        self.bind(try_polymorphic);
        let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
        // Check polymorphic case.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedLoadIC_try_polymorphic".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_234_VALUE.p() }),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.is_weak_fixed_array_map(
                TNode::from_t_node_map(self.load_map(strong_feedback)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_573_VALUE.p() }),
            )),
            try_megamorphic,
            GotoHint::None,
        );
        self.handle_polymorphic_case(
            weak_lookup_start_object_map,
            cast!(self, strong_feedback, HeapObject, WeakFixedArray),
            if_handler,
            var_handler,
            miss,
        );
        self.bind(try_megamorphic);
        // Check megamorphic case.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedLoadIC_try_megamorphic".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1759_VALUE.p() }),
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(strong_feedback),
                TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_784_VALUE.p() }),
            )),
            generic,
            try_uninitialized,
            BranchHint::None,
        );
        self.bind(generic);
        // TODO(jkummerow): Inline this? Or some of it?
        self.tail_call_builtin_with_4_args::<JSAny, Object, TaggedIndex, HeapObject>(
            if matches!(access_mode, LoadAccessMode::Load) {
                builtin::KeyedLoadIC_Megamorphic
            } else {
                builtin::KeyedHasIC_Megamorphic
            },
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.name(),
            p.slot(),
            p.vector(),
        );
        self.bind(try_uninitialized);
        // Check uninitialized case.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedLoadIC_try_uninitialized".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1567_VALUE.p() }),
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(strong_feedback),
                TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_35_VALUE.p() }),
            )),
            miss,
            try_polymorphic_name,
            BranchHint::None,
        );
        self.bind(try_polymorphic_name);
        {
            // We might have a name in feedback, and a weak fixed array in the next
            // slot.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_polymorphic_name".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1687_VALUE.p() }),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_name = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                if_polymorphic_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                feedback_matches =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_internalized =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_notinternalized =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            // Fast-case: The recorded {feedback} matches the {name}.
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_object(p.name()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1368_VALUE.p() }),
                )),
                feedback_matches,
                GotoHint::None,
            );
            {
                // Try to internalize the {name} if it isn't already.
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_to_name(p.name(), miss, var_index, if_internalized, var_name, miss, if_notinternalized);
            }
            self.bind(if_internalized);
            // The {var_name} now contains a unique name.
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_name(var_name.value()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_806_VALUE.p() }),
                )),
                if_polymorphic_name,
                miss,
                BranchHint::None,
            );
            self.bind(if_notinternalized);
            {
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_internalize_string(
                    cast!(self, p.name(), Object, String),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    miss,
                );
            }
            self.bind(feedback_matches);
            var_name.assign(cast!(self, p.name(), Object, Name));
            self.goto(if_polymorphic_name);
            self.bind(if_polymorphic_name);
            // If the name comparison succeeded, we know we have a weak fixed array
            // with at least one map/handler pair.
            self.tail_call_builtin_with_4_args::<JSAny, Name, TaggedIndex, HeapObject>(
                if matches!(access_mode, LoadAccessMode::Load) {
                    builtin::KeyedLoadIC_PolymorphicName
                } else {
                    builtin::KeyedHasIC_PolymorphicName
                },
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                var_name.value(),
                p.slot(),
                p.vector(),
            );
        }
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedLoadIC_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1490_VALUE.p() }),
        ));
        self.tail_call_runtime::<JSAny, TaggedIndex, HeapObject>(
            if matches!(access_mode, LoadAccessMode::Load) {
                FunctionId::KeyedLoadIC_Miss
            } else {
                FunctionId::KeyedHasIC_Miss
            },
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.name(),
            p.slot(),
            p.vector(),
        );
    }

    /// Runs {handler} if it loads an element with an index in the bounds. All
    /// others are for the builtin KeyedLoadIC_Handler.
    pub unsafe fn keyed_load_ic_frequent_handler(
        &self,
        receiver: TNode<Object>,
        key: TNode<Object>,
        handler: TNode<MaybeObject>,
        if_other_handler: Ptr<CodeAssemblerLabel>,
    ) {
        // Only what is rare makes a call here: an allocation for which there is no
        // room, or a string that isn't flat. So the frequent cases need no frame.
        self.goto_if_not(TNode::from_t_node(self.tagged_is_smi(handler)), if_other_handler, GotoHint::None);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(key))),
            if_other_handler,
            GotoHint::None,
        );
        let mut index = self.smi_untag(cast!(self, key, Object, Smi));
        let handler_word = self.smi_to_int32(cast!(self, handler, MaybeObject, Smi));
        let kind = self
            .decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<LoadHandlerKind, 0, 4>>::MASK_LOAD_HANDLER_KIND }>(
                TNode::from_t_node_int32_t(handler_word),
            );
        rt::object!(
            if_element =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_indexed_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::Element as i32)),
            )),
            if_element,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(kind),
                TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(LoadHandlerKind::IndexedString as i32)),
            )),
            if_indexed_string,
            if_other_handler,
            BranchHint::None,
        );
        self.bind(if_element);
        {
            rt::object!(
                if_double =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_hole =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_other_kind =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let object = cast!(self, receiver, Object, JSObject);
            let elements_kind = self
                .decode_word32::<{ BIT_FIELD_SHIFT_9 }, { <BitField<ElementsKind, 9, 8>>::MASK_ELEMENTS_KIND }>(
                    TNode::from_t_node_int32_t(handler_word),
                );
            const { assert!((ElementsKind::HOLEY_ELEMENTS as i32) < ElementsKind::PACKED_DOUBLE_ELEMENTS as i32) };
            const { assert!(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 == ElementsKind::PACKED_DOUBLE_ELEMENTS as i32 + 1) };
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(elements_kind),
                    TNode::from_t_node_uint32_t(self.uint32_constant(ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32)),
                )),
                if_other_kind,
                GotoHint::None,
            );
            let elements = self.base_torque_generated_exported_macros_assembler.LoadJSObjectElements(object);
            self.emit_fast_elements_bounds_check(
                object,
                elements,
                index,
                self.is_set_word32::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(handler_word)),
                if_other_handler,
            );
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(elements_kind),
                    TNode::from_t_node_uint32_t(self.uint32_constant(ElementsKind::HOLEY_ELEMENTS as u32)),
                )),
                if_double,
                GotoHint::None,
            );
            let element =
                self.unsafe_load_fixed_array_element(cast!(self, elements, FixedArrayBase, FixedArray), index, 0);
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(element),
                    TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_345_VALUE.p() }),
                )),
                if_hole,
                GotoHint::None,
            );
            self.return_(element);
            self.bind(if_double);
            self.return_(TNode::from_t_node_heap_number(self.allocate_heap_number_with_value(
                self.load_fixed_double_array_element(
                    cast!(self, elements, FixedArrayBase, FixedDoubleArray),
                    index,
                    if_hole,
                    if_hole,
                    MachineType::Float64(),
                ),
            )));
            self.bind(if_hole);
            self.goto_if_not(
                TNode::from_t_node(
                    self.is_set_word32::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(
                        handler_word,
                    )),
                ),
                if_other_handler,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_no_elements_protector_cell_invalid()),
                if_other_handler,
                GotoHint::None,
            );
            self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
            self.bind(if_other_kind);
            // A typed array of a fixed length.
            let mut kinds: [i32; 9] = [
                ElementsKind::UINT8_ELEMENTS as i32,
                ElementsKind::UINT8_CLAMPED_ELEMENTS as i32,
                ElementsKind::INT8_ELEMENTS as i32,
                ElementsKind::UINT16_ELEMENTS as i32,
                ElementsKind::INT16_ELEMENTS as i32,
                ElementsKind::UINT32_ELEMENTS as i32,
                ElementsKind::INT32_ELEMENTS as i32,
                ElementsKind::FLOAT32_ELEMENTS as i32,
                ElementsKind::FLOAT64_ELEMENTS as i32,
            ];
            let kind_count: usize = rt::len(kinds.p());
            // DCHECK(base::IsInRange(k, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND));
            for k in rt::values_in(kinds.p()) {}
            self.goto_if_not(
                TNode::from_t_node(self.is_in_range_elements_kind(
                    TNode::from_t_node_uint32_t(elements_kind),
                    ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
                    ElementsKind::LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
                )),
                if_other_handler,
                GotoHint::None,
            );
            let array = cast!(self, receiver, Object, JSTypedArray);
            self.goto_if(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler.IsDetachedBuffer(
                        self.load_js_array_buffer_view_buffer(TNode::from_t_node_js_typed_array(array)),
                    ),
                ),
                if_other_handler,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_uint_ptr_t(
                        self.load_js_typed_array_length(array, optional_3::from_nullopt_t(NULLOPT)),
                    ),
                )),
                if_other_handler,
                GotoHint::None,
            );
            let data = self.load_js_typed_array_data_ptr(array);
            rt::object!(
                if_uint8 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_int8 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_uint16 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_int16 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_uint32 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_int32 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_float32 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_float64 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let mut labels: [Ptr<CodeAssemblerLabel>; 9] =
                [if_uint8, if_uint8, if_int8, if_uint16, if_int16, if_uint32, if_int32, if_float32, if_float64];
            self.switch_i32(
                elements_kind.to_node_ptr(),
                if_other_handler,
                kinds.p().cast(),
                labels.p().cast(),
                kind_count,
            );
            let index = index.p();
            let load = move |label: Ptr<CodeAssemblerLabel>, k: ElementsKind| {
                self.bind(label);
                self.return_(TNode::from_t_node_numeric(self.load_fixed_typed_array_element_as_tagged(
                    data,
                    self.unsigned_word_t(TNode::from_t_node_int_ptr_t(*index)),
                    k,
                )));
            };
            load(if_uint8, ElementsKind::UINT8_ELEMENTS);
            load(if_int8, ElementsKind::INT8_ELEMENTS);
            load(if_uint16, ElementsKind::UINT16_ELEMENTS);
            load(if_int16, ElementsKind::INT16_ELEMENTS);
            load(if_uint32, ElementsKind::UINT32_ELEMENTS);
            load(if_int32, ElementsKind::INT32_ELEMENTS);
            load(if_float32, ElementsKind::FLOAT32_ELEMENTS);
            load(if_float64, ElementsKind::FLOAT64_ELEMENTS);
        }
        self.bind(if_indexed_string);
        let string = cast!(self, receiver, Object, String);
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(index),
                TNode::from_t_node_int_ptr_t(self.load_string_length_as_word(string)),
            )),
            if_other_handler,
            GotoHint::None,
        );
        self.return_(TNode::from_t_node_string(self.string_from_single_char_code_uint16_t(
            self.string_char_code_at(string, self.unsigned_word_t(TNode::from_t_node_int_ptr_t(index))),
        )));
    }

    pub unsafe fn keyed_load_ic_generic(&self, p: Ptr<LoadICParameters>) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_name = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(p.name(), self.base_code_assembler.p())
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let lookup_start_object = TNode::<Object>::from_t_node_js_any(p.lookup_start_object());
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(lookup_start_object))),
            if_runtime,
            GotoHint::None,
        );
        self.goto_if(TNode::from_t_node(self.is_null_or_undefined(lookup_start_object)), if_runtime, GotoHint::None);
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_index =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_unique_name = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_notunique =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_other =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.try_to_name(var_name.value(), if_index, var_index, if_unique_name, var_unique, if_other, if_notunique);
            self.bind(if_unique_name);
            {
                let mut pp = LoadICParameters::new(p, TNode::from_t_node_name(var_unique.value()));
                let lookup_start_object_map = self.load_map(cast!(self, lookup_start_object, Object, HeapObject));
                // If the name was a thin string, the stub cache can have the string that
                // it stands for.
                rt::object!(
                    TypedCodeAssemblerVariable<MaybeObject>,
                    var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    found_handler = CodeAssemblerLabel::construct_with_merged_variable(
                        self.base_code_assembler.p(),
                        var_handler.cast(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    generic_load = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_name(var_unique.value()),
                        TNode::from_t_node_object(p.name()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1615_VALUE.p() }),
                    )),
                    generic_load,
                    GotoHint::None,
                );
                self.goto_if(
                    TNode::from_t_node(self.is_undefined(
                        TNode::from_t_node_heap_object(p.vector()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1968_VALUE.p() }),
                    )),
                    generic_load,
                    GotoHint::None,
                );
                self.try_probe_stub_cache_table(
                    self.isolate().load_stub_cache(),
                    AccessorAssemblerStubCacheTable::Primary,
                    self.stub_cache_primary_offset(var_unique.value(), lookup_start_object_map),
                    TNode::from_t_node_name(var_unique.value()),
                    lookup_start_object_map,
                    found_handler,
                    var_handler,
                    generic_load,
                );
                self.bind(found_handler);
                self.tail_call_builtin_with_5_args::<JSAny, Name, TaggedIndex, MaybeObject, HeapObject>(
                    builtin::LoadIC_Handler,
                    TNode::from_t_node_context(p.context()),
                    p.receiver_and_lookup_start_object(),
                    var_unique.value(),
                    p.slot(),
                    var_handler.value(),
                    p.vector(),
                );
                self.bind(generic_load);
                self.generic_property_load(
                    cast!(self, lookup_start_object, Object, JSAnyNotSmi),
                    lookup_start_object_map,
                    TNode::from_t_node_uint16_t(self.load_map_instance_type(lookup_start_object_map)),
                    pp.p(),
                    if_runtime,
                    AccessorAssemblerUseStubCache::UseStubCache,
                );
            }
            self.bind(if_other);
            var_name.assign(self.call_builtin_with_arg::<Object, Object>(
                builtin::ToName,
                TNode::from_t_node_context(p.context()),
                var_name.value(),
            ));
            self.try_to_name(
                var_name.value(),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                if_runtime,
                if_notunique,
            );
            self.bind(if_notunique);
            if FlagValues::INTERNALIZE_ON_THE_FLY.to_value() {
                rt::object!(
                    if_in_string_table = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_absent = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.try_internalize_string_for_lookup(
                    cast!(self, var_name.value(), Object, String),
                    self.load_map(cast!(self, lookup_start_object, Object, HeapObject)),
                    if_index,
                    var_index,
                    if_in_string_table,
                    var_unique,
                    if_absent,
                    if_runtime,
                );
                self.bind(if_absent);
                self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
                self.bind(if_in_string_table);
                // TODO(bmeurer): We currently use a version of generic_property_load
                // here, where we don't try to probe the megamorphic stub cache
                // after successfully internalizing the incoming string. Past
                // experiments with this have shown that it causes too much traffic
                // on the stub cache. We may want to re-evaluate that in the future.
                let mut pp = LoadICParameters::new(p, TNode::from_t_node_name(var_unique.value()));
                let lookup_start_object_map = self.load_map(cast!(self, lookup_start_object, Object, HeapObject));
                self.generic_property_load(
                    cast!(self, lookup_start_object, Object, JSAnyNotSmi),
                    lookup_start_object_map,
                    TNode::from_t_node_uint16_t(self.load_map_instance_type(lookup_start_object_map)),
                    pp.p(),
                    if_runtime,
                    AccessorAssemblerUseStubCache::DontUseStubCache,
                );
            } else {
                self.goto(if_runtime);
            }
            self.bind(if_index);
            let lookup_start_object_map = self.load_map(cast!(self, lookup_start_object, Object, HeapObject));
            self.generic_element_load(
                cast!(self, lookup_start_object, Object, JSAnyNotSmi),
                lookup_start_object_map,
                TNode::from_t_node_uint16_t(self.load_map_instance_type(lookup_start_object_map)),
                var_index.value(),
                if_runtime,
            );
        }
        self.bind(if_runtime);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedLoadGeneric_slow".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1337_VALUE.p() }),
        ));
        // TODO(jkummerow): Should we use the GetProperty TF stub instead?
        self.tail_call_runtime_function_id::<JSAny>(
            FunctionId::GetProperty,
            TNode::from_t_node_context(p.context()),
            p.receiver_and_lookup_start_object(),
            var_name.value(),
        );
    }

    pub unsafe fn keyed_load_ic_polymorphic_name(&self, p: Ptr<LoadICParameters>, access_mode: LoadAccessMode) {
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let lookup_start_object_map = p.lookup_start_object_map();
        let name = cast!(self, p.name(), Object, Name);
        let vector = cast!(self, p.vector(), HeapObject, FeedbackVector);
        let slot = p.slot();
        let context = p.context();
        // When we get here, we know that the {name} matches the recorded
        // feedback name in the {vector} and can safely be used for the
        // LoadIC handler logic below.
        // Check if we have a matching handler for the {lookup_start_object_map}.
        let feedback_element = self.load_feedback_vector_slot::<TaggedIndex>(vector, slot, TAGGED_SIZE);
        let array = cast!(self, feedback_element, MaybeObject, WeakFixedArray);
        self.handle_polymorphic_case(
            TNode::from_t_node_heap_object_weak(self.make_weak(TNode::from_t_node_map(lookup_start_object_map))),
            array,
            if_handler,
            var_handler,
            miss,
        );
        self.bind(if_handler);
        {
            rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            self.handle_load_ic_handler_case(
                lazy_p,
                var_handler.value(),
                miss,
                direct_exit.p(),
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                access_mode,
            );
        }
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedLoadIC_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1894_VALUE.p() }),
        ));
        self.tail_call_runtime_with_4_args_2::<JSAny, Name, TaggedIndex, FeedbackVector>(
            if matches!(access_mode, LoadAccessMode::Load) {
                FunctionId::KeyedLoadIC_Miss
            } else {
                FunctionId::KeyedHasIC_Miss
            },
            TNode::from_t_node_context(context),
            p.receiver_and_lookup_start_object(),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn store_ic(&self, p: Ptr<StoreICParameters>) {
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(
                self.reinterpret_cast::<MaybeObject>(self.smi_constant_i32(0).to_node_ptr()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_handler_from_stub_cache = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_polymorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_megamorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let receiver_map = p.receiver_map();
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(receiver_map)), miss, GotoHint::None);
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(p.vector()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1672_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        // Check monomorphic case.
        let weak_receiver_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
            self.make_weak(TNode::from_t_node_map(receiver_map)),
        );
        let feedback = self.try_monomorphic_case(
            p.slot(),
            cast!(self, p.vector(), HeapObject, FeedbackVector),
            weak_receiver_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        self.bind(if_handler);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"StoreIC_if_handler".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_690_VALUE.p() }),
        ));
        if p.is_any_define_own() {
            self.handle_store_ic_handler_case(
                p,
                var_handler.value(),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::OnlyProperties,
            );
        } else {
            rt::object!(
                if_other_handler =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.store_ic_frequent_handler(
                p.receiver(),
                receiver_map,
                p.value(),
                var_handler.value(),
                if_other_handler,
                miss,
            );
            self.bind(if_other_handler);
            self.tail_call_builtin::<JSAny, MaybeObject, Object, TaggedIndex, HeapObject>(
                builtin::StoreIC_Handler,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                p.name(),
                var_handler.value(),
                p.value(),
                p.slot(),
                p.vector(),
            );
        }
        self.bind(try_polymorphic);
        let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
        // Check polymorphic case.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"StoreIC_try_polymorphic".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1122_VALUE.p() }),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.is_weak_fixed_array_map(
                TNode::from_t_node_map(self.load_map(strong_feedback)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_243_VALUE.p() }),
            )),
            try_megamorphic,
            GotoHint::None,
        );
        self.handle_polymorphic_case(
            weak_receiver_map,
            cast!(self, strong_feedback, HeapObject, WeakFixedArray),
            if_handler,
            var_handler,
            miss,
        );
        self.bind(try_megamorphic);
        // Check megamorphic case.
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(strong_feedback),
                TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1710_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        self.try_probe_stub_cache(
            p.stub_cache(self.isolate()),
            p.receiver(),
            receiver_map,
            cast!(self, p.name(), Object, Name),
            if_handler,
            var_handler,
            miss,
        );
        self.bind(no_feedback);
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
        // be called here and below when !p->is_define_named_own().
        let builtin: Builtin = if p.is_any_define_named_own() {
            builtin::DefineNamedOwnIC_NoFeedback
        } else {
            builtin::StoreIC_NoFeedback
        };
        self.tail_call_builtin_with_3_args::<JSAny, Object, Object>(
            builtin,
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.name(),
            p.value(),
        );
        self.bind(miss);
        let runtime: FunctionId =
            if p.is_any_define_named_own() { FunctionId::DefineNamedOwnIC_Miss } else { FunctionId::StoreIC_Miss };
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
            runtime,
            TNode::from_t_node_context(p.context()),
            p.value(),
            p.slot(),
            p.vector(),
            p.receiver(),
            p.name(),
        );
    }

    pub unsafe fn store_global_ic(&self, pp: Ptr<StoreICParameters>) {
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_lexical_var =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_heapobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(pp.vector()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_623_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        let maybe_weak_ref = self.load_feedback_vector_slot::<TaggedIndex>(
            cast!(self, pp.vector(), HeapObject, FeedbackVector),
            pp.slot(),
            0,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(maybe_weak_ref)),
            if_lexical_var,
            if_heapobject,
            BranchHint::None,
        );
        self.bind(if_heapobject);
        {
            rt::object!(
                try_handler =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            // This branch also handles the "handler mode": the weak reference is
            // cleared, the feedback extra is the handler. In that case we jump to
            // try_handler. (See FeedbackNexus::configure_handler_mode.)
            let property_cell = cast!(
                self,
                self.get_heap_object_assume_weak_with_if_cleared(maybe_weak_ref, try_handler),
                HeapObject,
                PropertyCell
            );
            rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
            self.store_global_ic_property_cell_case(property_cell, pp.value(), direct_exit.p(), miss);
            self.bind(try_handler);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"StoreGlobalIC_try_handler".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1465_VALUE.p() }),
            ));
            let handler = self.load_feedback_vector_slot::<TaggedIndex>(
                cast!(self, pp.vector(), HeapObject, FeedbackVector),
                pp.slot(),
                TAGGED_SIZE,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_maybe_object(handler),
                    TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_258_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            // DCHECK(pp->receiver_is_null());
            // DCHECK(pp->flags_is_null());
            let native_context = self.load_native_context(pp.context());
            let receiver = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                    TNode::from_t_node_native_context(native_context),
                    ContextField::GLOBAL_PROXY_INDEX as i32
                ),
                Object,
                JSReceiver
            );
            let mut p = self.make_store_ic_parameters(
                pp.context(),
                optional_3::from_value_3::<_, JSReceiver>(receiver),
                pp.name(),
                pp.value(),
                optional_3::from_nullopt_t(NULLOPT),
                pp.slot(),
                pp.vector(),
                StoreICMode::Default,
            );
            self.handle_store_ic_handler_case(p.p(), handler, miss, ICMode::GlobalIC, ElementSupport::OnlyProperties);
            self.bind(miss);
            self.tail_call_runtime_heap_object_object(
                FunctionId::StoreGlobalIC_Miss,
                TNode::from_t_node_context(pp.context()),
                pp.value(),
                pp.slot(),
                pp.vector(),
                pp.name(),
            );
        }
        self.bind(if_lexical_var);
        // This branch handles the "lexical variable mode": the feedback is a SMI
        // encoding the variable location. (See
        // FeedbackNexus::configure_lexical_var_mode.)
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Store lexical variable".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_929_VALUE.p() }),
        ));
        let lexical_handler = self.smi_untag(cast!(self, maybe_weak_ref, MaybeObject, Smi));
        let context_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.decode_word::<{ BIT_FIELD_SHIFT_0 }, { BitField::<u32, 0, 12, u32>::MASK_U32 }>(
                TNode::from_t_node_int_ptr_t(lexical_handler),
            ),
        ));
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.decode_word::<{ BIT_FIELD_SHIFT_12 }, { BitField::<u32, 12, 18, u32>::MASK_U32 }>(
                TNode::from_t_node_int_ptr_t(lexical_handler),
            ),
        ));
        let script_context = self.load_script_context(pp.context(), context_index);
        self.base_torque_generated_exported_macros_assembler.StoreContextElement(
            script_context,
            slot_index,
            pp.value(),
        );
        self.return_(pp.value());
        self.bind(no_feedback);
        self.tail_call_runtime_with_2_args(
            FunctionId::StoreGlobalICNoFeedback_Miss,
            TNode::from_t_node_context(pp.context()),
            pp.value(),
            pp.name(),
        );
    }

    pub unsafe fn store_global_ic_property_cell_case(
        &self,
        property_cell: TNode<PropertyCell>,
        value: TNode<Object>,
        exit_point: Ptr<ExitPoint>,
        miss: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"StoreGlobalIC_TryPropertyCellCase".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_840_VALUE.p() }),
        ));
        // Load the payload of the global parameter cell. A hole indicates that
        // the cell has been invalidated and that the store must be handled by the
        // runtime.
        let cell_contents = self
            .load_object_field(TNode::from_t_node_property_cell(property_cell), offset_of!(PropertyCell, value) as i32);
        let details = self.load_and_untag_to_word32_object_field(
            TNode::from_t_node_property_cell(property_cell),
            offset_of!(PropertyCell, property_details_raw) as i32,
        );
        self.goto_if(
            TNode::from_t_node(self.is_set_word32_with_mask(
                TNode::from_t_node_int32_t(details),
                PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
            )),
            miss,
            GotoHint::None,
        );
        let type_ = self
            .decode_word32::<{ BIT_FIELD_SHIFT_5 }, { <BitField<PropertyCellType, 5, 3>>::MASK_PROPERTY_CELL_TYPE }>(
                TNode::from_t_node_int32_t(details),
            );
        rt::object!(
            constant = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            store = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(type_),
                TNode::from_t_node_int32_t(self.int32_constant(PropertyCellType::Constant as i32)),
            )),
            constant,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(type_),
                TNode::from_t_node_int32_t(self.int32_constant(PropertyCellType::Mutable as i32)),
            )),
            store,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(cell_contents))),
            not_smi,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            miss,
            GotoHint::None,
        );
        self.goto(store);
        self.bind(not_smi);
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))), miss, GotoHint::None);
        let expected_map = self.load_map(cast!(self, cell_contents, Object, HeapObject));
        let map = self.load_map(cast!(self, value, Object, HeapObject));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(expected_map),
                TNode::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_19_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        self.goto(store);
        self.bind(store);
        self.store_object_field_object(
            TNode::from_t_node_property_cell(property_cell),
            offset_of!(PropertyCell, value) as i32,
            value,
        );
        exit_point.return_(value);
        self.bind(constant);
        // Since |value| is never the hole, the equality check below also handles an
        // invalidated property cell correctly.
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(cell_contents),
                TNode::from_t_node_object(value),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1471_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        exit_point.return_(value);
    }

    pub unsafe fn keyed_store_ic(&self, p: Ptr<StoreICParameters>) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        {
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_polymorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                try_megamorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                no_feedback =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                try_polymorphic_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let receiver_map = p.receiver_map();
            self.goto_if(TNode::from_t_node(self.is_deprecated_map(receiver_map)), miss, GotoHint::None);
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(p.vector()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_584_VALUE.p() }),
                )),
                no_feedback,
                GotoHint::None,
            );
            // Check monomorphic case.
            let weak_receiver_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
                self.make_weak(TNode::from_t_node_map(receiver_map)),
            );
            let feedback = self.try_monomorphic_case(
                p.slot(),
                cast!(self, p.vector(), HeapObject, FeedbackVector),
                weak_receiver_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            self.bind(if_handler);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreIC_if_handler".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1178_VALUE.p() }),
            ));
            self.handle_store_ic_handler_case(
                p,
                var_handler.value(),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::SupportElements,
            );
            self.bind(try_polymorphic);
            let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
            // CheckPolymorphic case.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreIC_try_polymorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1607_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.is_weak_fixed_array_map(
                    TNode::from_t_node_map(self.load_map(strong_feedback)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1992_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            self.handle_polymorphic_case(
                weak_receiver_map,
                cast!(self, strong_feedback, HeapObject, WeakFixedArray),
                if_handler,
                var_handler,
                miss,
            );
            self.bind(try_megamorphic);
            // Check megamorphic case.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreIC_try_megamorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_100_VALUE.p() }),
            ));
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2036_VALUE.p() }),
                )),
                no_feedback,
                try_polymorphic_name,
                BranchHint::None,
            );
            self.bind(no_feedback);
            self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, HeapObject>(
                builtin::KeyedStoreIC_Megamorphic,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                p.name(),
                p.value(),
                p.slot(),
                p.vector(),
            );
            self.bind(try_polymorphic_name);
            // We might have a name in feedback, and a fixed array in the next slot.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreIC_try_polymorphic_name".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_141_VALUE.p() }),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_name = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                if_polymorphic_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                feedback_matches =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_internalized =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_notinternalized =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            // Fast-case: The recorded {feedback} matches the {name}.
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_object(p.name()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1143_VALUE.p() }),
                )),
                feedback_matches,
                GotoHint::None,
            );
            {
                // Try to internalize the {name} if it isn't already.
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_to_name(p.name(), miss, var_index, if_internalized, var_name, miss, if_notinternalized);
            }
            self.bind(if_internalized);
            // The {var_name} now contains a unique name.
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_name(var_name.value()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1287_VALUE.p() }),
                )),
                if_polymorphic_name,
                miss,
                BranchHint::None,
            );
            self.bind(if_notinternalized);
            {
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_internalize_string(
                    cast!(self, p.name(), Object, String),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    miss,
                );
            }
            self.bind(feedback_matches);
            var_name.assign(cast!(self, p.name(), Object, Name));
            self.goto(if_polymorphic_name);
            self.bind(if_polymorphic_name);
            // If the name comparison succeeded, we know we have a feedback vector
            // with at least one map/handler pair.
            let feedback_element = self.load_feedback_vector_slot::<TaggedIndex>(
                cast!(self, p.vector(), HeapObject, FeedbackVector),
                p.slot(),
                TAGGED_SIZE,
            );
            let array = cast!(self, feedback_element, MaybeObject, WeakFixedArray);
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_polymorphic_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_polymorphic_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_polymorphic_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.handle_polymorphic_case(
                weak_receiver_map,
                array,
                if_polymorphic_handler,
                var_polymorphic_handler,
                miss,
            );
            self.bind(if_polymorphic_handler);
            let mut name_p = p.with_name(TNode::from_t_node_name(var_name.value()));
            self.handle_store_ic_handler_case(
                name_p.p(),
                var_polymorphic_handler.value(),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::SupportElements,
            );
        }
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"KeyedStoreIC_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1340_VALUE.p() }),
        ));
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
            FunctionId::KeyedStoreIC_Miss,
            TNode::from_t_node_context(p.context()),
            p.value(),
            p.slot(),
            p.vector(),
            p.receiver(),
            p.name(),
        );
    }

    pub unsafe fn define_keyed_own_ic(&self, p: Ptr<StoreICParameters>) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        {
            {
                // TODO(v8:13451): Port set_function_name to an ic so that we can remove
                // the runtime call here. Potentially we may also remove the
                // StoreICParameters flags and have builtins:kDefineKeyedOwnIC reusing
                // StoreWithVectorDescriptor again.
                rt::object!(
                    did_set_function_name_if_needed = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let needs_set_function_name = self.word32_and(
                    self.smi_to_int32(p.flags()),
                    self.int32_constant(DefineKeyedOwnPropertyFlag::SetFunctionName as i32),
                );
                self.goto_if_not(
                    TNode::from_t_node_int32_t(needs_set_function_name),
                    did_set_function_name_if_needed,
                    GotoHint::None,
                );
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_set_function_name".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_965_VALUE.p() }),
                ));
                self.call_runtime_with_2_args::<Object>(
                    FunctionId::SetFunctionName,
                    TNode::from_t_node_context(p.context()),
                    p.value(),
                    p.name(),
                );
                self.goto(did_set_function_name_if_needed);
                self.bind(did_set_function_name_if_needed);
            }
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_polymorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                try_megamorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                no_feedback =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                try_polymorphic_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let receiver_map = p.receiver_map();
            self.goto_if(TNode::from_t_node(self.is_deprecated_map(receiver_map)), miss, GotoHint::None);
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(p.vector()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_757_VALUE.p() }),
                )),
                no_feedback,
                GotoHint::None,
            );
            // Check monomorphic case.
            let weak_receiver_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
                self.make_weak(TNode::from_t_node_map(receiver_map)),
            );
            let feedback = self.try_monomorphic_case(
                p.slot(),
                cast!(self, p.vector(), HeapObject, FeedbackVector),
                weak_receiver_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            self.bind(if_handler);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_if_handler".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1963_VALUE.p() }),
            ));
            self.handle_store_ic_handler_case(
                p,
                var_handler.value(),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::SupportElements,
            );
            self.bind(try_polymorphic);
            let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
            // CheckPolymorphic case.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_try_polymorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1315_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.is_weak_fixed_array_map(
                    TNode::from_t_node_map(self.load_map(strong_feedback)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1868_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            self.handle_polymorphic_case(
                weak_receiver_map,
                cast!(self, strong_feedback, HeapObject, WeakFixedArray),
                if_handler,
                var_handler,
                miss,
            );
            self.bind(try_megamorphic);
            // Check megamorphic case.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_try_megamorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1459_VALUE.p() }),
            ));
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1604_VALUE.p() }),
                )),
                no_feedback,
                try_polymorphic_name,
                BranchHint::None,
            );
            self.bind(no_feedback);
            self.tail_call_builtin_with_3_args::<JSAny, Object, Object>(
                builtin::DefineKeyedOwnIC_Megamorphic,
                TNode::from_t_node_context(p.context()),
                p.receiver(),
                p.name(),
                p.value(),
            );
            self.bind(try_polymorphic_name);
            // We might have a name in feedback, and a fixed array in the next slot.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_try_polymorphic_name".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_724_VALUE.p() }),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_name = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                if_polymorphic_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                feedback_matches =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_internalized =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_notinternalized =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            // Fast-case: The recorded {feedback} matches the {name}.
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_object(p.name()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1089_VALUE.p() }),
                )),
                feedback_matches,
                GotoHint::None,
            );
            {
                // Try to internalize the {name} if it isn't already.
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_to_name(p.name(), miss, var_index, if_internalized, var_name, miss, if_notinternalized);
            }
            self.bind(if_internalized);
            // The {var_name} now contains a unique name.
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_name(var_name.value()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_683_VALUE.p() }),
                )),
                if_polymorphic_name,
                miss,
                BranchHint::None,
            );
            self.bind(if_notinternalized);
            {
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_internalize_string(
                    cast!(self, p.name(), Object, String),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    miss,
                );
            }
            self.bind(feedback_matches);
            var_name.assign(cast!(self, p.name(), Object, Name));
            self.goto(if_polymorphic_name);
            self.bind(if_polymorphic_name);
            // If the name comparison succeeded, we know we have a feedback vector
            // with at least one map/handler pair.
            let feedback_element = self.load_feedback_vector_slot::<TaggedIndex>(
                cast!(self, p.vector(), HeapObject, FeedbackVector),
                p.slot(),
                TAGGED_SIZE,
            );
            let array = cast!(self, feedback_element, MaybeObject, WeakFixedArray);
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_polymorphic_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_polymorphic_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_polymorphic_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.handle_polymorphic_case(
                weak_receiver_map,
                array,
                if_polymorphic_handler,
                var_polymorphic_handler,
                miss,
            );
            self.bind(if_polymorphic_handler);
            let mut name_p = p.with_name(TNode::from_t_node_name(var_name.value()));
            self.handle_store_ic_handler_case(
                name_p.p(),
                var_polymorphic_handler.value(),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::SupportElements,
            );
        }
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"DefineKeyedOwnIC_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1470_VALUE.p() }),
        ));
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
            FunctionId::DefineKeyedOwnIC_Miss,
            TNode::from_t_node_context(p.context()),
            p.value(),
            p.slot(),
            p.vector(),
            p.receiver(),
            p.name(),
        );
    }

    pub unsafe fn store_in_array_literal_ic(&self, p: Ptr<StoreICParameters>) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        {
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_polymorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                try_megamorphic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let array_map = p.receiver_map();
            self.goto_if(TNode::from_t_node(self.is_deprecated_map(array_map)), miss, GotoHint::None);
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(p.vector()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1854_VALUE.p() }),
                )),
                no_feedback,
                GotoHint::None,
            );
            let weak_array_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
                self.make_weak(TNode::from_t_node_map(array_map)),
            );
            let feedback = self.try_monomorphic_case(
                p.slot(),
                cast!(self, p.vector(), HeapObject, FeedbackVector),
                weak_array_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            self.bind(if_handler);
            {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_if_handler".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1085_VALUE.p() }),
                ));
                // This is a stripped-down version of handle_store_ic_handler_case.
                rt::object!(
                    if_transitioning_element_store = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_smi_handler = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                // Check used to identify the Slow case.
                // Currently only the Slow case uses a Smi handler.
                self.goto_if(
                    TNode::from_t_node(self.tagged_is_smi(var_handler.value())),
                    if_smi_handler,
                    GotoHint::None,
                );
                let handler = cast!(self, var_handler.value(), MaybeObject, HeapObject);
                self.goto_if_not(
                    TNode::from_t_node(self.is_code(handler)),
                    if_transitioning_element_store,
                    GotoHint::None,
                );
                let code_handler = self.cast_to_code(TNode::from_t_node_heap_object(handler));
                self.tail_call_stub_with_5_args::<JSAny, Object, Object, TaggedIndex, HeapObject>(
                    Ptr::to(&mut StoreWithVectorDescriptor::new().base.base),
                    code_handler,
                    TNode::from_t_node_context(p.context()),
                    p.receiver(),
                    p.name(),
                    p.value(),
                    p.slot(),
                    p.vector(),
                );
                self.bind(if_transitioning_element_store);
                let maybe_transition_map =
                    self.load_handler_data_field(cast!(self, handler, HeapObject, DataHandler), 1);
                let transition_map = cast!(
                    self,
                    self.get_heap_object_assume_weak_with_if_cleared(maybe_transition_map, miss),
                    HeapObject,
                    Map
                );
                self.goto_if(TNode::from_t_node(self.is_deprecated_map(transition_map)), miss, GotoHint::None);
                let code = self.cast_to_code(TNode::from_t_node_object(
                    self.load_object_field(handler, offset_of!(StoreHandler, base.smi_handler) as i32),
                ));
                self.tail_call_stub::<JSAny, Map, Object, TaggedIndex, HeapObject>(
                    Ptr::to(&mut StoreTransitionDescriptor::new().base.base),
                    code,
                    TNode::from_t_node_context(p.context()),
                    p.receiver(),
                    p.name(),
                    transition_map,
                    p.value(),
                    p.slot(),
                    p.vector(),
                );
                self.bind(if_smi_handler);
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_Slow".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p() }),
                ));
                self.tail_call_runtime_object_function_id_object(
                    FunctionId::StoreInArrayLiteralIC_Slow,
                    TNode::from_t_node_context(p.context()),
                    p.value(),
                    p.receiver(),
                    p.name(),
                );
            }
            self.bind(try_polymorphic);
            let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_try_polymorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_862_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.is_weak_fixed_array_map(
                    TNode::from_t_node_map(self.load_map(strong_feedback)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_551_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            self.handle_polymorphic_case(
                weak_array_map,
                cast!(self, strong_feedback, HeapObject, WeakFixedArray),
                if_handler,
                var_handler,
                miss,
            );
            self.bind(try_megamorphic);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_try_megamorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_745_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_851_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            self.tail_call_runtime_object_function_id_object(
                FunctionId::StoreInArrayLiteralIC_Slow,
                TNode::from_t_node_context(p.context()),
                p.value(),
                p.receiver(),
                p.name(),
            );
        }
        self.bind(no_feedback);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"StoreInArrayLiteralIC_NoFeedback".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1835_VALUE.p() }),
        ));
        self.tail_call_builtin_with_3_args::<JSAny, Object, Object>(
            builtin::CreateDataProperty,
            TNode::from_t_node_context(p.context()),
            p.receiver(),
            p.name(),
            p.value(),
        );
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"StoreInArrayLiteralIC_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_355_VALUE.p() }),
        ));
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
            FunctionId::StoreInArrayLiteralIC_Miss,
            TNode::from_t_node_context(p.context()),
            p.value(),
            p.slot(),
            p.vector(),
            p.receiver(),
            p.name(),
        );
    }

    // Public methods.

    pub unsafe fn generate_load_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_442_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2069_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_349_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1231_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1577_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.load_ic(p.p());
    }

    pub unsafe fn generate_load_ic_megamorphic(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2034_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_480_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1780_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_297_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1750_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.load_ic_megamorphic_fast(
            context,
            receiver,
            cast!(self, name, Object, Name),
            var_handler,
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        self.tail_call_builtin_with_5_args::<JSAny, Object, TaggedIndex, MaybeObject, HeapObject>(
            builtin::LoadIC_Handler,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            var_handler.value(),
            vector,
        );
        self.bind(miss);
        self.tail_call_runtime::<JSAny, TaggedIndex, HeapObject>(
            FunctionId::LoadIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_handler(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1664_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1785_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1512_VALUE.p() }),
        );
        let handler =
            self.unchecked_parameter::<MaybeObject>(LoadWithVectorAndHandlerDescriptorParameterIndices::Handler as i32);
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_391_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_205_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.load_ic_dictionary_handler(
            context,
            receiver,
            cast!(self, name, Object, Name),
            handler,
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        rt::object!(lazy_p = LazyLoadICParameters::construct(p.p()));
        self.handle_load_ic_handler_case(
            lazy_p,
            handler,
            miss,
            direct_exit.p(),
            ICMode::NonGlobalIC,
            OnNonExistent::ReturnUndefined,
            ElementSupport::OnlyProperties,
            LoadAccessMode::Load,
        );
        self.bind(miss);
        direct_exit.return_call_runtime(FunctionId::LoadIC_Miss, context, receiver, name, slot, vector);
    }

    pub unsafe fn generate_load_ic_noninlined(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_298_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1414_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_618_VALUE.p() }),
        );
        let vector = self.parameter::<FeedbackVector>(
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1476_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2085_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let feedback_element = self.load_feedback_vector_slot::<TaggedIndex>(vector, slot, 0);
        let feedback = cast!(self, feedback_element, MaybeObject, HeapObject);
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            TNode::from_t_node_feedback_vector(vector),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        let lookup_start_object_map = p.lookup_start_object_map();
        self.load_ic_noninlined(
            p.p(),
            lookup_start_object_map,
            feedback,
            var_handler,
            if_handler,
            miss,
            direct_exit.p(),
        );
        self.bind(if_handler);
        {
            rt::object!(lazy_p = LazyLoadICParameters::construct(p.p()));
            self.handle_load_ic_handler_case(
                lazy_p,
                var_handler.value(),
                miss,
                direct_exit.p(),
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
        }
        self.bind(miss);
        direct_exit.return_call_runtime(FunctionId::LoadIC_Miss, context, p.receiver(), name, slot, vector);
    }

    pub unsafe fn generate_load_ic_no_feedback(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadNoFeedbackDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_193_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_775_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadNoFeedbackDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1505_VALUE.p() }),
        );
        let ic_kind = self.parameter_2::<Smi>(
            LoadNoFeedbackDescriptorParameterIndices::ICKind as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_403_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            self.tagged_index_constant(FeedbackSlot::invalid().to_int() as isize),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.load_ic_no_feedback(p.p(), ic_kind);
    }

    pub unsafe fn generate_load_ic_trampoline(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_20_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1559_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_995_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_88_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_4_args::<JSAny, Object, TaggedIndex, FeedbackVector>(
            builtin::LoadIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_uninitialized_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1944_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1844_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_220_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        rt::object!(
            uninitialized =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Load feedback slot.
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET - HEAP_OBJECT_TAG;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = self.element_offset_from_index_tagged_index(slot, ElementsKind::HOLEY_ELEMENTS, 0);
        let feedback = cast!(
            self,
            self.load_with_offset::<MaybeObject, MachineTypeOfUnion<MaybeObject>>(
                vector.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_add(offset, self.int_ptr_constant(header_size as isize)))
            ),
            MaybeObject,
            HeapObjectReference
        );
        // We always patch LoadICUninitializedBaseline to another handler. If the
        // feedback slot is set but the stub is still LoadICUninitializedBaseline,
        // this means that either the feedback slot is set before the Baseline code is
        // compiled, or there exists multiple LoadICUninitializedBaseline calls that
        // share a same feedback slot. In either case, we will patch the stub
        // according to the existing feedback.
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1003_VALUE.p() }),
            )),
            uninitialized,
            GotoHint::None,
        );
        self.tail_call_runtime::<JSAny, TaggedIndex, FeedbackVector>(
            FunctionId::PatchLoadICUninitializedBaseline,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
        self.bind(uninitialized);
        self.tail_call_runtime::<JSAny, TaggedIndex, FeedbackVector>(
            FunctionId::LoadIC_Miss_FromBaseline,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_generic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1353_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1491_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1238_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            TNode::from_t_node_feedback_vector(vector),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.load_ic(p.p());
    }

    pub unsafe fn generate_load_ic_field_baseline(
        &self,
        field_location: FieldLocation,
        field_kind: FieldKind,
        field_index: i32,
    ) {
        let receiver = self.parameter::<JSAny>(
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_414_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1863_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        // lazy_context
        // lazy_name
        // lazy_slot
        rt::object!(
            lazy_p = LazyLoadICParameters::construct_with_context(
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0
                ),
                receiver,
                Ptr::to(&mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || name)).0),
                Ptr::to(&mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || slot)).0),
                TNode::from_t_node_feedback_vector(vector),
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT)
            )
        );
        self.load_ic_field(lazy_p, field_location, field_kind, field_index);
    }

    pub unsafe fn generate_load_ic_constant_from_prototype_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_458_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1380_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1803_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(receiver))), miss, GotoHint::None);
        let map = self.load_map(self.unchecked_cast_t_node::<HeapObject, JSAny>(receiver));
        let weak_map =
            TNode::<HeapObjectReference>::from_t_node_heap_object_weak(self.make_weak(TNode::from_t_node_map(map)));
        self.try_monomorphic_case(slot, vector, weak_map, if_handler, var_handler, miss);
        self.bind(if_handler);
        {
            self.goto_if_not(TNode::from_t_node(self.is_strong(var_handler.value())), miss, GotoHint::None);
            self.goto_if(
                TNode::from_t_node(self.is_code(cast!(self, var_handler.value(), MaybeObject, HeapObject))),
                miss,
                GotoHint::None,
            );
            let handler = cast!(self, var_handler.value(), MaybeObject, DataHandler);
            // Check prototype validity cell.
            let maybe_validity_cell = self.load_object_field(
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                offset_of!(LoadHandler, base.validity_cell) as i32,
            );
            let validity_cell_value = self.check_prototype_validity_cell(maybe_validity_cell, miss);
            // check_prototype_validity_cell guarantees that the returned value is not
            // a cleared weak reference value.
            // Check handler's kind.
            let smi_handler = cast!(
                self,
                self.load_object_field(
                    TNode::<HeapObject>::from_t_node_data_handler(handler),
                    offset_of!(LoadHandler, base.smi_handler) as i32
                ),
                Object,
                Smi
            );
            self.goto_if_not(
                TNode::from_t_node(self.smi_equal(
                    smi_handler,
                    self.smi_constant_i32(<BitField<LoadHandlerKind, 0, 4>>::encode(
                        LoadHandlerKind::ConstantFromPrototype,
                    ) as i32),
                )),
                miss,
                GotoHint::None,
            );
            // Load constant from the handler.
            rt::object!(
                is_smi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_not_smi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let constant = self.load_handler_data_field(handler, 1);
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(constant)),
                is_smi,
                is_not_smi,
                BranchHint::None,
            );
            self.bind(is_smi);
            let result = cast!(self, constant, MaybeObject, Object);
            direct_exit.return_(result);
            self.bind(is_not_smi);
            let result = TNode::<Object>::from_t_node_heap_object(
                self.get_heap_object_assume_weak_with_if_cleared(constant, miss),
            );
            direct_exit.return_(result);
        }
        self.bind(miss);
        direct_exit.return_call_runtime(FunctionId::LoadIC_Miss_FromBaseline, context, receiver, name, slot, vector);
    }

    pub unsafe fn generate_load_ic_string_length_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1629_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_526_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_175_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            update_feedback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(receiver))), miss, GotoHint::None);
        self.goto_if_not(
            TNode::from_t_node(self.is_string(self.unchecked_cast_t_node::<HeapObject, JSAny>(receiver))),
            miss,
            GotoHint::None,
        );
        let result = self.load_string_length_as_smi(self.unchecked_cast_t_node::<String, JSAny>(receiver));
        // Check if feedback slot is uninitialized.
        // TODO(chromium:429351411): Consider removing this check when we have a
        // bytecode hint.
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET - HEAP_OBJECT_TAG;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = self.element_offset_from_index_tagged_index(slot, ElementsKind::HOLEY_ELEMENTS, 0);
        let feedback = cast!(
            self,
            self.load_with_offset::<MaybeObject, MachineTypeOfUnion<MaybeObject>>(
                vector.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_add(offset, self.int_ptr_constant(header_size as isize)))
            ),
            MaybeObject,
            HeapObjectReference
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_837_VALUE.p() }),
            )),
            update_feedback,
            GotoHint::None,
        );
        direct_exit.return_(TNode::from_t_node_smi(result));
        self.bind(update_feedback);
        self.tail_call_runtime_with_3_args_2::<JSAny, TaggedIndex, FeedbackVector>(
            FunctionId::GetStringLengthAndUpdateFeedback,
            TNode::from_t_node_context(context),
            receiver,
            slot,
            vector,
        );
        self.bind(miss);
        direct_exit.return_call_runtime(FunctionId::LoadIC_Miss_FromBaseline, context, receiver, name, slot, vector);
    }

    pub unsafe fn generate_load_ic_trampoline_megamorphic(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1278_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_883_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_445_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_997_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.load_ic_megamorphic_fast(
            context,
            receiver,
            cast!(self, name, Object, Name),
            var_handler,
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        self.tail_call_builtin_with_5_args::<JSAny, Object, TaggedIndex, MaybeObject, FeedbackVector>(
            builtin::LoadIC_Handler,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            var_handler.value(),
            self.load_feedback_vector_for_stub(),
        );
        self.bind(miss);
        self.tail_call_runtime::<JSAny, TaggedIndex, FeedbackVector>(
            FunctionId::LoadIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            self.load_feedback_vector_for_stub(),
        );
    }

    pub unsafe fn generate_load_super_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithReceiverAndVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1322_VALUE.p() }),
        );
        let lookup_start_object = self.parameter::<JSAny>(
            LoadWithReceiverAndVectorDescriptorParameterIndices::LookupStartObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2032_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithReceiverAndVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1126_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithReceiverAndVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1150_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithReceiverAndVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_361_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithReceiverAndVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1473_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_value_2(lookup_start_object),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.load_super_ic(p.p());
    }

    pub unsafe fn generate_load_super_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithReceiverBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_368_VALUE.p() }),
        );
        let lookup_start_object = self.parameter::<Object>(
            LoadWithReceiverBaselineDescriptorParameterIndices::LookupStartObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_379_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithReceiverBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1739_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithReceiverBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2015_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::LoadSuperIC,
            TNode::from_t_node_context(context),
            receiver,
            lookup_start_object,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_global_ic_no_feedback(&self) {
        let name = self.parameter::<Object>(
            LoadGlobalNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadGlobalNoFeedbackDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_239_VALUE.p() }),
        );
        let ic_kind = self.parameter_2::<Smi>(
            LoadGlobalNoFeedbackDescriptorParameterIndices::ICKind as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1097_VALUE.p() }),
        );
        self.load_global_ic_no_feedback(context, name, ic_kind);
    }

    pub unsafe fn generate_load_global_ic(&self, typeof_mode: TypeofMode) {
        let name = self.parameter::<Name>(
            LoadGlobalWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1330_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadGlobalWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1677_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadGlobalWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_115_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadGlobalWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_376_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        // lazy_slot
        // lazy_context
        // lazy_name
        self.load_global_ic(
            vector,
            Ptr::to(&mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || slot)).0),
            Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(move || context)).0),
            Ptr::to(&mut rt::scoped::<function_3<TNode<Name>>>(rt::function!(move || name)).0),
            typeof_mode,
            direct_exit.p(),
        );
    }

    pub unsafe fn generate_load_global_ic_trampoline(&self, typeof_mode: TypeofMode) {
        let name = self.parameter::<Object>(
            LoadGlobalDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_516_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadGlobalDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_181_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadGlobalDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1148_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_3_args::<Object, TaggedIndex, FeedbackVector>(
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::from_t_node_context(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_global_ic_baseline(&self, typeof_mode: TypeofMode) {
        let name = self.parameter::<Object>(
            LoadGlobalBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2095_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadGlobalBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_710_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_3_args::<Object, TaggedIndex, FeedbackVector>(
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::from_t_node_context(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn lookup_context(
        &self,
        lazy_name: Ptr<function_3<TNode<Object>>>,
        depth: TNode<TaggedIndex>,
        lazy_slot: Ptr<function_3<TNode<TaggedIndex>>>,
        context: TNode<Context>,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
    ) {
        rt::object!(
            slowpath = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Check for context extensions to allow the fast path.
        let slot_context = self.goto_if_has_context_extension_up_to_depth(
            context,
            self.unsigned(TNode::from_t_node_int32_t(
                self.truncate_word_to_int32(TNode::from_t_node_int_ptr_t(self.tagged_index_to_int_ptr(depth))),
            )),
            slowpath,
        );
        // Fast path does a normal load context.
        let slot = lazy_slot.call();
        self.return_(if matches!(context_mode, ContextMode::HasContextCells) {
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElement(slot_context, self.tagged_index_to_int_ptr(slot))
        } else {
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell(slot_context, self.tagged_index_to_int_ptr(slot))
        });
        // Slow path when we have to call out to the runtime.
        self.bind(slowpath);
        let name = lazy_name.call();
        let function_id: FunctionId = if matches!(typeof_mode, TypeofMode::Inside) {
            FunctionId::LoadLookupSlotInsideTypeof
        } else {
            FunctionId::LoadLookupSlot
        };
        self.tail_call_runtime_with_arg(function_id, TNode::from_t_node_context(context), name);
    }

    pub unsafe fn generate_lookup_context_trampoline(&self, typeof_mode: TypeofMode, context_mode: ContextMode) {
        self.lookup_context(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self.parameter::<Object>(
                    LookupTrampolineDescriptorParameterIndices::Name as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_203_VALUE.p() })
                )))
                .0,
            ),
            self.parameter::<TaggedIndex>(
                LookupTrampolineDescriptorParameterIndices::Depth as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1120_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || self
                    .parameter::<TaggedIndex>(
                        LookupTrampolineDescriptorParameterIndices::Slot as i32,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1307_VALUE.p() })
                    )))
                .0,
            ),
            self.parameter::<Context>(
                LookupTrampolineDescriptorParameterIndices::CONTEXT as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1649_VALUE.p() }),
            ),
            typeof_mode,
            context_mode,
        );
    }

    pub unsafe fn generate_lookup_context_baseline(&self, typeof_mode: TypeofMode, context_mode: ContextMode) {
        self.lookup_context(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self.parameter::<Object>(
                    LookupBaselineDescriptorParameterIndices::Name as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1502_VALUE.p() })
                )))
                .0,
            ),
            self.parameter::<TaggedIndex>(
                LookupBaselineDescriptorParameterIndices::Depth as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1767_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || self
                    .parameter::<TaggedIndex>(
                        LookupBaselineDescriptorParameterIndices::Slot as i32,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_685_VALUE.p() })
                    )))
                .0,
            ),
            self.load_context_from_baseline(),
            typeof_mode,
            context_mode,
        );
    }

    pub unsafe fn lookup_global_ic(
        &self,
        lazy_name: Ptr<function_3<TNode<Object>>>,
        depth: TNode<TaggedIndex>,
        lazy_slot: Ptr<function_3<TNode<TaggedIndex>>>,
        context: TNode<Context>,
        lazy_feedback_vector: Ptr<function_3<TNode<FeedbackVector>>>,
        typeof_mode: TypeofMode,
    ) {
        rt::object!(
            slowpath = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Check for context extensions to allow the fast path
        self.goto_if_has_context_extension_up_to_depth(
            context,
            self.unsigned(TNode::from_t_node_int32_t(
                self.truncate_word_to_int32(TNode::from_t_node_int_ptr_t(self.tagged_index_to_int_ptr(depth))),
            )),
            slowpath,
        );
        // Fast path does a normal load global
        self.tail_call_builtin_with_3_args::<Object, TaggedIndex, FeedbackVector>(
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::from_t_node_context(context),
            lazy_name.call(),
            lazy_slot.call(),
            lazy_feedback_vector.call(),
        );
        // Slow path when we have to call out to the runtime
        self.bind(slowpath);
        let function_id: FunctionId = if matches!(typeof_mode, TypeofMode::Inside) {
            FunctionId::LoadLookupSlotInsideTypeof
        } else {
            FunctionId::LoadLookupSlot
        };
        self.tail_call_runtime_with_arg(function_id, TNode::from_t_node_context(context), lazy_name.call());
    }

    pub unsafe fn generate_lookup_global_ic(&self, typeof_mode: TypeofMode) {
        self.lookup_global_ic(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self.parameter::<Object>(
                    LookupWithVectorDescriptorParameterIndices::Name as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1955_VALUE.p() })
                )))
                .0,
            ),
            self.parameter::<TaggedIndex>(
                LookupWithVectorDescriptorParameterIndices::Depth as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1070_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || self
                    .parameter::<TaggedIndex>(
                        LookupWithVectorDescriptorParameterIndices::Slot as i32,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2010_VALUE.p() })
                    )))
                .0,
            ),
            self.parameter::<Context>(
                LookupWithVectorDescriptorParameterIndices::CONTEXT as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1770_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<FeedbackVector>>>(rt::function!(move || self
                    .parameter::<FeedbackVector>(
                        LookupWithVectorDescriptorParameterIndices::Vector as i32,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1531_VALUE.p() })
                    )))
                .0,
            ),
            typeof_mode,
        );
    }

    pub unsafe fn generate_lookup_global_ic_trampoline(&self, typeof_mode: TypeofMode) {
        self.lookup_global_ic(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self.parameter::<Object>(
                    LookupTrampolineDescriptorParameterIndices::Name as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_473_VALUE.p() })
                )))
                .0,
            ),
            self.parameter::<TaggedIndex>(
                LookupTrampolineDescriptorParameterIndices::Depth as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1071_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || self
                    .parameter::<TaggedIndex>(
                        LookupTrampolineDescriptorParameterIndices::Slot as i32,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1223_VALUE.p() })
                    )))
                .0,
            ),
            self.parameter::<Context>(
                LookupTrampolineDescriptorParameterIndices::CONTEXT as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_490_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<FeedbackVector>>>(rt::function!(
                    move || self.load_feedback_vector_for_stub()
                ))
                .0,
            ),
            typeof_mode,
        );
    }

    pub unsafe fn generate_lookup_global_ic_baseline(&self, typeof_mode: TypeofMode) {
        self.lookup_global_ic(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self.parameter::<Object>(
                    LookupBaselineDescriptorParameterIndices::Name as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_815_VALUE.p() })
                )))
                .0,
            ),
            self.parameter::<TaggedIndex>(
                LookupBaselineDescriptorParameterIndices::Depth as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_591_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<TaggedIndex>>>(rt::function!(move || self
                    .parameter::<TaggedIndex>(
                        LookupBaselineDescriptorParameterIndices::Slot as i32,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_555_VALUE.p() })
                    )))
                .0,
            ),
            self.load_context_from_baseline(),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<FeedbackVector>>>(rt::function!(
                    move || self.load_feedback_vector_from_baseline()
                ))
                .0,
            ),
            typeof_mode,
        );
    }

    pub unsafe fn generate_keyed_load_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedLoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_825_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedLoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_721_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedLoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1241_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            KeyedLoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1463_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            KeyedLoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1186_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.keyed_load_ic(p.p(), LoadAccessMode::Load);
    }

    pub unsafe fn generate_keyed_load_ic_handler(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_569_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1087_VALUE.p() }),
        );
        let handler =
            self.unchecked_parameter::<MaybeObject>(LoadWithVectorAndHandlerDescriptorParameterIndices::Handler as i32);
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_979_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorAndHandlerDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1834_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        rt::object!(lazy_p = LazyLoadICParameters::construct(p.p()));
        self.handle_load_ic_handler_case(
            lazy_p,
            handler,
            miss,
            direct_exit.p(),
            ICMode::NonGlobalIC,
            OnNonExistent::ReturnUndefined,
            ElementSupport::SupportElements,
            LoadAccessMode::Load,
        );
        self.bind(miss);
        self.tail_call_runtime::<JSAny, TaggedIndex, HeapObject>(
            FunctionId::KeyedLoadIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_enumerated_keyed_load_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            EnumeratedKeyedLoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_12_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            EnumeratedKeyedLoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1417_VALUE.p() }),
        );
        let enum_index = self.parameter_2::<Smi>(
            EnumeratedKeyedLoadDescriptorParameterIndices::EnumIndex as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_302_VALUE.p() }),
        );
        let cache_type = self.parameter::<Object>(
            EnumeratedKeyedLoadDescriptorParameterIndices::CacheType as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_200_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            EnumeratedKeyedLoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_973_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            EnumeratedKeyedLoadDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_288_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            EnumeratedKeyedLoadDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_405_VALUE.p() }),
        );
        let lookup_start_object = NULLOPT;
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(lookup_start_object),
            optional_3::from_value_2(enum_index),
            optional_3::from_value_2(cache_type),
        );
        self.keyed_load_ic(p.p(), LoadAccessMode::Load);
    }

    pub unsafe fn generate_keyed_load_ic_megamorphic(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedLoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_378_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedLoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1103_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedLoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2067_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            KeyedLoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1743_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            KeyedLoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1991_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.keyed_load_ic_megamorphic_fast(context, receiver, name, var_handler, if_other_handler, generic);
        self.bind(if_other_handler);
        // Without a feedback vector the handler couldn't miss.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2068_VALUE.p() }),
            )),
            generic,
            GotoHint::None,
        );
        self.tail_call_builtin_with_5_args::<JSAny, Object, TaggedIndex, MaybeObject, HeapObject>(
            builtin::LoadIC_Handler,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            var_handler.value(),
            vector,
        );
        self.bind(generic);
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.keyed_load_ic_generic(p.p());
    }

    pub unsafe fn generate_keyed_load_ic_trampoline(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedLoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1324_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedLoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_930_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedLoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1555_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            KeyedLoadDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1139_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_4_args::<JSAny, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedLoadIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_load_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedLoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1947_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedLoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1196_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedLoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_319_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_4_args::<JSAny, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedLoadIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_enumerated_keyed_load_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1814_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1257_VALUE.p() }),
        );
        let enum_index = self.parameter_2::<Smi>(
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::EnumIndex as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1582_VALUE.p() }),
        );
        let cache_type = self.parameter::<Object>(
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::CacheType as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1233_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_956_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin::<JSAny, Smi, Object, TaggedIndex, FeedbackVector>(
            builtin::EnumeratedKeyedLoadIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            enum_index,
            cache_type,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_load_ic_trampoline_megamorphic(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedLoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_675_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedLoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_705_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedLoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_75_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            KeyedLoadDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_44_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.keyed_load_ic_megamorphic_fast(context, receiver, name, var_handler, generic, generic);
        self.bind(generic);
        self.tail_call_builtin_with_4_args::<JSAny, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedLoadIC_Megamorphic,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            self.load_feedback_vector_for_stub(),
        );
    }

    pub unsafe fn generate_keyed_load_ic_polymorphic_name(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_847_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_695_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_387_VALUE.p() }),
        );
        let vector = self.parameter::<FeedbackVector>(
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_82_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1769_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            TNode::from_t_node_feedback_vector(vector),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.keyed_load_ic_polymorphic_name(p.p(), LoadAccessMode::Load);
    }

    pub unsafe fn generate_store_global_ic(&self) {
        let name = self.parameter::<Object>(
            StoreGlobalWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1334_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreGlobalWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1348_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreGlobalWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1861_VALUE.p() }),
        );
        let flags = NULLOPT;
        let vector = self.parameter::<HeapObject>(
            StoreGlobalWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1310_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreGlobalWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1510_VALUE.p() }),
        );
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_nullopt_t(NULLOPT),
            name,
            value,
            optional_3::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        self.store_global_ic(p.p());
    }

    pub unsafe fn generate_store_global_ic_trampoline(&self) {
        let name = self.parameter::<Object>(
            StoreGlobalDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_980_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreGlobalDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1437_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreGlobalDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_201_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreGlobalDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1543_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_4_args::<Object, Object, TaggedIndex, FeedbackVector>(
            builtin::StoreGlobalIC,
            TNode::from_t_node_context(context),
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_global_ic_baseline(&self) {
        let name = self.parameter::<Object>(
            StoreGlobalBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_126_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreGlobalBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1549_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreGlobalBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_173_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_4_args::<Object, Object, TaggedIndex, FeedbackVector>(
            builtin::StoreGlobalIC,
            TNode::from_t_node_context(context),
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_321_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1822_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_829_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_739_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_855_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1145_VALUE.p() }),
        );
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_value_2(receiver),
            name,
            value,
            optional_3::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        self.store_ic(p.p());
    }

    pub unsafe fn generate_store_ic_megamorphic(&self) {
        let mut receiver = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1256_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2088_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_292_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_928_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_768_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_33_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.store_ic_megamorphic_fast(
            context,
            receiver.p(),
            cast!(self, name, Object, Name),
            value,
            var_handler,
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        self.tail_call_builtin::<JSAny, MaybeObject, Object, TaggedIndex, HeapObject>(
            builtin::StoreIC_Handler,
            TNode::from_t_node_context(context),
            receiver,
            name,
            var_handler.value(),
            value,
            slot,
            vector,
        );
        self.bind(miss);
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
            FunctionId::StoreIC_Miss,
            TNode::from_t_node_context(context),
            value,
            slot,
            vector,
            receiver,
            name,
        );
    }

    pub unsafe fn generate_store_ic_handler(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreWithVectorAndHandlerDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_898_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorAndHandlerDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1046_VALUE.p() }),
        );
        let handler = self
            .unchecked_parameter::<MaybeObject>(StoreWithVectorAndHandlerDescriptorParameterIndices::Handler as i32);
        let value = self.parameter::<Object>(
            StoreWithVectorAndHandlerDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2018_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorAndHandlerDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_771_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorAndHandlerDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1813_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorAndHandlerDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_676_VALUE.p() }),
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.store_ic_dictionary_handler(
            context,
            receiver,
            cast!(self, name, Object, Name),
            value,
            handler,
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_value_2(receiver),
            name,
            value,
            optional_3::from_nullopt_t(NULLOPT),
            slot,
            vector,
            StoreICMode::Default,
        );
        self.handle_store_ic_handler_case(p.p(), handler, miss, ICMode::NonGlobalIC, ElementSupport::OnlyProperties);
        self.bind(miss);
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, HeapObject, JSAny>(
            FunctionId::StoreIC_Miss,
            TNode::from_t_node_context(context),
            value,
            slot,
            vector,
            receiver,
            name,
        );
    }

    pub unsafe fn generate_store_ic_trampoline(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_17_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_778_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1818_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_841_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_888_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::StoreIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_ic_trampoline_megamorphic(&self) {
        let mut receiver = self.parameter::<JSAny>(
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1182_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1995_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1379_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1774_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_other_handler =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.store_ic_megamorphic_fast(
            context,
            receiver.p(),
            cast!(self, name, Object, Name),
            value,
            var_handler,
            if_other_handler,
            miss,
        );
        self.bind(if_other_handler);
        self.tail_call_builtin::<JSAny, MaybeObject, Object, TaggedIndex, FeedbackVector>(
            builtin::StoreIC_Handler,
            TNode::from_t_node_context(context),
            receiver,
            name,
            var_handler.value(),
            value,
            slot,
            self.load_feedback_vector_for_stub(),
        );
        self.bind(miss);
        self.tail_call_runtime_t_node_function_id::<TaggedIndex, FeedbackVector, JSAny>(
            FunctionId::StoreIC_Miss,
            TNode::from_t_node_context(context),
            value,
            slot,
            self.load_feedback_vector_for_stub(),
            receiver,
            name,
        );
    }

    pub unsafe fn generate_store_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_536_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1452_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_325_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::StoreIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_named_own_ic(&self, in_literal: bool) {
        let receiver = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1328_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1993_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1343_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_759_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2093_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
        );
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_value_2(receiver),
            name,
            value,
            optional_3::from_nullopt_t(flags),
            slot,
            vector,
            if in_literal { StoreICMode::DefineNamedOwnInLiteral } else { StoreICMode::DefineNamedOwn },
        );
        // StoreIC is a generic helper than handle both set and define own
        // named stores.
        self.store_ic(p.p());
    }

    pub unsafe fn generate_define_named_own_ic_trampoline(&self, in_literal: bool) {
        let receiver = self.parameter::<JSAny>(
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_874_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1990_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1019_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_635_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_518_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        let builtin: Builtin = if in_literal { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC };
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_named_own_ic_baseline(&self, in_literal: bool) {
        let receiver = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1865_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1707_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_658_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_641_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        let builtin: Builtin = if in_literal { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC };
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_store_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1782_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1371_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_340_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2012_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1099_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_616_VALUE.p() }),
        );
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_value_2(receiver),
            name,
            value,
            optional_3::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        self.keyed_store_ic(p.p());
    }

    pub unsafe fn generate_keyed_store_ic_trampoline(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_532_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_749_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1002_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_182_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_804_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedStoreIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_store_ic_trampoline_megamorphic(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1492_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1601_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1612_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1923_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1426_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedStoreIC_Megamorphic,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_store_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1254_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1106_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_820_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_682_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedStoreIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_keyed_own_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1010_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1185_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_98_VALUE.p() }),
        );
        let flags = self.parameter_2::<Smi>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_483_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_765_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2104_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            DefineKeyedOwnWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1062_VALUE.p() }),
        );
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_value_2(receiver),
            name,
            value,
            optional_3::from_value_2(flags),
            slot,
            vector,
            StoreICMode::DefineKeyedOwn,
        );
        self.define_keyed_own_ic(p.p());
    }

    pub unsafe fn generate_define_keyed_own_ic_trampoline(&self) {
        let receiver = self.parameter::<JSAny>(
            DefineKeyedOwnDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_541_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            DefineKeyedOwnDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1791_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            DefineKeyedOwnDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_446_VALUE.p() }),
        );
        let flags = self.parameter_2::<Smi>(
            DefineKeyedOwnDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_456_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            DefineKeyedOwnDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1702_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            DefineKeyedOwnDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_741_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_for_stub();
        self.tail_call_builtin::<JSAny, Object, Smi, TaggedIndex, FeedbackVector>(
            builtin::DefineKeyedOwnIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_keyed_own_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            DefineKeyedOwnBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2092_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            DefineKeyedOwnBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_633_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            DefineKeyedOwnBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_348_VALUE.p() }),
        );
        let flags = self.parameter_2::<Smi>(
            DefineKeyedOwnBaselineDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_586_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            DefineKeyedOwnBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1793_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin::<JSAny, Object, Smi, TaggedIndex, FeedbackVector>(
            builtin::DefineKeyedOwnIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            value,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_in_array_literal_ic(&self) {
        let array = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_823_VALUE.p() }),
        );
        let index = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_872_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1316_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_631_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_397_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1291_VALUE.p() }),
        );
        let mut p = self.make_store_ic_parameters(
            context,
            optional_3::from_value_2(array),
            index,
            value,
            optional_3::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        self.store_in_array_literal_ic(p.p());
    }

    pub unsafe fn generate_store_in_array_literal_ic_baseline(&self) {
        let array = self.parameter::<JSAny>(
            StoreBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1308_VALUE.p() }),
        );
        let index = self.parameter::<Object>(
            StoreBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1859_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_621_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_5_args::<JSAny, Object, Object, TaggedIndex, FeedbackVector>(
            builtin::StoreInArrayLiteralIC,
            TNode::from_t_node_context(context),
            array,
            index,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_clone_object_ic_slow(&self) {
        let source = self.parameter::<Object>(
            CloneObjectWithVectorDescriptorParameterIndices::Source as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1920_VALUE.p() }),
        );
        let flags = self.parameter_2::<Smi>(
            CloneObjectWithVectorDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_996_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CloneObjectWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1849_VALUE.p() }),
        );
        // The CloneObjectIC_Slow implementation uses the same call interface as
        // CloneObjectIC, so that it can be tail called from it. However, the feedback
        // slot and vector are not used.

        // First try a fast case where we copy the properties with a CSA loop.
        rt::object!(
            try_fast_case =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // For SMIs and non JSObjects we use 0 in object properties.
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            number_of_properties = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(source))),
            try_fast_case,
            GotoHint::None,
        );
        let source_map = self.load_map(cast!(self, source, Object, HeapObject));
        // We still want to stay in the semi-fast case for oddballs, strings,
        // proxies and such. Therefore we continue here, but using 0 in object
        // properties.
        self.goto_if_not(TNode::from_t_node(self.is_js_object_map(source_map)), try_fast_case, GotoHint::None);
        // At this point we don't know yet if for_each_enumerable_own_property can
        // handle the source object. In case it is a dictionary mode object or has
        // non simple properties the latter will bail to `runtime_copy`. For code
        // compactness we don't check it here, assuming that the number of in-object
        // properties is set to 0 (or a reasonable value).
        number_of_properties.assign(self.map_used_in_object_properties(source_map));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(number_of_properties.value()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(JSObject::MAP_CACHE_SIZE as isize)),
            )),
            call_runtime,
            GotoHint::None,
        );
        self.goto(try_fast_case);
        self.bind(try_fast_case);
        let native_context = self.load_native_context(context);
        let initial_map = self.load_cached_map(native_context, number_of_properties.value(), call_runtime);
        let result = self.allocate_js_object_from_map(
            initial_map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        // Handle the case where the object literal overrides the prototype.
        {
            rt::object!(
                did_set_proto_if_needed =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let is_null_proto = self.smi_not_equal(
                self.smi_and(flags, self.smi_constant(ObjectLiteral::HAS_NULL_PROTOTYPE)),
                self.smi_constant_smi(Smi::zero()),
            );
            self.goto_if_not(TNode::from_t_node(is_null_proto), did_set_proto_if_needed, GotoHint::None);
            self.call_runtime_null(
                FunctionId::InternalSetPrototype,
                TNode::from_t_node_context(context),
                result,
                self.null_constant(),
            );
            self.goto(did_set_proto_if_needed);
            self.bind(did_set_proto_if_needed);
        }
        // Early return for when we know there are no properties.
        self.return_if(self.tagged_is_smi(TNode::from_t_node_object(source)), TNode::from_t_node_js_object(result));
        self.return_if(self.is_null_or_undefined(source), TNode::from_t_node_js_object(result));
        rt::object!(
            runtime_copy =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let source_map = self.load_map(cast!(self, source, Object, HeapObject));
        self.goto_if_not(TNode::from_t_node(self.is_js_object_map(source_map)), runtime_copy, GotoHint::None);
        // Takes care of objects with elements.
        self.goto_if_not(
            TNode::from_t_node(self.is_empty_fixed_array(
                TNode::from_t_node_fixed_array_base(self.load_elements(cast!(self, source, Object, JSObject))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_893_VALUE.p() }),
            )),
            runtime_copy,
            GotoHint::None,
        );
        // TODO(olivf, chrome:1204540) This can still be several times slower than the
        // Babel translation. TF uses fast_get_own_values_or_entries -- should we do sth
        // similar here?
        {
            rt::temp!(t, function_35);
            self.for_each_enumerable_own_property(
                context,
                source_map,
                cast!(self, source, Object, JSObject),
                PropertiesEnumerationMode::PropertyAdditionOrder,
                {
                    t.p().construct(GenerateCloneObjectICSlowClosure { this_: self.p(), context, result });
                    t.live()
                },
                runtime_copy,
            );
        }
        self.return_(TNode::from_t_node_js_object(result));
        // This is the fall-back case for the above fastcase, where we allocated an
        // object, but failed to copy the properties in CSA.
        self.bind(runtime_copy);
        self.call_runtime_object_t_node::<Object, JSObject>(
            FunctionId::CopyDataProperties,
            TNode::from_t_node_context(context),
            result,
            source,
        );
        self.return_(TNode::from_t_node_js_object(result));
        // Final fallback is to call into the runtime version.
        self.bind(call_runtime);
        self.return_(self.call_runtime_t_node_object::<Smi>(
            FunctionId::CloneObjectIC_Slow,
            TNode::from_t_node_context(context),
            source,
            flags,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCloneObjectICSlowClosure {
    pub this_: Ptr<AccessorAssembler>,
    pub context: TNode<Context>,
    pub result: TNode<JSObject>,
}

impl GenerateCloneObjectICSlowClosure {
    #[inline]
    pub unsafe fn call(&self, key: TNode<Name>, value: Ptr<function_3<TNode<Object>>>) {
        self.this_.create_data_property(self.context, self.result, TNode::from_t_node_name(key), value.call());
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_clone_object_ic_baseline(&self) {
        let source = self.parameter::<Object>(
            CloneObjectBaselineDescriptorParameterIndices::Source as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_836_VALUE.p() }),
        );
        let flags = self.parameter_2::<Smi>(
            CloneObjectBaselineDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            CloneObjectBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_263_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_4_args::<Object, Smi, TaggedIndex, FeedbackVector>(
            builtin::CloneObjectIC,
            TNode::from_t_node_context(context),
            source,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_clone_object_ic(&self) {
        let mut source = self.parameter::<JSAny>(
            CloneObjectWithVectorDescriptorParameterIndices::Source as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2037_VALUE.p() }),
        );
        let flags = self.parameter_2::<Smi>(
            CloneObjectWithVectorDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2001_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            CloneObjectWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1267_VALUE.p() }),
        );
        let maybe_vector = self.parameter::<HeapObject>(
            CloneObjectWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_943_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CloneObjectWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_498_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            result_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_result_map = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                result_map.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_empty_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_polymorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            try_megamorphic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut source_map = TNode::<Map>::new();
        let mut t = self.sanitize_receiver_and_load_receiver_map(TNode::from_t_node_js_any(source));
        Ptr::to(&mut tie_with_2_args(source.p(), source_map.p())).assign_move::<TNode<Map>, _>(t.p());
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(source_map)), miss, GotoHint::None);
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(maybe_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1725_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let weak_source_map = TNode::<HeapObjectReference>::from_t_node_heap_object_weak(
            self.make_weak(TNode::from_t_node_map(source_map)),
        );
        // Decide if monomorphic or polymorphic, then dispatch based on the handler.
        let feedback: TNode<HeapObjectReference>;
        {
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            feedback = self.try_monomorphic_case(
                slot,
                cast!(self, maybe_vector, HeapObject, FeedbackVector),
                weak_source_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            self.bind(try_polymorphic);
            let strong_feedback = self.get_heap_object_if_strong_heap_object_reference(feedback, miss);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"CloneObjectIC_try_polymorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_56_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.is_weak_fixed_array_map(
                    TNode::from_t_node_map(self.load_map(strong_feedback)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1937_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            self.handle_polymorphic_case(
                weak_source_map,
                cast!(self, strong_feedback, HeapObject, WeakFixedArray),
                if_handler,
                var_handler,
                miss,
            );
            self.bind(try_megamorphic);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"CloneObjectIC_try_megamorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1105_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(strong_feedback),
                    TNode::from_t_node_symbol_read_only(self.megamorphic_symbol_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_295_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            self.goto(slow);
            self.bind(if_handler);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"CloneObjectIC_if_handler".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1119_VALUE.p() }),
            ));
            // When the result of cloning the object is an empty object literal we store
            // a Smi into the feedback.
            self.goto_if(TNode::from_t_node(self.tagged_is_smi(var_handler.value())), if_empty_object, GotoHint::None);
            // Handlers for the CloneObjectIC stub are weak references to the Map of
            // a result object.
            result_map.assign(cast!(
                self,
                self.get_heap_object_assume_weak_with_if_cleared(var_handler.value(), miss),
                HeapObject,
                Map
            ));
            self.goto_if(TNode::from_t_node(self.is_deprecated_map(result_map.value())), miss, GotoHint::None);
            self.goto(if_result_map);
        }
        // Cloning with a concrete result_map.
        self.bind(if_result_map);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"CloneObjectIC_if_result_map".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_779_VALUE.p() }),
        ));
        // target_is_new
        let object = self.fast_clone_js_object_2(
            cast!(self, source, JSAny, HeapObject),
            source_map,
            result_map.value(),
            move |map: TNode<Map>, properties: TNode<HeapObject>, elements: TNode<FixedArray>| {
                self.unchecked_cast_t_node::<JSObject, JSObject>(self.allocate_js_object_from_map(
                    map,
                    optional_3::from_value_2(properties),
                    optional_3::from_value_2(elements),
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    SlackTrackingMode::DontInitializeInObjectProperties,
                ))
            },
            true,
        );
        self.return_(object);
        // Case for when the result is the empty object literal. Can't be shared with
        // the above since we must initialize the in-object properties.
        self.bind(if_empty_object);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"CloneObjectIC_if_empty_object".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_285_VALUE.p() }),
        ));
        let native_context = self.load_native_context(context);
        let initial_map = self.load_object_function_initial_map(native_context);
        let object = self.unchecked_cast_t_node::<JSObject, JSObject>(self.allocate_js_object_from_map(
            initial_map,
            optional_3::new(),
            optional_3::new(),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        ));
        self.return_(TNode::from_t_node_js_object(object));
        self.bind(slow);
        self.tail_call_builtin_with_4_args::<JSAny, Smi, TaggedIndex, HeapObject>(
            builtin::CloneObjectIC_Slow,
            TNode::from_t_node_context(context),
            source,
            flags,
            slot,
            maybe_vector,
        );
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"CloneObjectIC_miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1001_VALUE.p() }),
        ));
        let map_or_result = cast!(
            self,
            self.call_runtime_with_4_args_2::<Object, JSAny, Smi, TaggedIndex, HeapObject>(
                FunctionId::CloneObjectIC_Miss,
                TNode::from_t_node_context(context),
                source,
                flags,
                slot,
                maybe_vector
            ),
            Object,
            HeapObject
        );
        rt::object!(
            restart = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.is_map(map_or_result)), restart, GotoHint::None);
        self.return_(TNode::from_t_node_heap_object(map_or_result));
        self.bind(restart);
        result_map.assign(cast!(self, map_or_result, HeapObject, Map));
        self.goto(if_result_map);
    }

    pub unsafe fn generate_keyed_has_ic(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedHasICWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1100_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedHasICWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_987_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedHasICWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_111_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            KeyedHasICWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_774_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            KeyedHasICWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_830_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.keyed_load_ic(p.p(), LoadAccessMode::Has);
    }

    pub unsafe fn generate_keyed_has_ic_baseline(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedHasICBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_575_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedHasICBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1408_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedHasICBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_790_VALUE.p() }),
        );
        let vector = self.load_feedback_vector_from_baseline();
        let context = self.load_context_from_baseline();
        self.tail_call_builtin_with_4_args::<JSAny, Object, TaggedIndex, FeedbackVector>(
            builtin::KeyedHasIC,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_has_ic_megamorphic(&self) {
        let receiver = self.parameter::<JSAny>(
            KeyedHasICWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1335_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            KeyedHasICWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_917_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            KeyedHasICWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1766_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            KeyedHasICWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1382_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            KeyedHasICWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1781_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.p().cast()));
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_handler.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(receiver))),
            generic,
            GotoHint::None,
        );
        let receiver_map = self.load_map(cast!(self, receiver, JSAny, HeapObject));
        self.goto_if_not(TNode::from_t_node(self.is_js_receiver_map(receiver_map)), generic, GotoHint::None);
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(name))), generic, GotoHint::None);
        let key = cast!(self, name, Object, HeapObject);
        self.goto_if_not(TNode::from_t_node(self.is_unique_name_no_index(key)), generic, GotoHint::None);
        // The stub cache is keyed by (JSReceiver map, unique non-index name).
        let unique_name = cast!(self, key, HeapObject, Name);
        self.try_probe_stub_cache(
            self.isolate().has_stub_cache(),
            receiver,
            receiver_map,
            unique_name,
            if_handler,
            var_handler,
            miss,
        );
        self.bind(if_handler);
        {
            let mut p = LoadICParameters::with_context(
                context,
                receiver,
                TNode::from_t_node_name(unique_name),
                slot,
                vector,
                receiver,
                receiver_map,
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT),
            );
            rt::object!(lazy_p = LazyLoadICParameters::construct(p.p()));
            self.handle_load_ic_handler_case(
                lazy_p,
                var_handler.value(),
                miss,
                direct_exit.p(),
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Has,
            );
        }
        self.bind(miss);
        // Without a feedback vector the miss handler won't fill the cache, so
        // don't pay for the runtime call.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_909_VALUE.p() }),
            )),
            generic,
            GotoHint::None,
        );
        self.tail_call_runtime_with_4_args_2::<JSAny, Name, TaggedIndex, HeapObject>(
            FunctionId::KeyedHasIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            unique_name,
            slot,
            vector,
        );
        self.bind(generic);
        self.return_(TNode::from_t_node_boolean(self.has_property(
            context,
            receiver,
            name,
            HasPropertyLookupMode::HasProperty,
        )));
    }

    pub unsafe fn generate_keyed_has_ic_polymorphic_name(&self) {
        let receiver = self.parameter::<JSAny>(
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_963_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_54_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1458_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2028_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1593_VALUE.p() }),
        );
        let mut p = self.make_load_ic_parameters(
            context,
            receiver,
            name,
            slot,
            vector,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.keyed_load_ic_polymorphic_name(p.p(), LoadAccessMode::Has);
    }

    pub unsafe fn branch_if_prototypes_have_no_elements(
        &self,
        receiver_map: TNode<Map>,
        definitely_no_elements: Ptr<CodeAssemblerLabel>,
        possibly_elements: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_map = TypedCodeAssemblerVariable::<Map>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAP as u8 },
            >(receiver_map, self.base_code_assembler.p())
        );
        rt::object!(
            loop_body = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_map.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let empty_fixed_array = TNode::from_t_node_read_only(self.empty_fixed_array_constant());
        let empty_slow_element_dictionary = TNode::from_t_node_read_only(self.empty_slow_element_dictionary_constant());
        self.goto(loop_body);
        self.bind(loop_body);
        let map = var_map.value();
        let prototype = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(map));
        self.goto_if(
            TNode::from_t_node(self.is_null(
                TNode::from_t_node_heap_object(prototype),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_720_VALUE.p() }),
            )),
            definitely_no_elements,
            GotoHint::None,
        );
        let prototype_map = self.load_map(prototype);
        let prototype_instance_type = self.load_map_instance_type(prototype_map);
        // Pessimistically assume elements if a Proxy, Special API Object,
        // or JSPrimitiveWrapper wrapper is found on the prototype chain. After this
        // instance type check, it's not necessary to check for interceptors or
        // access checks.
        rt::object!(
            if_custom = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_notcustom =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_custom_elements_receiver_instance_type(TNode::from_t_node_uint16_t(prototype_instance_type)),
            ),
            if_custom,
            if_notcustom,
            BranchHint::None,
        );
        self.bind(if_custom);
        // For string JSPrimitiveWrapper wrappers we still support the checks as
        // long as they wrap the empty string.
        self.goto_if_not(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(prototype_instance_type),
                instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
            )),
            possibly_elements,
            GotoHint::None,
        );
        let prototype_value =
            self.load_js_primitive_wrapper_value(cast!(self, prototype, HeapObject, JSPrimitiveWrapper));
        self.branch_integral_t(
            TNode::from_t_node(self.is_empty_string(
                prototype_value,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1976_VALUE.p() }),
            )),
            if_notcustom,
            possibly_elements,
            BranchHint::None,
        );
        self.bind(if_notcustom);
        let prototype_elements = self.load_elements(cast!(self, prototype, HeapObject, JSObject));
        var_map.assign(prototype_map);
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_fixed_array_base(prototype_elements),
                TNode::from_t_node_fixed_array(empty_fixed_array),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_352_VALUE.p() }),
            )),
            loop_body,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_fixed_array_base(prototype_elements),
                TNode::from_t_node_number_dictionary(empty_slow_element_dictionary),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_24_VALUE.p() }),
            )),
            loop_body,
            possibly_elements,
            BranchHint::None,
        );
    }
}
