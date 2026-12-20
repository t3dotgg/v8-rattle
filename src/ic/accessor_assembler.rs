// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/accessor-assembler.cc, src/ic/accessor-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::experimental::redline::fast::scope;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{
    HEAP_OBJECT_TAG, Internals, SMI_SHIFT_SIZE, SMI_TAG_MASK, SMI_TAG_SIZE, smi_values_are31_bits,
};
use crate::include::v8_local_handle::New;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_2, function_88, function_92, function_93, function_95};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, eq_x_2, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{TupleMapTNodeRef, tie};
use crate::lib::utility::make_pair;
use crate::opaque::DestroySourceTag;
use crate::src::ast::ast::ObjectLiteral;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_17,
    BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_9,
    BitFieldBool0U32, BitFieldBool16, BitFieldBool17, BitFieldBool18, BitFieldBool20, BitFieldBool21, BitFieldBool24,
    BitFieldBool30, BitFieldBool3U8, BitFieldBool4U32, BitFieldBool5U32, BitFieldBool6U32, BitFieldBool7U32,
    BitFieldBool8U32, BitFieldElementsKind9, BitFieldI32_0_10, BitFieldI32_10_10, BitFieldI32_10_20,
    BitFieldLoadHandlerKind, BitFieldPropertyCellType, BitFieldPropertyConstness1, BitFieldPropertyKind,
    BitFieldPropertyLocation, BitFieldRepresentationKind, BitFieldStoreHandlerKind, BitFieldU16_19, BitFieldU32_0_12,
    BitFieldU32_12, BitFieldU32_19, BitFieldU32_20, BitFieldU32_6_10, BitFieldU32_6_11, BitFieldU32_6_25,
    BitFieldU32_6_3, BitFieldU32_7_23,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_eq, check_ge, check_lt};
use crate::src::base::macros::arraysize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_internal_gen::Call_2;
use crate::src::builtins::copies::lib::optional::ne;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1003_VALUE, SOURCE_LOCATION_IMPL_1005_VALUE, SOURCE_LOCATION_IMPL_1010_VALUE,
    SOURCE_LOCATION_IMPL_1012_VALUE, SOURCE_LOCATION_IMPL_1015_VALUE, SOURCE_LOCATION_IMPL_1016_VALUE,
    SOURCE_LOCATION_IMPL_1018_VALUE, SOURCE_LOCATION_IMPL_1021_VALUE, SOURCE_LOCATION_IMPL_1022_VALUE,
    SOURCE_LOCATION_IMPL_1028_VALUE, SOURCE_LOCATION_IMPL_1034_VALUE, SOURCE_LOCATION_IMPL_1038_VALUE,
    SOURCE_LOCATION_IMPL_1040_VALUE, SOURCE_LOCATION_IMPL_1042_VALUE, SOURCE_LOCATION_IMPL_1043_VALUE,
    SOURCE_LOCATION_IMPL_1045_VALUE, SOURCE_LOCATION_IMPL_1048_VALUE, SOURCE_LOCATION_IMPL_1049_VALUE,
    SOURCE_LOCATION_IMPL_105_VALUE, SOURCE_LOCATION_IMPL_1061_VALUE, SOURCE_LOCATION_IMPL_1074_VALUE,
    SOURCE_LOCATION_IMPL_1076_VALUE, SOURCE_LOCATION_IMPL_1087_VALUE, SOURCE_LOCATION_IMPL_109_VALUE,
    SOURCE_LOCATION_IMPL_1107_VALUE, SOURCE_LOCATION_IMPL_1109_VALUE, SOURCE_LOCATION_IMPL_1114_VALUE,
    SOURCE_LOCATION_IMPL_111_VALUE, SOURCE_LOCATION_IMPL_1121_VALUE, SOURCE_LOCATION_IMPL_1125_VALUE,
    SOURCE_LOCATION_IMPL_1127_VALUE, SOURCE_LOCATION_IMPL_1136_VALUE, SOURCE_LOCATION_IMPL_1137_VALUE,
    SOURCE_LOCATION_IMPL_1142_VALUE, SOURCE_LOCATION_IMPL_1143_VALUE, SOURCE_LOCATION_IMPL_1146_VALUE,
    SOURCE_LOCATION_IMPL_1152_VALUE, SOURCE_LOCATION_IMPL_1156_VALUE, SOURCE_LOCATION_IMPL_1160_VALUE,
    SOURCE_LOCATION_IMPL_1161_VALUE, SOURCE_LOCATION_IMPL_1179_VALUE, SOURCE_LOCATION_IMPL_1181_VALUE,
    SOURCE_LOCATION_IMPL_1187_VALUE, SOURCE_LOCATION_IMPL_1188_VALUE, SOURCE_LOCATION_IMPL_118_VALUE,
    SOURCE_LOCATION_IMPL_1193_VALUE, SOURCE_LOCATION_IMPL_1197_VALUE, SOURCE_LOCATION_IMPL_1201_VALUE,
    SOURCE_LOCATION_IMPL_1202_VALUE, SOURCE_LOCATION_IMPL_1205_VALUE, SOURCE_LOCATION_IMPL_1208_VALUE,
    SOURCE_LOCATION_IMPL_1212_VALUE, SOURCE_LOCATION_IMPL_1214_VALUE, SOURCE_LOCATION_IMPL_1217_VALUE,
    SOURCE_LOCATION_IMPL_1221_VALUE, SOURCE_LOCATION_IMPL_1223_VALUE, SOURCE_LOCATION_IMPL_1227_VALUE,
    SOURCE_LOCATION_IMPL_1229_VALUE, SOURCE_LOCATION_IMPL_1233_VALUE, SOURCE_LOCATION_IMPL_1237_VALUE,
    SOURCE_LOCATION_IMPL_1239_VALUE, SOURCE_LOCATION_IMPL_1248_VALUE, SOURCE_LOCATION_IMPL_1252_VALUE,
    SOURCE_LOCATION_IMPL_1255_VALUE, SOURCE_LOCATION_IMPL_1259_VALUE, SOURCE_LOCATION_IMPL_1260_VALUE,
    SOURCE_LOCATION_IMPL_1262_VALUE, SOURCE_LOCATION_IMPL_1268_VALUE, SOURCE_LOCATION_IMPL_1270_VALUE,
    SOURCE_LOCATION_IMPL_1271_VALUE, SOURCE_LOCATION_IMPL_1279_VALUE, SOURCE_LOCATION_IMPL_1282_VALUE,
    SOURCE_LOCATION_IMPL_1288_VALUE, SOURCE_LOCATION_IMPL_1290_VALUE, SOURCE_LOCATION_IMPL_1294_VALUE,
    SOURCE_LOCATION_IMPL_1302_VALUE, SOURCE_LOCATION_IMPL_1303_VALUE, SOURCE_LOCATION_IMPL_1305_VALUE,
    SOURCE_LOCATION_IMPL_1314_VALUE, SOURCE_LOCATION_IMPL_131_VALUE, SOURCE_LOCATION_IMPL_132_VALUE,
    SOURCE_LOCATION_IMPL_1330_VALUE, SOURCE_LOCATION_IMPL_1331_VALUE, SOURCE_LOCATION_IMPL_133_VALUE,
    SOURCE_LOCATION_IMPL_1348_VALUE, SOURCE_LOCATION_IMPL_1358_VALUE, SOURCE_LOCATION_IMPL_1359_VALUE,
    SOURCE_LOCATION_IMPL_135_VALUE, SOURCE_LOCATION_IMPL_1361_VALUE, SOURCE_LOCATION_IMPL_1375_VALUE,
    SOURCE_LOCATION_IMPL_1385_VALUE, SOURCE_LOCATION_IMPL_1386_VALUE, SOURCE_LOCATION_IMPL_1388_VALUE,
    SOURCE_LOCATION_IMPL_13_VALUE, SOURCE_LOCATION_IMPL_1407_VALUE, SOURCE_LOCATION_IMPL_140_VALUE,
    SOURCE_LOCATION_IMPL_1411_VALUE, SOURCE_LOCATION_IMPL_1416_VALUE, SOURCE_LOCATION_IMPL_1417_VALUE,
    SOURCE_LOCATION_IMPL_1419_VALUE, SOURCE_LOCATION_IMPL_1421_VALUE, SOURCE_LOCATION_IMPL_1423_VALUE,
    SOURCE_LOCATION_IMPL_1429_VALUE, SOURCE_LOCATION_IMPL_1430_VALUE, SOURCE_LOCATION_IMPL_1431_VALUE,
    SOURCE_LOCATION_IMPL_1433_VALUE, SOURCE_LOCATION_IMPL_143_VALUE, SOURCE_LOCATION_IMPL_1447_VALUE,
    SOURCE_LOCATION_IMPL_1457_VALUE, SOURCE_LOCATION_IMPL_145_VALUE, SOURCE_LOCATION_IMPL_1474_VALUE,
    SOURCE_LOCATION_IMPL_1475_VALUE, SOURCE_LOCATION_IMPL_1491_VALUE, SOURCE_LOCATION_IMPL_1492_VALUE,
    SOURCE_LOCATION_IMPL_14_VALUE, SOURCE_LOCATION_IMPL_1502_VALUE, SOURCE_LOCATION_IMPL_1505_VALUE,
    SOURCE_LOCATION_IMPL_1515_VALUE, SOURCE_LOCATION_IMPL_1517_VALUE, SOURCE_LOCATION_IMPL_1521_VALUE,
    SOURCE_LOCATION_IMPL_1523_VALUE, SOURCE_LOCATION_IMPL_1527_VALUE, SOURCE_LOCATION_IMPL_1528_VALUE,
    SOURCE_LOCATION_IMPL_1530_VALUE, SOURCE_LOCATION_IMPL_1532_VALUE, SOURCE_LOCATION_IMPL_1534_VALUE,
    SOURCE_LOCATION_IMPL_1539_VALUE, SOURCE_LOCATION_IMPL_1540_VALUE, SOURCE_LOCATION_IMPL_1544_VALUE,
    SOURCE_LOCATION_IMPL_1548_VALUE, SOURCE_LOCATION_IMPL_1551_VALUE, SOURCE_LOCATION_IMPL_1559_VALUE,
    SOURCE_LOCATION_IMPL_155_VALUE, SOURCE_LOCATION_IMPL_1560_VALUE, SOURCE_LOCATION_IMPL_1562_VALUE,
    SOURCE_LOCATION_IMPL_1566_VALUE, SOURCE_LOCATION_IMPL_1569_VALUE, SOURCE_LOCATION_IMPL_156_VALUE,
    SOURCE_LOCATION_IMPL_1570_VALUE, SOURCE_LOCATION_IMPL_1571_VALUE, SOURCE_LOCATION_IMPL_1572_VALUE,
    SOURCE_LOCATION_IMPL_1577_VALUE, SOURCE_LOCATION_IMPL_1580_VALUE, SOURCE_LOCATION_IMPL_1586_VALUE,
    SOURCE_LOCATION_IMPL_1587_VALUE, SOURCE_LOCATION_IMPL_1591_VALUE, SOURCE_LOCATION_IMPL_1596_VALUE,
    SOURCE_LOCATION_IMPL_1597_VALUE, SOURCE_LOCATION_IMPL_1599_VALUE, SOURCE_LOCATION_IMPL_1602_VALUE,
    SOURCE_LOCATION_IMPL_1606_VALUE, SOURCE_LOCATION_IMPL_1615_VALUE, SOURCE_LOCATION_IMPL_1625_VALUE,
    SOURCE_LOCATION_IMPL_1629_VALUE, SOURCE_LOCATION_IMPL_162_VALUE, SOURCE_LOCATION_IMPL_1632_VALUE,
    SOURCE_LOCATION_IMPL_1635_VALUE, SOURCE_LOCATION_IMPL_1643_VALUE, SOURCE_LOCATION_IMPL_1645_VALUE,
    SOURCE_LOCATION_IMPL_1650_VALUE, SOURCE_LOCATION_IMPL_1651_VALUE, SOURCE_LOCATION_IMPL_165_VALUE,
    SOURCE_LOCATION_IMPL_1661_VALUE, SOURCE_LOCATION_IMPL_1669_VALUE, SOURCE_LOCATION_IMPL_166_VALUE,
    SOURCE_LOCATION_IMPL_1673_VALUE, SOURCE_LOCATION_IMPL_167_VALUE, SOURCE_LOCATION_IMPL_1681_VALUE,
    SOURCE_LOCATION_IMPL_1686_VALUE, SOURCE_LOCATION_IMPL_1687_VALUE, SOURCE_LOCATION_IMPL_1689_VALUE,
    SOURCE_LOCATION_IMPL_1712_VALUE, SOURCE_LOCATION_IMPL_1721_VALUE, SOURCE_LOCATION_IMPL_1722_VALUE,
    SOURCE_LOCATION_IMPL_1723_VALUE, SOURCE_LOCATION_IMPL_1724_VALUE, SOURCE_LOCATION_IMPL_1726_VALUE,
    SOURCE_LOCATION_IMPL_1729_VALUE, SOURCE_LOCATION_IMPL_1743_VALUE, SOURCE_LOCATION_IMPL_1753_VALUE,
    SOURCE_LOCATION_IMPL_1755_VALUE, SOURCE_LOCATION_IMPL_1759_VALUE, SOURCE_LOCATION_IMPL_1766_VALUE,
    SOURCE_LOCATION_IMPL_1772_VALUE, SOURCE_LOCATION_IMPL_1778_VALUE, SOURCE_LOCATION_IMPL_1779_VALUE,
    SOURCE_LOCATION_IMPL_1791_VALUE, SOURCE_LOCATION_IMPL_1793_VALUE, SOURCE_LOCATION_IMPL_1794_VALUE,
    SOURCE_LOCATION_IMPL_179_VALUE, SOURCE_LOCATION_IMPL_1801_VALUE, SOURCE_LOCATION_IMPL_1804_VALUE,
    SOURCE_LOCATION_IMPL_1806_VALUE, SOURCE_LOCATION_IMPL_1811_VALUE, SOURCE_LOCATION_IMPL_1819_VALUE,
    SOURCE_LOCATION_IMPL_1823_VALUE, SOURCE_LOCATION_IMPL_1825_VALUE, SOURCE_LOCATION_IMPL_1827_VALUE,
    SOURCE_LOCATION_IMPL_1830_VALUE, SOURCE_LOCATION_IMPL_1840_VALUE, SOURCE_LOCATION_IMPL_1844_VALUE,
    SOURCE_LOCATION_IMPL_1848_VALUE, SOURCE_LOCATION_IMPL_184_VALUE, SOURCE_LOCATION_IMPL_185_VALUE,
    SOURCE_LOCATION_IMPL_1860_VALUE, SOURCE_LOCATION_IMPL_1861_VALUE, SOURCE_LOCATION_IMPL_1865_VALUE,
    SOURCE_LOCATION_IMPL_1866_VALUE, SOURCE_LOCATION_IMPL_1868_VALUE, SOURCE_LOCATION_IMPL_186_VALUE,
    SOURCE_LOCATION_IMPL_1873_VALUE, SOURCE_LOCATION_IMPL_1875_VALUE, SOURCE_LOCATION_IMPL_187_VALUE,
    SOURCE_LOCATION_IMPL_1882_VALUE, SOURCE_LOCATION_IMPL_1883_VALUE, SOURCE_LOCATION_IMPL_1885_VALUE,
    SOURCE_LOCATION_IMPL_1886_VALUE, SOURCE_LOCATION_IMPL_188_VALUE, SOURCE_LOCATION_IMPL_1895_VALUE,
    SOURCE_LOCATION_IMPL_1897_VALUE, SOURCE_LOCATION_IMPL_1901_VALUE, SOURCE_LOCATION_IMPL_1903_VALUE,
    SOURCE_LOCATION_IMPL_192_VALUE, SOURCE_LOCATION_IMPL_1930_VALUE, SOURCE_LOCATION_IMPL_1935_VALUE,
    SOURCE_LOCATION_IMPL_1937_VALUE, SOURCE_LOCATION_IMPL_1938_VALUE, SOURCE_LOCATION_IMPL_1942_VALUE,
    SOURCE_LOCATION_IMPL_1943_VALUE, SOURCE_LOCATION_IMPL_1945_VALUE, SOURCE_LOCATION_IMPL_1957_VALUE,
    SOURCE_LOCATION_IMPL_1968_VALUE, SOURCE_LOCATION_IMPL_1969_VALUE, SOURCE_LOCATION_IMPL_1976_VALUE,
    SOURCE_LOCATION_IMPL_1980_VALUE, SOURCE_LOCATION_IMPL_1982_VALUE, SOURCE_LOCATION_IMPL_1988_VALUE,
    SOURCE_LOCATION_IMPL_1991_VALUE, SOURCE_LOCATION_IMPL_1994_VALUE, SOURCE_LOCATION_IMPL_2004_VALUE,
    SOURCE_LOCATION_IMPL_2005_VALUE, SOURCE_LOCATION_IMPL_2007_VALUE, SOURCE_LOCATION_IMPL_2024_VALUE,
    SOURCE_LOCATION_IMPL_2025_VALUE, SOURCE_LOCATION_IMPL_2026_VALUE, SOURCE_LOCATION_IMPL_2027_VALUE,
    SOURCE_LOCATION_IMPL_2030_VALUE, SOURCE_LOCATION_IMPL_2035_VALUE, SOURCE_LOCATION_IMPL_2037_VALUE,
    SOURCE_LOCATION_IMPL_2039_VALUE, SOURCE_LOCATION_IMPL_211_VALUE, SOURCE_LOCATION_IMPL_217_VALUE,
    SOURCE_LOCATION_IMPL_220_VALUE, SOURCE_LOCATION_IMPL_224_VALUE, SOURCE_LOCATION_IMPL_22_VALUE,
    SOURCE_LOCATION_IMPL_233_VALUE, SOURCE_LOCATION_IMPL_234_VALUE, SOURCE_LOCATION_IMPL_236_VALUE,
    SOURCE_LOCATION_IMPL_237_VALUE, SOURCE_LOCATION_IMPL_239_VALUE, SOURCE_LOCATION_IMPL_241_VALUE,
    SOURCE_LOCATION_IMPL_242_VALUE, SOURCE_LOCATION_IMPL_245_VALUE, SOURCE_LOCATION_IMPL_249_VALUE,
    SOURCE_LOCATION_IMPL_24_VALUE, SOURCE_LOCATION_IMPL_253_VALUE, SOURCE_LOCATION_IMPL_254_VALUE,
    SOURCE_LOCATION_IMPL_257_VALUE, SOURCE_LOCATION_IMPL_262_VALUE, SOURCE_LOCATION_IMPL_266_VALUE,
    SOURCE_LOCATION_IMPL_269_VALUE, SOURCE_LOCATION_IMPL_273_VALUE, SOURCE_LOCATION_IMPL_275_VALUE,
    SOURCE_LOCATION_IMPL_276_VALUE, SOURCE_LOCATION_IMPL_282_VALUE, SOURCE_LOCATION_IMPL_291_VALUE,
    SOURCE_LOCATION_IMPL_297_VALUE, SOURCE_LOCATION_IMPL_298_VALUE, SOURCE_LOCATION_IMPL_304_VALUE,
    SOURCE_LOCATION_IMPL_308_VALUE, SOURCE_LOCATION_IMPL_310_VALUE, SOURCE_LOCATION_IMPL_313_VALUE,
    SOURCE_LOCATION_IMPL_320_VALUE, SOURCE_LOCATION_IMPL_331_VALUE, SOURCE_LOCATION_IMPL_33_VALUE,
    SOURCE_LOCATION_IMPL_340_VALUE, SOURCE_LOCATION_IMPL_344_VALUE, SOURCE_LOCATION_IMPL_345_VALUE,
    SOURCE_LOCATION_IMPL_347_VALUE, SOURCE_LOCATION_IMPL_349_VALUE, SOURCE_LOCATION_IMPL_353_VALUE,
    SOURCE_LOCATION_IMPL_355_VALUE, SOURCE_LOCATION_IMPL_369_VALUE, SOURCE_LOCATION_IMPL_370_VALUE,
    SOURCE_LOCATION_IMPL_377_VALUE, SOURCE_LOCATION_IMPL_381_VALUE, SOURCE_LOCATION_IMPL_383_VALUE,
    SOURCE_LOCATION_IMPL_389_VALUE, SOURCE_LOCATION_IMPL_396_VALUE, SOURCE_LOCATION_IMPL_399_VALUE,
    SOURCE_LOCATION_IMPL_401_VALUE, SOURCE_LOCATION_IMPL_405_VALUE, SOURCE_LOCATION_IMPL_406_VALUE,
    SOURCE_LOCATION_IMPL_407_VALUE, SOURCE_LOCATION_IMPL_409_VALUE, SOURCE_LOCATION_IMPL_40_VALUE,
    SOURCE_LOCATION_IMPL_414_VALUE, SOURCE_LOCATION_IMPL_417_VALUE, SOURCE_LOCATION_IMPL_418_VALUE,
    SOURCE_LOCATION_IMPL_420_VALUE, SOURCE_LOCATION_IMPL_42_VALUE, SOURCE_LOCATION_IMPL_442_VALUE,
    SOURCE_LOCATION_IMPL_445_VALUE, SOURCE_LOCATION_IMPL_44_VALUE, SOURCE_LOCATION_IMPL_453_VALUE,
    SOURCE_LOCATION_IMPL_456_VALUE, SOURCE_LOCATION_IMPL_460_VALUE, SOURCE_LOCATION_IMPL_463_VALUE,
    SOURCE_LOCATION_IMPL_465_VALUE, SOURCE_LOCATION_IMPL_471_VALUE, SOURCE_LOCATION_IMPL_474_VALUE,
    SOURCE_LOCATION_IMPL_477_VALUE, SOURCE_LOCATION_IMPL_478_VALUE, SOURCE_LOCATION_IMPL_485_VALUE,
    SOURCE_LOCATION_IMPL_486_VALUE, SOURCE_LOCATION_IMPL_48_VALUE, SOURCE_LOCATION_IMPL_490_VALUE,
    SOURCE_LOCATION_IMPL_491_VALUE, SOURCE_LOCATION_IMPL_493_VALUE, SOURCE_LOCATION_IMPL_494_VALUE,
    SOURCE_LOCATION_IMPL_497_VALUE, SOURCE_LOCATION_IMPL_502_VALUE, SOURCE_LOCATION_IMPL_50_VALUE,
    SOURCE_LOCATION_IMPL_510_VALUE, SOURCE_LOCATION_IMPL_519_VALUE, SOURCE_LOCATION_IMPL_522_VALUE,
    SOURCE_LOCATION_IMPL_523_VALUE, SOURCE_LOCATION_IMPL_526_VALUE, SOURCE_LOCATION_IMPL_52_VALUE,
    SOURCE_LOCATION_IMPL_538_VALUE, SOURCE_LOCATION_IMPL_542_VALUE, SOURCE_LOCATION_IMPL_549_VALUE,
    SOURCE_LOCATION_IMPL_560_VALUE, SOURCE_LOCATION_IMPL_562_VALUE, SOURCE_LOCATION_IMPL_564_VALUE,
    SOURCE_LOCATION_IMPL_569_VALUE, SOURCE_LOCATION_IMPL_570_VALUE, SOURCE_LOCATION_IMPL_580_VALUE,
    SOURCE_LOCATION_IMPL_58_VALUE, SOURCE_LOCATION_IMPL_59_VALUE, SOURCE_LOCATION_IMPL_5_VALUE,
    SOURCE_LOCATION_IMPL_602_VALUE, SOURCE_LOCATION_IMPL_605_VALUE, SOURCE_LOCATION_IMPL_606_VALUE,
    SOURCE_LOCATION_IMPL_614_VALUE, SOURCE_LOCATION_IMPL_615_VALUE, SOURCE_LOCATION_IMPL_616_VALUE,
    SOURCE_LOCATION_IMPL_617_VALUE, SOURCE_LOCATION_IMPL_621_VALUE, SOURCE_LOCATION_IMPL_622_VALUE,
    SOURCE_LOCATION_IMPL_623_VALUE, SOURCE_LOCATION_IMPL_628_VALUE, SOURCE_LOCATION_IMPL_632_VALUE,
    SOURCE_LOCATION_IMPL_637_VALUE, SOURCE_LOCATION_IMPL_642_VALUE, SOURCE_LOCATION_IMPL_646_VALUE,
    SOURCE_LOCATION_IMPL_649_VALUE, SOURCE_LOCATION_IMPL_650_VALUE, SOURCE_LOCATION_IMPL_654_VALUE,
    SOURCE_LOCATION_IMPL_656_VALUE, SOURCE_LOCATION_IMPL_659_VALUE, SOURCE_LOCATION_IMPL_65_VALUE,
    SOURCE_LOCATION_IMPL_661_VALUE, SOURCE_LOCATION_IMPL_665_VALUE, SOURCE_LOCATION_IMPL_666_VALUE,
    SOURCE_LOCATION_IMPL_667_VALUE, SOURCE_LOCATION_IMPL_668_VALUE, SOURCE_LOCATION_IMPL_66_VALUE,
    SOURCE_LOCATION_IMPL_671_VALUE, SOURCE_LOCATION_IMPL_675_VALUE, SOURCE_LOCATION_IMPL_677_VALUE,
    SOURCE_LOCATION_IMPL_691_VALUE, SOURCE_LOCATION_IMPL_695_VALUE, SOURCE_LOCATION_IMPL_708_VALUE,
    SOURCE_LOCATION_IMPL_715_VALUE, SOURCE_LOCATION_IMPL_717_VALUE, SOURCE_LOCATION_IMPL_721_VALUE,
    SOURCE_LOCATION_IMPL_724_VALUE, SOURCE_LOCATION_IMPL_727_VALUE, SOURCE_LOCATION_IMPL_728_VALUE,
    SOURCE_LOCATION_IMPL_729_VALUE, SOURCE_LOCATION_IMPL_744_VALUE, SOURCE_LOCATION_IMPL_748_VALUE,
    SOURCE_LOCATION_IMPL_752_VALUE, SOURCE_LOCATION_IMPL_754_VALUE, SOURCE_LOCATION_IMPL_758_VALUE,
    SOURCE_LOCATION_IMPL_75_VALUE, SOURCE_LOCATION_IMPL_764_VALUE, SOURCE_LOCATION_IMPL_767_VALUE,
    SOURCE_LOCATION_IMPL_769_VALUE, SOURCE_LOCATION_IMPL_76_VALUE, SOURCE_LOCATION_IMPL_774_VALUE,
    SOURCE_LOCATION_IMPL_776_VALUE, SOURCE_LOCATION_IMPL_777_VALUE, SOURCE_LOCATION_IMPL_780_VALUE,
    SOURCE_LOCATION_IMPL_787_VALUE, SOURCE_LOCATION_IMPL_788_VALUE, SOURCE_LOCATION_IMPL_792_VALUE,
    SOURCE_LOCATION_IMPL_799_VALUE, SOURCE_LOCATION_IMPL_79_VALUE, SOURCE_LOCATION_IMPL_7_VALUE,
    SOURCE_LOCATION_IMPL_80_VALUE, SOURCE_LOCATION_IMPL_818_VALUE, SOURCE_LOCATION_IMPL_822_VALUE,
    SOURCE_LOCATION_IMPL_824_VALUE, SOURCE_LOCATION_IMPL_825_VALUE, SOURCE_LOCATION_IMPL_831_VALUE,
    SOURCE_LOCATION_IMPL_832_VALUE, SOURCE_LOCATION_IMPL_836_VALUE, SOURCE_LOCATION_IMPL_838_VALUE,
    SOURCE_LOCATION_IMPL_839_VALUE, SOURCE_LOCATION_IMPL_867_VALUE, SOURCE_LOCATION_IMPL_889_VALUE,
    SOURCE_LOCATION_IMPL_895_VALUE, SOURCE_LOCATION_IMPL_8_VALUE, SOURCE_LOCATION_IMPL_90_VALUE,
    SOURCE_LOCATION_IMPL_913_VALUE, SOURCE_LOCATION_IMPL_916_VALUE, SOURCE_LOCATION_IMPL_918_VALUE,
    SOURCE_LOCATION_IMPL_91_VALUE, SOURCE_LOCATION_IMPL_920_VALUE, SOURCE_LOCATION_IMPL_925_VALUE,
    SOURCE_LOCATION_IMPL_928_VALUE, SOURCE_LOCATION_IMPL_92_VALUE, SOURCE_LOCATION_IMPL_935_VALUE,
    SOURCE_LOCATION_IMPL_938_VALUE, SOURCE_LOCATION_IMPL_942_VALUE, SOURCE_LOCATION_IMPL_951_VALUE,
    SOURCE_LOCATION_IMPL_955_VALUE, SOURCE_LOCATION_IMPL_958_VALUE, SOURCE_LOCATION_IMPL_965_VALUE,
    SOURCE_LOCATION_IMPL_967_VALUE, SOURCE_LOCATION_IMPL_97_VALUE, SOURCE_LOCATION_IMPL_981_VALUE,
    SOURCE_LOCATION_IMPL_992_VALUE, SOURCE_LOCATION_IMPL_995_VALUE, SOURCE_LOCATION_IMPL_998_VALUE,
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
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_4};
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
    LoadWithReceiverBaselineDescriptorParameterIndices, LoadWithVectorDescriptor,
    LoadWithVectorDescriptorParameterIndices, LookupBaselineDescriptorParameterIndices,
    LookupTrampolineDescriptorParameterIndices, LookupWithVectorDescriptorParameterIndices,
    StoreBaselineDescriptorParameterIndices, StoreDescriptorParameterIndices,
    StoreGlobalBaselineDescriptorParameterIndices, StoreGlobalDescriptorParameterIndices,
    StoreGlobalWithVectorDescriptorParameterIndices, StoreTransitionDescriptor, StoreWithVectorDescriptor,
    StoreWithVectorDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, MachineRepresentationOf, MachineRepresentationOf_3,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T,
    RawPtrT, TNode, Uint32T, Word32T, Word64T, WordT,
};
use crate::src::common::globals::{
    BranchHint, ContextMode, ConvertReceiverMode, DefineKeyedOwnPropertyFlag, GotoHint, PropertiesEnumerationMode,
    TAGGED_SIZE, TAGGED_SIZE_LOG2, TypedArrayAccessMode, TypeofMode,
};
use crate::src::compiler::code_assembler::{
    CallRuntime, CallRuntime_2, CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel,
    CodeAssemblerLabelType, CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation, TailCallRuntime,
    TailCallRuntime_2, TypedCodeAssemblerVariable, cast_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind, StoreHandler, StoreHandlerKind};
use crate::src::ic::stub_cache::{StubCache, StubCacheEntry, StubCacheTable};
use crate::src::logging::counters::Counters;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape, NumberDictionary};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackSlotKind, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, OnNonExistent, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind, PropertyLocation, Representation,
    RepresentationKind,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{
    UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionHeapObjectWeakHeapObject, UnionObject,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssembler {
    pub base: CodeStubAssembler,
}

impl AccessorAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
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
    pub receiver: TNode<UnionHeapNumberBigInt>,
    pub name: TNode<Object>,
    pub slot: TNode<TaggedIndex>,
    pub vector: TNode<HeapObject>,
    pub lookup_start_object: TNode<UnionHeapNumberBigInt>,
    pub lookup_start_object_map: TNode<Map>,
    pub enum_index: optional<TNode<Smi>>,
    pub cache_type: optional<TNode<Object>>,
}

impl LoadICParameters {
    /// Use make_load_ic_parameters() helper to construct this object.
    #[inline]
    pub unsafe fn with_context(
        context: TNode<Context>,
        receiver: TNode<UnionHeapNumberBigInt>,
        name: TNode<Object>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        lookup_start_object: TNode<UnionHeapNumberBigInt>,
        lookup_start_object_map: TNode<Map>,
        enum_index: optional<TNode<Smi>>,
        cache_type: optional<TNode<Object>>,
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
    pub unsafe fn new(p: *const Self, unique_name: TNode<Object>) -> Self {
        Self {
            context: (*p).context,
            receiver: (*p).receiver,
            name: unique_name,
            slot: (*p).slot,
            vector: (*p).vector,
            lookup_start_object: (*p).lookup_start_object,
            lookup_start_object_map: (*p).lookup_start_object_map,
            enum_index: optional::<TNode<Smi>>::new(),
            cache_type: optional::<TNode<Object>>::new(),
        }
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode<Context> { (*this).context }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode<Object> { (*this).name }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode<TaggedIndex> { (*this).slot }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode<HeapObject> { (*this).vector }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).lookup_start_object }

    #[inline]
    pub unsafe fn lookup_start_object_map(this: *const Self) -> TNode<Map> { (*this).lookup_start_object_map }

    #[inline]
    pub unsafe fn enum_index(this: *const Self) -> TNode<Smi> {
        *optional::<TNode<Smi>>::deref(&raw const (*this).enum_index)
    }

    #[inline]
    pub unsafe fn cache_type(this: *const Self) -> TNode<Object> {
        *optional::<TNode<Object>>::deref(&raw const (*this).cache_type)
    }

    /// Usable in cases where the receiver and the lookup start object are
    /// expected to be the same, i.e., when "receiver != lookup_start_object"
    /// case is not supported or not expected by the surrounding code.
    #[inline]
    pub unsafe fn receiver_and_lookup_start_object(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        (*this).receiver
    }

    #[inline]
    pub unsafe fn receiver_and_lookup_start_object_map(this: *const Self) -> TNode<Map> {
        (*this).lookup_start_object_map
    }

    /// This is useful for figuring out whether we know anything about receiver
    /// type. If |receiver| and |lookup_start_object| are different TNodes
    /// then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn is_load_super_ic(this: *const Self) -> bool {
        (*this).lookup_start_object.to_node_ptr() != (*this).receiver.to_node_ptr()
    }

    #[inline]
    pub unsafe fn is_enumerated_keyed_load(this: *const Self) -> bool {
        !eq_x_2::<TNode<Smi>>((*this).enum_index, NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyLoadICParameters {
    pub context: function_2<TNode<Context>>,
    pub receiver: TNode<UnionHeapNumberBigInt>,
    pub name: function_2<TNode<Object>>,
    pub slot: function_2<TNode<TaggedIndex>>,
    pub vector: TNode<HeapObject>,
    pub lookup_start_object: optional<TNode<UnionHeapNumberBigInt>>,
    pub lookup_start_object_map: optional<TNode<Map>>,
}

impl LazyLoadICParameters {
    /// Use LazyMakeLoadICParameters() helper to construct this object.
    #[inline]
    pub unsafe fn construct_with_context(
        this: *mut Self,
        context: *mut function_2<TNode<Context>>,
        receiver: TNode<UnionHeapNumberBigInt>,
        name: *mut function_2<TNode<Object>>,
        slot: *mut function_2<TNode<TaggedIndex>>,
        vector: TNode<HeapObject>,
        lookup_start_object: optional<TNode<UnionHeapNumberBigInt>>,
        lookup_start_object_map: optional<TNode<Map>>,
    ) {
        (*this).context = function_2::<TNode<Context>>::new_copy(context);
        (*this).receiver = receiver;
        (*this).name = function_2::<TNode<Object>>::new_copy(name);
        (*this).slot = function_2::<TNode<TaggedIndex>>::new_copy(slot);
        (*this).vector = vector;
        (*this).lookup_start_object = lookup_start_object;
        (*this).lookup_start_object_map = lookup_start_object_map;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p: *const LoadICParameters) {
        (*this).context = function_2::<TNode<Context>>::new();
        (*this).receiver = LoadICParameters::receiver(p);
        (*this).name = function_2::<TNode<Object>>::new();
        (*this).slot = function_2::<TNode<TaggedIndex>>::new();
        (*this).vector = LoadICParameters::vector(p);
        (*this).lookup_start_object =
            optional::<TNode<UnionHeapNumberBigInt>>::from_v(LoadICParameters::lookup_start_object(p));
        (*this).lookup_start_object_map = optional::<TNode<Map>>::from_v(LoadICParameters::lookup_start_object_map(p));
        function_2::<TNode<TaggedIndex>>::assign_move_::<AccessorAssemblerLazyLoadICParametersClosure>(
            &raw mut (*this).slot,
            &mut AccessorAssemblerLazyLoadICParametersClosure { p },
        );
        function_2::<TNode<Context>>::assign_move_::<AccessorAssemblerLazyLoadICParametersClosure_2>(
            &raw mut (*this).context,
            &mut AccessorAssemblerLazyLoadICParametersClosure_2 { p },
        );
        function_2::<TNode<Object>>::assign_move_::<AccessorAssemblerLazyLoadICParametersClosure_3>(
            &raw mut (*this).name,
            &mut AccessorAssemblerLazyLoadICParametersClosure_3 { p },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLazyLoadICParametersClosure {
    pub p: *const LoadICParameters,
}

impl AccessorAssemblerLazyLoadICParametersClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { LoadICParameters::slot((*this).p) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLazyLoadICParametersClosure_2 {
    pub p: *const LoadICParameters,
}

impl AccessorAssemblerLazyLoadICParametersClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { LoadICParameters::context((*this).p) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLazyLoadICParametersClosure_3 {
    pub p: *const LoadICParameters,
}

impl AccessorAssemblerLazyLoadICParametersClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { LoadICParameters::name((*this).p) }
}

impl LazyLoadICParameters {
    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode<Context> {
        function_2::<TNode<Context>>::call(&raw const (*this).context)
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode<Object> {
        function_2::<TNode<Object>>::call(&raw const (*this).name)
    }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode<TaggedIndex> {
        function_2::<TNode<TaggedIndex>>::call(&raw const (*this).slot)
    }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode<HeapObject> { (*this).vector }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        *optional::<TNode<UnionHeapNumberBigInt>>::value(&raw const (*this).lookup_start_object)
    }

    /// Usable in cases where the receiver and the lookup start object are
    /// expected to be the same, i.e., when "receiver != lookup_start_object"
    /// case is not supported or not expected by the surrounding code.
    #[inline]
    pub unsafe fn receiver_and_lookup_start_object(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        (*this).receiver
    }

    #[inline]
    pub unsafe fn receiver_and_lookup_start_object_map(this: *const Self) -> TNode<Map> {
        *optional::<TNode<Map>>::value(&raw const (*this).lookup_start_object_map)
    }

    /// This is useful for figuring out whether we know anything about receiver
    /// type. If |receiver| and |lookup_start_object| are different TNodes
    /// then this ICParameters object belongs to LoadSuperIC.
    #[inline]
    pub unsafe fn is_load_super_ic(this: *const Self) -> bool {
        ne(&raw const (*this).lookup_start_object, &raw const (*this).receiver)
    }
}

impl rt::Destroy for LazyLoadICParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyLoadICParameters) { LazyLoadICParameters::destroy(this) }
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
    pub receiver: TNode<UnionHeapNumberBigInt>,
    pub receiver_map: TNode<Map>,
    pub name: TNode<Object>,
    pub value: TNode<Object>,
    pub flags: optional<TNode<Smi>>,
    pub slot: TNode<TaggedIndex>,
    pub vector: TNode<HeapObject>,
    pub mode: StoreICMode,
}

impl StoreICParameters {
    #[inline]
    pub unsafe fn new(
        context: TNode<Context>,
        receiver: TNode<UnionHeapNumberBigInt>,
        receiver_map: TNode<Map>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: optional<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: StoreICMode,
    ) -> Self {
        Self { context, receiver, receiver_map, name, value, flags, slot, vector, mode }
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TNode<Context> { (*this).context }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }

    #[inline]
    pub unsafe fn receiver_map(this: *const Self) -> TNode<Map> { (*this).receiver_map }

    #[inline]
    pub unsafe fn name(this: *const Self) -> TNode<Object> { (*this).name }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode<Object> { (*this).value }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> TNode<Smi> { *optional::<TNode<Smi>>::value(&raw const (*this).flags) }

    #[inline]
    pub unsafe fn slot(this: *const Self) -> TNode<TaggedIndex> { (*this).slot }

    #[inline]
    pub unsafe fn vector(this: *const Self) -> TNode<HeapObject> { (*this).vector }

    /// These two are for the CSA code shared between LoadIC and StoreIC.
    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> TNode<Object> {
        TNode::<Object>::from_t_node_js_any(Self::receiver(this))
    }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> StoreICMode { (*this).mode }

    #[inline]
    pub unsafe fn is_define_named_own(this: *const Self) -> bool { matches!((*this).mode, StoreICMode::DefineNamedOwn) }

    #[inline]
    pub unsafe fn is_define_named_own_in_literal(this: *const Self) -> bool {
        matches!((*this).mode, StoreICMode::DefineNamedOwnInLiteral)
    }

    #[inline]
    pub unsafe fn is_any_define_named_own(this: *const Self) -> bool {
        Self::is_define_named_own(this) || Self::is_define_named_own_in_literal(this)
    }

    #[inline]
    pub unsafe fn is_define_keyed_own(this: *const Self) -> bool { matches!((*this).mode, StoreICMode::DefineKeyedOwn) }

    #[inline]
    pub unsafe fn is_any_define_own(this: *const Self) -> bool {
        Self::is_define_named_own(this) || Self::is_define_named_own_in_literal(this) || Self::is_define_keyed_own(this)
    }

    #[inline]
    pub unsafe fn stub_cache(this: *const Self, isolate: *mut Isolate) -> *mut StubCache {
        if Self::is_any_define_own(this) {
            Isolate::define_own_stub_cache(isolate)
        } else {
            Isolate::store_stub_cache(isolate)
        }
    }

    #[inline]
    pub unsafe fn with_name(this: *const Self, name: TNode<Object>) -> Self {
        Self::new(
            (*this).context,
            (*this).receiver,
            (*this).receiver_map,
            name,
            (*this).value,
            (*this).flags,
            (*this).slot,
            (*this).vector,
            (*this).mode,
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
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub const NOT_SPECIFIED_FIELD_INDEX: i32 = -1;

    #[inline]
    pub unsafe fn stub_cache_primary_offset_for_testing(
        this: *mut Self,
        name: TNode<Name>,
        map: TNode<Map>,
    ) -> TNode<IntPtrT> {
        Self::stub_cache_primary_offset(this, name, map)
    }

    #[inline]
    pub unsafe fn stub_cache_secondary_offset_for_testing(
        this: *mut Self,
        name: TNode<Name>,
        map: TNode<Map>,
    ) -> TNode<IntPtrT> {
        Self::stub_cache_secondary_offset(this, name, map)
    }
}

impl LazyLoadICParameters {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<TNode<TaggedIndex>>::destroy(&raw mut (*this).slot);
        function_2::<TNode<Object>>::destroy(&raw mut (*this).name);
        function_2::<TNode<Context>>::destroy(&raw mut (*this).context);
    }
}

impl AccessorAssembler {
    /// Sanitizes receiver/lookup_start_object and creates the parameters object.
    #[inline]
    pub unsafe fn make_load_ic_parameters(
        this: *mut Self,
        context: TNode<Context>,
        mut receiver: TNode<UnionHeapNumberBigInt>,
        name: TNode<Object>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mut maybe_lookup_start_object: optional<TNode<UnionHeapNumberBigInt>>,
        enum_index: optional<TNode<Smi>>,
        cache_type: optional<TNode<Object>>,
    ) -> LoadICParameters {
        let mut lookup_start_object = TNode::<UnionHeapNumberBigInt>::new();
        let mut lookup_start_object_map = TNode::<Map>::new();
        if maybe_lookup_start_object.to_bool() {
            // Don't pass maybe_lookup_start_object in such a case.
            let mut t = CodeStubAssembler::sanitize_receiver_and_load_receiver_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_js_any(*optional::<TNode<UnionHeapNumberBigInt>>::value_mut(
                    &raw mut maybe_lookup_start_object,
                )),
            );
            TupleMapTNodeRef::assign_tuple::<TNode<Map>>(
                &mut tie::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(
                    &raw mut lookup_start_object,
                    &raw mut lookup_start_object_map,
                ),
                &raw mut t,
            );
        } else {
            // "Lookup start object is receiver" case.
            let mut t = CodeStubAssembler::sanitize_receiver_and_load_receiver_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_js_any(receiver),
            );
            TupleMapTNodeRef::assign_tuple::<TNode<Map>>(
                &mut tie::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(
                    &raw mut lookup_start_object,
                    &raw mut lookup_start_object_map,
                ),
                &raw mut t,
            );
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
        ret: *mut LazyLoadICParameters,
        this: *mut Self,
        context: *mut function_2<TNode<Context>>,
        mut receiver: TNode<UnionHeapNumberBigInt>,
        name: *mut function_2<TNode<Object>>,
        slot: *mut function_2<TNode<TaggedIndex>>,
        vector: TNode<HeapObject>,
        mut maybe_lookup_start_object: optional<TNode<UnionHeapNumberBigInt>>,
    ) {
        let mut lookup_start_object = TNode::<UnionHeapNumberBigInt>::new();
        let mut lookup_start_object_map = TNode::<Map>::new();
        if maybe_lookup_start_object.to_bool() {
            // Don't pass maybe_lookup_start_object in such a case.
            let mut t = CodeStubAssembler::sanitize_receiver_and_load_receiver_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_js_any(*optional::<TNode<UnionHeapNumberBigInt>>::value_mut(
                    &raw mut maybe_lookup_start_object,
                )),
            );
            TupleMapTNodeRef::assign_tuple::<TNode<Map>>(
                &mut tie::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(
                    &raw mut lookup_start_object,
                    &raw mut lookup_start_object_map,
                ),
                &raw mut t,
            );
        } else {
            // "Lookup start object is receiver" case.
            let mut t = CodeStubAssembler::sanitize_receiver_and_load_receiver_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_js_any(receiver),
            );
            TupleMapTNodeRef::assign_tuple::<TNode<Map>>(
                &mut tie::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(
                    &raw mut lookup_start_object,
                    &raw mut lookup_start_object_map,
                ),
                &raw mut t,
            );
            receiver = lookup_start_object;
        }
        LazyLoadICParameters::construct_with_context(
            ret,
            &mut rt::scoped(function_2::<TNode<Context>>::new_copy(context)).0,
            receiver,
            &mut rt::scoped(function_2::<TNode<Object>>::new_copy(name)).0,
            &mut rt::scoped(function_2::<TNode<TaggedIndex>>::new_copy(slot)).0,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(lookup_start_object),
            optional::<TNode<Map>>::from_v_ref(lookup_start_object_map),
        );
    }

    /// Sanitizes receiver and creates the parameters object.
    #[inline]
    pub unsafe fn make_store_ic_parameters(
        this: *mut Self,
        context: TNode<Context>,
        mut maybe_receiver: optional<TNode<UnionHeapNumberBigInt>>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: optional<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: StoreICMode,
    ) -> StoreICParameters {
        let mut receiver = TNode::<UnionHeapNumberBigInt>::new();
        let mut receiver_map = TNode::<Map>::new();
        if maybe_receiver.to_bool() {
            let mut t = CodeStubAssembler::sanitize_receiver_and_load_receiver_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_js_any(*optional::<TNode<UnionHeapNumberBigInt>>::value_mut(
                    &raw mut maybe_receiver,
                )),
            );
            TupleMapTNodeRef::assign_tuple::<TNode<Map>>(
                &mut tie::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(
                    &raw mut receiver,
                    &raw mut receiver_map,
                ),
                &raw mut t,
            );
        }
        StoreICParameters::new(context, receiver, receiver_map, name, value, flags, slot, vector, mode)
    }

    /// This constructor is for the cases when a receiver is known to be not
    /// a Smi and thus it does not require receiver sanitation.
    #[inline]
    pub unsafe fn make_store_ic_parameters_js_any_not_smi(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<UnionBigInt_2>,
        receiver_map: TNode<Map>,
        name: TNode<Object>,
        value: TNode<Object>,
        flags: optional<TNode<Smi>>,
        slot: TNode<TaggedIndex>,
        vector: TNode<HeapObject>,
        mode: StoreICMode,
    ) -> StoreICParameters {
        StoreICParameters::new(
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(receiver),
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
    pub const fn store_transition_map_flags(number: u32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl rt::Destroy for AccessorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorAssembler) { AccessorAssembler::destroy(this) }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerLazyLoadICParametersClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { AccessorAssemblerLazyLoadICParametersClosure::call(this) }
}

impl Call<TNode<Context>, 0> for AccessorAssemblerLazyLoadICParametersClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { AccessorAssemblerLazyLoadICParametersClosure_2::call(this) }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerLazyLoadICParametersClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { AccessorAssemblerLazyLoadICParametersClosure_3::call(this) }
}

/// Abstraction over direct and indirect exit points. Direct exits correspond to
/// tailcalls and Return, while indirect exits store the result in a variable
/// and then jump to an exit label.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitPoint {
    pub asm: *mut CodeStubAssembler,
    pub indirect_return_handler: function_95,
}

impl ExitPoint {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { function_95::destroy(&raw mut (*this).indirect_return_handler); }

    #[inline]
    pub unsafe fn new(assembler: *mut CodeStubAssembler) -> Self {
        Self::with_indirect_return_handler(
            assembler,
            &mut rt::scoped(function_95::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        )
    }

    #[inline]
    pub unsafe fn with_indirect_return_handler(
        assembler: *mut CodeStubAssembler,
        indirect_return_handler: *const function_95,
    ) -> Self {
        Self { asm: assembler, indirect_return_handler: function_95::new_copy(indirect_return_handler) }
    }

    #[inline]
    pub unsafe fn with_out(
        assembler: *mut CodeStubAssembler,
        out: *mut CodeAssemblerLabel,
        var_result: *mut TypedCodeAssemblerVariable<Object>,
    ) -> Self {
        rt::temp!(t, function_95);
        function_95::construct::<ExitPointClosure>(t.p(), ExitPointClosure { var_result, assembler, out });
        Self::with_indirect_return_handler(assembler, t.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitPointClosure {
    pub var_result: *mut TypedCodeAssemblerVariable<Object>,
    pub assembler: *mut CodeStubAssembler,
    pub out: *mut CodeAssemblerLabel,
}

impl ExitPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode<Object>) {
        TypedCodeAssemblerVariable::<Object>::assign((*this).var_result, result);
        CodeAssembler::goto((*this).assembler as *mut CodeAssembler, (*this).out);
    }
}

impl ExitPoint {
    #[inline]
    pub unsafe fn return_call_runtime_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Name>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<Smi>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_runtime_t_node_t_node_t_node::<Name, TaggedIndex, HeapObject, Smi>(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_runtime_t_node::<Name, TaggedIndex, HeapObject, Smi, Object>(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<UnionHeapNumberBigInt>,
        args_6: TNode<Smi>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_runtime_smi_2(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_runtime_t_node_object_2::<UnionHeapNumberBigInt, Smi>(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_t_node_t_node<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
        args_7: TNode<X>,
    ) where
        CodeAssembler: TailCallRuntime_2<T, U, V, W, X, TNode<T>, TNode<U>, TNode<V>, TNode<W>, TNode<X>>
            + CallRuntime_2<T, U, V, W, X, TNode<T>, TNode<U>, TNode<V>, TNode<W>, TNode<X>>,
    {
        if Self::is_direct(this) {
            <CodeAssembler as TailCallRuntime_2<T, U, V, W, X, TNode<T>, TNode<U>, TNode<V>, TNode<W>, TNode<X>>>::tail_call_runtime((*this).asm as *mut CodeAssembler, function, TNode::<Object>::from_t_node_context(context), args, args_4, args_5, args_6, args_7);
        } else {
            function_95::call(&raw const (*this).indirect_return_handler, <CodeAssembler as CallRuntime_2<T, U, V, W, X, TNode<T>, TNode<U>, TNode<V>, TNode<W>, TNode<X>>>::call_runtime((*this).asm as *mut CodeAssembler, function, TNode::<Object>::from_t_node_context(context), args, args_4, args_5, args_6, args_7));
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_t_node_function_id<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) where
        CodeAssembler:
            TailCallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>> + CallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>>,
    {
        if Self::is_direct(this) {
            <CodeAssembler as TailCallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>>>::tail_call_runtime(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                <CodeAssembler as CallRuntime<T, U, V, TNode<T>, TNode<U>, TNode<V>>>::call_runtime(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<Object>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<T>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_runtime_t_node_t_node_object::<UnionHeapNumberBigInt, TaggedIndex, T>(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_runtime_tagged_index_js_any::<T>(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_builtin_context<T: Copy, U: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_builtin_builtin::<T, U>(
                (*this).asm as *mut CodeAssembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_builtin::<T, U, Object>(
                    (*this).asm as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_builtin_builtin<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_builtin_t_node_t_node::<T, U, V>(
                (*this).asm as *mut CodeAssembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_builtin_t_node_object::<T, U, V, Object>(
                    (*this).asm as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_builtin<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_builtin::<T, U, V, W>(
                (*this).asm as *mut CodeAssembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
                args_6,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_builtin_t_node_builtin::<T, U, V, W, Object>(
                    (*this).asm as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Object>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
        args_7: TNode<TaggedIndex>,
        args_8: TNode<HeapObject>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_runtime_js_any_object(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_runtime_object_tagged_index(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_context(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<Object>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_runtime_object_function_id_2(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_runtime_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Context>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<Object>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_runtime_function_id_t_node::<UnionHeapNumberBigInt>(
                (*this).asm as *mut CodeAssembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_4,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_runtime_function_id_2::<UnionHeapNumberBigInt, Object>(
                    (*this).asm as *mut CodeAssembler,
                    function,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_4,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_stub(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Context>,
        args: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) {
        if Self::is_direct(this) {
            CodeAssembler::tail_call_stub_t_node_t_node::<UnionHeapNumberBigInt, Object, TaggedIndex, HeapObject>(
                (*this).asm as *mut CodeAssembler,
                descriptor,
                target,
                TNode::<Object>::from_t_node_context(context),
                args,
                args_5,
                args_6,
                args_7,
            );
        } else {
            function_95::call(
                &raw const (*this).indirect_return_handler,
                CodeAssembler::call_stub::<UnionHeapNumberBigInt, Object, TaggedIndex, HeapObject, Object>(
                    (*this).asm as *mut CodeAssembler,
                    descriptor,
                    target,
                    TNode::<Object>::from_t_node_context(context),
                    args,
                    args_5,
                    args_6,
                    args_7,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, result: TNode<Object>) {
        if Self::is_direct(this) {
            CodeAssembler::return_((*this).asm as *mut CodeAssembler, result);
        } else {
            function_95::call(&raw const (*this).indirect_return_handler, result);
        }
    }

    #[inline]
    pub unsafe fn is_direct(this: *const Self) -> bool {
        !function_95::to_bool(&raw const (*this).indirect_return_handler)
    }
}

impl rt::Destroy for ExitPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExitPoint) { ExitPoint::destroy(this) }
}

impl builtins_array_gen::Call<TNode<Object>, ()> for ExitPointClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, result: TNode<Object>) { ExitPointClosure::call(this, result) }
}

impl AccessorAssembler {
    /// Loads dataX field from the DataHandler object.
    pub unsafe fn load_handler_data_field(
        this: *mut Self,
        handler: TNode<DataHandler>,
        mut data_index: i32,
    ) -> TNode<UnionHeapObject> {
        // data_index is 1-indexed, so subtract one to make it 0-indexed.
        data_index = data_index.wrapping_sub(1);
        check_ge!(data_index, 0, c"data_index >= 0");
        check_lt!(data_index, 5, c"data_index < 5");
        let offset = DataHandler::offset_of(data_index);
        CodeStubAssembler::load_maybe_weak_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset,
        )
    }

    // IC dispatcher behavior.

    /// Checks monomorphic case. Returns {feedback} entry of the vector.
    pub unsafe fn try_monomorphic_case(
        this: *mut Self,
        slot: TNode<TaggedIndex>,
        vector: TNode<FeedbackVector>,
        weak_lookup_start_object_map: TNode<UnionHeapObjectWeakHeapObject>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        if_miss: *mut CodeAssemblerLabel,
    ) -> TNode<UnionHeapObjectWeakHeapObject> {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"TryMonomorphicCase".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1868_VALUE.p() }),
            ),
        );
        // TODO(ishell): add helper class that hides offset computations for a series
        // of loads.
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET - HEAP_OBJECT_TAG;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::element_offset_from_index_tagged_index(
            this as *mut CodeStubAssembler,
            slot,
            ElementsKind::HOLEY_ELEMENTS,
            0,
        );
        let feedback = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_reference_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_with_offset::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    vector.to_node_ptr(),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        offset,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            header_size as isize,
                        ),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Try to quickly handle the monomorphic case without knowing for sure
        // if we have a weak reference in feedback.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object_reference(feedback),
                TNode::<UnionObject>::from_t_node_heap_object_reference(weak_lookup_start_object_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_156_VALUE.p() }),
            )),
            if_miss,
            GotoHint::None,
        );
        let handler = CodeAssembler::unchecked_cast::<UnionHeapObject>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::AnyTagged(),
                vector.to_node_ptr(),
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    offset,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (header_size + TAGGED_SIZE) as isize,
                    ),
                )
                .to_node_ptr(),
            ),
        );
        TypedCodeAssemblerVariable::<UnionHeapObject>::assign(var_handler, handler);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_handler);
        feedback
    }

    pub unsafe fn handle_polymorphic_case(
        this: *mut Self,
        weak_lookup_start_object_map: TNode<UnionHeapObjectWeakHeapObject>,
        feedback: TNode<WeakFixedArray>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"HandlePolymorphicCase".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_383_VALUE.p() }),
            ),
        );
        // Iterate {feedback} array.
        let entry_size: i32 = 2;
        // Load the {feedback} array length.
        let length = CodeAssembler::signed(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_weak_fixed_array_length_as_uint32(
                this as *mut CodeStubAssembler,
                feedback,
            )),
        );
        // This is a hand-crafted loop that iterates backwards and only compares
        // against zero at the end, since we already know that we will have at least a
        // single entry in the {feedback} array anyways.
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_index = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::int32_sub(
                    &raw mut (*this).base.base_code_assembler,
                    length,
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, entry_size)
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        bind!(this, loop_);
        let index = CodeStubAssembler::change_positive_int32_to_int_ptr(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Int32T>::value(var_index),
        );
        let maybe_cached_map =
            CodeStubAssembler::load_weak_fixed_array_element(this as *mut CodeStubAssembler, feedback, index, 0);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(maybe_cached_map),
                TNode::<UnionObject>::from_t_node_heap_object_reference(weak_lookup_start_object_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_502_VALUE.p() }),
            )),
            loop_next,
            GotoHint::None,
        );
        // Found, now call handler.
        let handler = CodeStubAssembler::load_weak_fixed_array_element(
            this as *mut CodeStubAssembler,
            feedback,
            index,
            TAGGED_SIZE,
        );
        TypedCodeAssemblerVariable::<UnionHeapObject>::assign(var_handler, handler);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_handler);
        bind!(this, loop_next);
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_index,
            CodeAssembler::int32_sub(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, entry_size),
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var_index)),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            loop_,
            if_miss,
            BranchHint::None,
        );
    }

    pub unsafe fn try_homomorphic_case(
        this: *mut Self,
        lookup_start_object: TNode<Object>,
        lookup_start_object_map: TNode<Map>,
        name: TNode<Name>,
        vector: TNode<Object>,
        slot: TNode<TaggedIndex>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Check if feedback is WeakHomomorphicFixedArray.
        let feedback = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                vector,
                rt::EMPTY.as_ptr(),
            )),
            slot,
            0,
        );
        // We assume the caller (load_ic_noninlined) has checked that feedback is a
        // WeakHomomorphicFixedArray.
        let array = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_weak_homomorphic_fixed_array_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                feedback,
                rt::EMPTY.as_ptr(),
            ),
        );
        let handler =
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_feedback_vector_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            vector,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    slot,
                    TAGGED_SIZE,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            execute_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Look up in map cache.
        // TODO(leszeks): Could avoid this lookup by fixing the length at build time.
        let length = CodeStubAssembler::load_weak_fixed_array_length_as_uint32(
            this as *mut CodeStubAssembler,
            CodeAssembler::reinterpret_cast::<WeakFixedArray>(
                &raw mut (*this).base.base_code_assembler,
                array.to_node_ptr(),
            ),
        );
        // Hash: (map_ptr >> TAGGED_SIZE_LOG2) % length
        // We assume length is power of 2.
        let map_intptr = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_map(lookup_start_object_map),
        );
        let hash = CodeAssembler::unsigned(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                this as *mut CodeStubAssembler,
                CodeAssembler::word_sar(
                    &raw mut (*this).base.base_code_assembler,
                    map_intptr,
                    TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        TAGGED_SIZE_LOG2 as isize,
                    )),
                ),
            )),
        );
        // TODO(leszeks): Could avoid this subtraction by fixing the length at build
        // time.
        let cache_index = CodeAssembler::word32_and_word32_t_word32_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(hash),
            CodeAssembler::int32_sub_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(length),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    1,
                )),
            ),
        );
        let cache_index_intptr = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base_code_assembler,
                cache_index,
            )),
        );
        // Check if the cached map matches, and if it does, go immediately to handler
        // execution.
        let element = CodeStubAssembler::load_weak_fixed_array_element(
            this as *mut CodeStubAssembler,
            CodeAssembler::reinterpret_cast::<WeakFixedArray>(
                &raw mut (*this).base.base_code_assembler,
                array.to_node_ptr(),
            ),
            cache_index_intptr,
            0,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(element),
                TNode::<UnionObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_935_VALUE.p() }),
            )),
            execute_handler,
            GotoHint::None,
        );
        let handler_value = CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, handler);
        // Decode handler info needed for execution/checks.
        let descriptor_index = CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_19 }, { BitFieldU32_19::MASK_U32 }>(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_int32_t(handler_value),
        );
        // Special handling for special descriptor index values.
        // TODO(leszeks): Make this a single check or a different IC type.
        rt::object!(
            if_array_len = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_string_len = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_equal_in_word32::<
                { BitFieldU32_19::MASK_U32 },
                19,
                11,
                { BitFieldU32_19::MAX },
                { BIT_FIELD_SHIFT_19 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_int32_t(handler_value),
                LoadHandler::ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX,
            )),
            if_array_len,
            GotoHint::None,
        );
        // Fallback checks -- decode the handler, and validate against the incoming
        // map's descriptor array.

        // Only field handlers are supported, this is ensured in ic.cc
        // Check that the descriptor index is in-bounds. This will also miss for
        // dictionary maps.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(descriptor_index),
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_number_of_own_descriptors(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
            )),
            miss,
            GotoHint::None,
        );
        // Reject special receivers. Access checks and named interceptors imply
        // special receiver.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        // Load the descriptor at the index and verify that the key matches the
        // loaded name.
        let descriptors =
            CodeStubAssembler::load_map_descriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_name(CodeStubAssembler::load_key_by_descriptor_entry(
                    this as *mut CodeStubAssembler,
                    descriptors,
                    CodeAssembler::signed_word_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<Word32T>::from_t_node_uint32_t(descriptor_index),
                        )),
                    ),
                )),
                TNode::<UnionObject>::from_t_node_name(name),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        // Load the descriptor details and verify it against the handler.
        let entry = CodeStubAssembler::load_details_by_descriptor_entry(
            this as *mut CodeStubAssembler,
            descriptors,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(descriptor_index),
                )),
            ),
        );
        // Check that this is indeed a data field.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::are_equal_in_word32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(entry),
                PropertyKind::Data,
                PropertyLocation::Field,
            )),
            miss,
            GotoHint::None,
        );
        // Check is_double flag.
        let is_double = CodeStubAssembler::is_set_word32::<{ BitFieldBool18::MASK_BOOL }>(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_int32_t(handler_value),
        );
        let repr_is_double = CodeStubAssembler::is_equal_in_word32::<
            { BitFieldU32_6_3::MASK_U32 },
            6,
            3,
            { BitFieldU32_6_3::MAX },
            { BIT_FIELD_SHIFT_6 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(entry),
            RepresentationKind::Double as u32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node(repr_is_double),
                TNode::<Word32T>::from_t_node(is_double),
            )),
            miss,
            GotoHint::None,
        );
        // Check is_inbobject flag and field offset. These are carefully structured
        // so that they have the same (shifted) mask in both the handler and
        // property details, so that we can compare them both with a single compare.
        let load_handler_mask = (BitFieldBool17::MASK_BOOL | BitFieldU32_6_11::MASK_U32) as i32;
        let details_mask = (BitFieldBool30::MASK_BOOL | BitFieldU16_19::MASK_U16) as i32;
        // We only need to shift one of the values, whichever has the higher shift.
        let load_handler_shift: i32 = 0;
        let details_shift: i32 = 13;
        // Make sure that the masks are actually the same after shifting, in both
        // shift directions.
        let inobject_and_offset = TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32_with_shift(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_int32_t(handler_value),
            load_handler_shift as u32,
            load_handler_mask as u32,
        ));
        let details_inobject_and_offset =
            TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32_with_shift(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(entry),
                details_shift as u32,
                details_mask as u32,
            ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*this).base.base_code_assembler,
                details_inobject_and_offset,
                inobject_and_offset,
            )),
            miss,
            GotoHint::None,
        );
        // Update Cache: Overwrite at hash.
        CodeStubAssembler::store_weak_fixed_array_element(
            this as *mut CodeStubAssembler,
            CodeAssembler::reinterpret_cast::<WeakFixedArray>(
                &raw mut (*this).base.base_code_assembler,
                array.to_node_ptr(),
            ),
            cache_index_intptr,
            TNode::<UnionHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, execute_handler);
        // 3. Execute.
        bind!(this, execute_handler);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Float64T>,
                var_double_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                rebox_double = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            Self::handle_load_field(
                this,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        lookup_start_object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                TNode::<Word32T>::from_t_node_int32_t(handler_value),
                var_double_value,
                rebox_double,
                miss,
                exit_point,
            );
            bind!(this, rebox_double);
            ExitPoint::return_(
                exit_point,
                TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_double_value),
                )),
            );
        }
        bind!(this, if_array_len);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_array_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        ExitPoint::return_(
            exit_point,
            TNode::<Object>::from_t_node_number(TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        lookup_start_object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
        );
    }

    pub unsafe fn try_mega_dom_case(
        this: *mut Self,
        caller_context: TNode<Context>,
        lookup_start_object: TNode<Object>,
        lookup_start_object_map: TNode<Map>,
        var_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        vector: TNode<Object>,
        slot: TNode<TaggedIndex>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Check if the receiver is a JS_API_OBJECT
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_api_object_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        // Check if receiver requires access check
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<{ BitFieldBool3U8::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_map_bit_field(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
            )),
            miss,
            GotoHint::None,
        );
        // In some cases, we load the
        let handler: TNode<MegaDomHandler> =
            if CodeAssemblerVariable::is_bound(var_handler as *const CodeAssemblerVariable) {
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_mega_dom_handler_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                        rt::EMPTY.as_ptr(),
                    ),
                )
            } else {
                let maybe_handler = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_feedback_vector_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            vector,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    slot,
                    TAGGED_SIZE,
                );
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_mega_dom_handler_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        maybe_handler,
                        rt::EMPTY.as_ptr(),
                    ),
                )
            };
        // Check if dom protector cell is still valid
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_mega_dom_protector_cell_invalid(
                this as *mut CodeStubAssembler,
            )),
            miss,
            GotoHint::None,
        );
        // Load the getter
        let maybe_getter = TNode::<UnionHeapObject>::from_t_node_heap_object_union_heap_object(
            TorqueGeneratedExportedMacrosAssembler::LoadMegaDomHandlerAccessor(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                handler,
            ),
        );
        let getter = <CodeAssemblerCheckedNode<HeapObject, true>>::to_function_template_info_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    this as *mut CodeStubAssembler,
                    maybe_getter,
                    miss,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Load the accessor context
        let maybe_context = TNode::<UnionHeapObject>::from_t_node_heap_object_union_heap_object(
            TorqueGeneratedExportedMacrosAssembler::LoadMegaDomHandlerContext(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                handler,
            ),
        );
        let context =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    this as *mut CodeStubAssembler,
                    maybe_context,
                    miss,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // TODO(gsathya): This builtin throws an exception on interface check fail but
        // we should miss to the runtime.
        ExitPoint::return_(
            exit_point,
            CodeAssembler::call_builtin_t_node_builtin::<FunctionTemplateInfo, Int32T, Context, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::CallFunctionTemplate_Generic,
                TNode::<Object>::from_t_node_context(context),
                getter,
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 1),
                caller_context,
                lookup_start_object,
            ),
        );
    }

    pub unsafe fn try_enumerated_keyed_load(
        this: *mut Self,
        p: *const LoadICParameters,
        lookup_start_object_map: TNode<Map>,
        exit_point: *mut ExitPoint,
    ) {
        if !LoadICParameters::is_enumerated_keyed_load(p) {
            return;
        }
        rt::object!(
            no_enum_cache = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // |p->cache_type()| comes from the outer loop's for_in state.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(LoadICParameters::cache_type(p)),
                TNode::<UnionObject>::from_t_node_map(lookup_start_object_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() }),
            )),
            no_enum_cache,
            GotoHint::None,
        );
        // Use field index in EnumCache.
        let descriptors =
            CodeStubAssembler::load_map_descriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
        let enum_cache = CodeStubAssembler::load_object_field_enum_cache(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_descriptor_array(descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let enum_keys = CodeStubAssembler::load_object_field_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_enum_cache(enum_cache),
            offset_of!(EnumCache, keys) as i32,
        );
        // |p->enum_index()| comes from the outer loop's for_in state.
        let key = CodeStubAssembler::load_fixed_array_element_t_node::<Smi>(
            this as *mut CodeStubAssembler,
            enum_keys,
            LoadICParameters::enum_index(p),
            0,
            CheckBounds::Always,
        );
        // Check if |p->name()| matches the key in enum cache. |p->name()| is the
        // "each" variable of a for-in loop, but it can be modified by debugger or
        // other bytecodes.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(key),
                TNode::<UnionObject>::from_t_node_object(LoadICParameters::name(p)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1991_VALUE.p() }),
            )),
            no_enum_cache,
            GotoHint::None,
        );
        let enum_indices = CodeStubAssembler::load_object_field_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_enum_cache(enum_cache),
            offset_of!(EnumCache, indices) as i32,
        );
        // Check if we have enum indices available.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_fixed_array(enum_indices),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1268_VALUE.p() }),
            )),
            no_enum_cache,
            GotoHint::None,
        );
        let mut field_index = CodeStubAssembler::smi_to_int32(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_fixed_array_element_t_node::<Smi>(
                    this as *mut CodeStubAssembler,
                    enum_indices,
                    LoadICParameters::enum_index(p),
                    0,
                    CheckBounds::Always,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            if_double = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                result as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if field is a mutable double field.
        let is_mutable_double_field_mask: u32 = 1;
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_int32_t(field_index),
                is_mutable_double_field_mask,
            )),
            if_double,
            GotoHint::None,
        );
        let zero = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0);
        {
            rt::object!(
                if_outofobject = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Check if field is in-object or out-of-object.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(field_index),
                    TNode::<Word32T>::from_t_node_int32_t(zero),
                )),
                if_outofobject,
                GotoHint::None,
            );
            // The field is located in the {object} itself.
            let offset = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_shl(
                            &raw mut (*this).base.base_code_assembler,
                            field_index,
                            CodeAssembler::int32_constant(
                                &raw mut (*this).base.base_code_assembler,
                                TAGGED_SIZE_LOG2 - 1,
                            ),
                        ),
                        CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, JSObject::HEADER_SIZE),
                    )),
                )),
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                result,
                CodeStubAssembler::load_object_field_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            LoadICParameters::receiver_and_lookup_start_object(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    offset,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            // The field is located in the properties backing store of {object}.
            // The {index} is equal to the negated out of property index plus 1.
            bind!(this, if_outofobject);
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_fast_properties(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base_code_assembler,
                                LoadICParameters::receiver_and_lookup_start_object(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        true,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let offset = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_shl(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssembler::int32_sub(&raw mut (*this).base.base_code_assembler, zero, field_index),
                            CodeAssembler::int32_constant(
                                &raw mut (*this).base.base_code_assembler,
                                TAGGED_SIZE_LOG2 - 1,
                            ),
                        ),
                        CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                        ),
                    )),
                )),
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                result,
                CodeStubAssembler::load_object_field_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_array(properties),
                    offset,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        // The field is a Double field, either unboxed in the object on 64-bit
        // architectures, or a mutable HeapNumber.
        bind!(this, if_double);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                field = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                    &raw mut (*this).base.base_code_assembler
                )
            );
            rt::object!(
                loaded_field = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    field as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_outofobject = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            field_index = CodeAssembler::word32_sar(
                &raw mut (*this).base.base_code_assembler,
                field_index,
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 1),
            );
            // Check if field is in-object or out-of-object.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(field_index),
                    TNode::<Word32T>::from_t_node_int32_t(zero),
                )),
                if_outofobject,
                GotoHint::None,
            );
            // The field is located in the {object} itself.
            let offset = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_shl(
                            &raw mut (*this).base.base_code_assembler,
                            field_index,
                            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, TAGGED_SIZE_LOG2),
                        ),
                        CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, JSObject::HEADER_SIZE),
                    )),
                )),
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                field,
                CodeStubAssembler::load_object_field_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            LoadICParameters::receiver_and_lookup_start_object(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    offset,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loaded_field);
            bind!(this, if_outofobject);
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_fast_properties(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base_code_assembler,
                                LoadICParameters::receiver_and_lookup_start_object(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        true,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let offset = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_shl(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssembler::int32_sub(&raw mut (*this).base.base_code_assembler, zero, field_index),
                            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, TAGGED_SIZE_LOG2),
                        ),
                        CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                        ),
                    )),
                )),
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                field,
                CodeStubAssembler::load_object_field_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_array(properties),
                    offset,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loaded_field);
            bind!(this, loaded_field);
            {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
                rt::object!(
                    if_not_double = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            field,
                        )),
                    )),
                    if_not_double,
                    GotoHint::None,
                );
                let double_field = cast_2!(this, TypedCodeAssemblerVariable::<Object>::value(field));
                let field_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, double_field);
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_map(field_map),
                        TNode::<UnionObject>::from_t_node_map_read_only(CodeStubAssembler::heap_number_map_constant(
                            this as *mut CodeStubAssembler,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1259_VALUE.p() }),
                    )),
                    if_not_double,
                    GotoHint::None,
                );
                let value = CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, double_field);
                TypedCodeAssemblerVariable::<Object>::assign(
                    result,
                    TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                        this as *mut CodeStubAssembler,
                        value,
                    )),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, if_not_double);
                TypedCodeAssemblerVariable::<Object>::assign(
                    result,
                    TypedCodeAssemblerVariable::<Object>::value(field),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            }
        }
        bind!(this, done);
        ExitPoint::return_(exit_point, TypedCodeAssemblerVariable::<Object>::value(result));
        bind!(this, no_enum_cache);
    }

    /// LoadIC implementation.
    pub unsafe fn handle_load_ic_handler_case(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        handler: TNode<UnionHeapObject>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: ElementSupport,
        access_mode: LoadAccessMode,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"have_handler".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_822_VALUE.p() }),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_holder = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_any(LazyLoadICParameters::lookup_start_object(p)),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_smi_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(handler, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_smi_handler = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_holder as *mut CodeAssemblerVariable, var_smi_handler as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            try_proto_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            call_code_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            call_getter = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(this as *mut CodeStubAssembler, handler)),
            if_smi_handler,
            try_proto_handler,
            BranchHint::None,
        );
        bind!(this, try_proto_handler);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_or_cleared(
                this as *mut CodeStubAssembler,
                handler,
            )),
            call_getter,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_code(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        handler,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            call_code_handler,
            GotoHint::None,
        );
        Self::handle_load_ic_proto_handler(
            this,
            p,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_data_handler_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                ),
            ),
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
        bind!(this, if_smi_handler);
        Self::handle_load_ic_smi_handler_case(
            this,
            p,
            TypedCodeAssemblerVariable::<Object>::value(var_holder),
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_smi_handler),
                rt::EMPTY.as_ptr(),
            )),
            handler,
            miss,
            exit_point,
            ic_mode,
            on_nonexistent,
            support_elements,
            access_mode,
        );
        bind!(this, call_getter);
        if matches!(access_mode, LoadAccessMode::Has) {
            ExitPoint::return_(
                exit_point,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            let strong_handler = CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                this as *mut CodeStubAssembler,
                handler,
                miss,
            );
            let getter =
                <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_accessor_pair_getter(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_accessor_pair_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base_code_assembler,
                                strong_handler,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // LoadIC case: the receiver is definitely not null or undefined.
            // LoadSuperIC case: the receiver might be anything.
            let mode: ConvertReceiverMode = if LazyLoadICParameters::lookup_start_object(p).to_node_ptr()
                == LazyLoadICParameters::receiver(p).to_node_ptr()
            {
                ConvertReceiverMode::NotNullOrUndefined
            } else {
                ConvertReceiverMode::Any
            };
            ExitPoint::return_(
                exit_point,
                TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_function_context(
                    this as *mut CodeStubAssembler,
                    LazyLoadICParameters::context(p),
                    getter,
                    mode,
                    LazyLoadICParameters::receiver(p),
                )),
            );
        }
        bind!(this, call_code_handler);
        let code_handler = Self::cast_to_code(this, handler);
        ExitPoint::return_call_stub(
            exit_point,
            &LoadWithVectorDescriptor::new().base.base,
            code_handler,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::lookup_start_object(p),
            LazyLoadICParameters::name(p),
            LazyLoadICParameters::slot(p),
            LazyLoadICParameters::vector(p),
        );
    }

    pub unsafe fn cast_to_code(this: *mut Self, code_candidate: TNode<UnionHeapObject>) -> TNode<Code> {
        let mut code = CodeAssembler::trusted_cast::<UnionHeapObject>(
            &raw mut (*this).base.base_code_assembler,
            code_candidate,
            c"Type check below".as_ptr(),
            rt::EMPTY.as_ptr(),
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
        code = CodeStubAssembler::load_code_pointer_from_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_code(code),
            offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32,
        );
        code
    }

    pub unsafe fn handle_load_callback_property(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        holder: TNode<JSObject>,
        handler_word: TNode<Word32T>,
        exit_point: *mut ExitPoint,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"native_data_property_load".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_675_VALUE.p() }),
            ),
        );
        let descriptor = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                10,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_10::MASK_U32 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let accessor_info = <CodeAssemblerCheckedNode<Object, true>>::to_accessor_info_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                Self::load_descriptor_value(
                    this,
                    CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_js_object(holder),
                    ),
                    descriptor,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        ExitPoint::return_call_builtin_builtin::<Object, AccessorInfo, JSObject>(
            exit_point,
            builtin::CallApiGetter,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::name(p),
            accessor_info,
            holder,
        );
    }

    pub unsafe fn handle_load_accessor(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        function_template_info: TNode<FunctionTemplateInfo>,
        handler_word: TNode<Word32T>,
        handler: TNode<DataHandler>,
        handler_kind: TNode<Uint32T>,
        exit_point: *mut ExitPoint,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"api_getter".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1559_VALUE.p() }),
            ),
        );
        let maybe_context = Self::load_handler_data_field(this, handler, 2);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_not_cleared(this as *mut CodeStubAssembler, maybe_context),
        );
        let context =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_native_context_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak(this as *mut CodeStubAssembler, maybe_context),
                rt::EMPTY.as_ptr(),
            ));
        let argc = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0);
        let caller_context = LazyLoadICParameters::context(p);
        ExitPoint::return_(
            exit_point,
            CodeAssembler::call_builtin_t_node_builtin::<
                Int32T,
                Context,
                FunctionTemplateInfo,
                UnionHeapNumberBigInt,
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                builtin::CallApiCallbackGeneric,
                TNode::<Object>::from_t_node_native_context(context),
                argc,
                caller_context,
                function_template_info,
                LazyLoadICParameters::receiver(p),
            ),
        );
    }

    pub unsafe fn handle_load_field(
        this: *mut Self,
        mut holder: TNode<JSObject>,
        handler_word: TNode<Word32T>,
        var_double_value: *mut TypedCodeAssemblerVariable<Float64T>,
        rebox_double: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadField".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_477_VALUE.p() }),
            ),
        );
        let offset_in_words = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                11,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_11::MASK_U32 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let offset = CodeAssembler::int_ptr_mul(
            &raw mut (*this).base.base_code_assembler,
            offset_in_words,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, TAGGED_SIZE as isize),
        );
        let is_inobject = CodeStubAssembler::is_set_word32::<{ BitFieldBool17::MASK_BOOL }>(
            this as *mut CodeStubAssembler,
            handler_word,
        );
        let property_storage: TNode<HeapObject> = {
            rt::temp!(t, function_2<TNode<HeapObject>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<HeapObject>>::construct::<AccessorAssemblerHandleLoadFieldClosure_2>(
                t.p(),
                AccessorAssemblerHandleLoadFieldClosure_2 { holder: &raw mut holder },
            );
            CodeStubAssembler::select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                this as *mut CodeStubAssembler,
                is_inobject,
                t.live(),
                {
                    function_2::<TNode<HeapObject>>::construct::<AccessorAssemblerHandleLoadFieldClosure>(
                        t_2.p(),
                        AccessorAssemblerHandleLoadFieldClosure { this_: this, holder: &raw mut holder },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        rt::object!(
            is_double = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let value =
            CodeStubAssembler::load_object_field_int_ptr_t(this as *mut CodeStubAssembler, property_storage, offset);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool18::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                handler_word,
            )),
            is_double,
            GotoHint::None,
        );
        ExitPoint::return_(exit_point, value);
        bind!(this, is_double);
        // This is not an "old" Smi value from before a Smi->Double transition.
        // Rather, it's possible that since the last update of this IC, the Double
        // field transitioned to a Tagged field, and was then assigned a Smi.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                cast_2!(this, value),
            )),
            miss,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_double_value,
            CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, cast_2!(this, value)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, rebox_double);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleLoadFieldClosure_2 {
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssemblerHandleLoadFieldClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> { *(*this).holder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleLoadFieldClosure {
    pub this_: *mut AccessorAssembler,
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssemblerHandleLoadFieldClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::load_fast_properties(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<JSReceiver>::from_t_node_js_object(*(*this).holder),
            true,
        )
    }
}

impl Call<TNode<JSObject>, 0> for AccessorAssemblerHandleLoadFieldClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSObject> { AccessorAssemblerHandleLoadFieldClosure_2::call(this) }
}

impl Call<TNode<HeapObject>, 0> for AccessorAssemblerHandleLoadFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> { AccessorAssemblerHandleLoadFieldClosure::call(this) }
}

impl AccessorAssembler {
    pub unsafe fn load_descriptor_value(
        this: *mut Self,
        map: TNode<Map>,
        descriptor_entry: TNode<IntPtrT>,
    ) -> TNode<Object> {
        <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
            UnionHeapObject,
        >(
            &raw mut (*this).base.base_code_assembler,
            Self::load_descriptor_value_or_field_type(this, map, descriptor_entry),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn load_descriptor_value_or_field_type(
        this: *mut Self,
        map: TNode<Map>,
        descriptor_entry: TNode<IntPtrT>,
    ) -> TNode<UnionHeapObject> {
        let descriptors = CodeStubAssembler::load_map_descriptors(this as *mut CodeStubAssembler, map);
        CodeStubAssembler::load_field_type_by_descriptor_entry(
            this as *mut CodeStubAssembler,
            descriptors,
            descriptor_entry,
        )
    }

    pub unsafe fn handle_load_ic_smi_handler_case(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        holder: TNode<Object>,
        smi_handler: TNode<Smi>,
        handler: TNode<UnionHeapObject>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: ElementSupport,
        access_mode: LoadAccessMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_double_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            rebox_double = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_double_value as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let handler_word = CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, smi_handler);
        let handler_kind =
            CodeStubAssembler::decode_word32::<
                { BIT_FIELD_SHIFT_0 },
                { BitFieldLoadHandlerKind::MASK_LOAD_HANDLER_KIND },
            >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_int32_t(handler_word));
        if matches!(support_elements, ElementSupport::SupportElements) {
            rt::object!(
                if_element = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_transition = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_indexed_string = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_property = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_hole = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                unimplemented_elements_kind = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_oob = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                try_string_to_array_index = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                emit_element_load = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_intptr_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        LoadHandlerKind::Element as i32,
                    )),
                )),
                if_element,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        LoadHandlerKind::ElementWithTransition as i32,
                    )),
                )),
                if_transition,
                GotoHint::None,
            );
            if matches!(access_mode, LoadAccessMode::Has) {
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_property);
            } else {
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            LoadHandlerKind::IndexedString as i32,
                        )),
                    )),
                    if_indexed_string,
                    if_property,
                    BranchHint::None,
                );
            }
            bind!(this, if_element);
            {
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"element_load".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1969_VALUE.p() }),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Int32T>,
                    var_instance_type = TypedCodeAssemblerVariable::<Int32T>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                let intptr_index = CodeStubAssembler::try_to_intptr(
                    this as *mut CodeStubAssembler,
                    LazyLoadICParameters::name(p),
                    try_string_to_array_index,
                    var_instance_type,
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(var_intptr_index, intptr_index);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, emit_element_load);
                bind!(this, try_string_to_array_index);
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Int32T>::value(var_instance_type),
                    )),
                    miss,
                    GotoHint::None,
                );
                let function = CodeAssembler::external_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ExternalReference::string_to_array_index_function(),
                );
                let result = CodeAssembler::unchecked_cast::<Int32T>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::call_c_function_machine_type_optional::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        function.to_node_ptr(),
                        optional::<MachineType>::from_v(MachineType::Int32()),
                        make_pair::<MachineType, TNode<Object>>(
                            MachineType::AnyTagged(),
                            LazyLoadICParameters::name(p),
                        ),
                    ),
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            -1,
                        )),
                        TNode::<Word32T>::from_t_node_int32_t(result),
                    )),
                    miss,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_intptr_index,
                    CodeAssembler::change_int32_to_int_ptr(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(result),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, emit_element_load);
                bind!(this, emit_element_load);
                let is_jsarray_condition = CodeStubAssembler::is_set_word32::<{ BitFieldBool7U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                );
                let elements_kind = CodeStubAssembler::decode_word32::<
                    { BIT_FIELD_SHIFT_9 },
                    { BitFieldElementsKind9::MASK_ELEMENTS_KIND },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                );
                Self::emit_element_load(
                    this,
                    cast_2!(this, holder),
                    TNode::<Word32T>::from_t_node_uint32_t(elements_kind),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_intptr_index),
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
            bind!(this, if_transition);
            let elements_kind = CodeStubAssembler::decode_word32::<
                { BIT_FIELD_SHIFT_9 },
                { BitFieldElementsKind9::MASK_ELEMENTS_KIND },
            >(
                this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_int32_t(handler_word)
            );
            CodeAssembler::call_runtime_function_id::<UnionHeapNumberBigInt, Smi, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::TransitionElementsKindWithKind,
                TNode::<Object>::from_t_node_context(LazyLoadICParameters::context(p)),
                LazyLoadICParameters::receiver(p),
                CodeStubAssembler::smi_from_uint32(this as *mut CodeStubAssembler, elements_kind),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_element);
            bind!(this, unimplemented_elements_kind);
            // Smi handlers should only be installed for supported elements kinds.
            // Crash if we get here.
            CodeAssembler::debug_break(&raw mut (*this).base.base_code_assembler);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, miss);
            bind!(this, if_oob);
            {
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"out of bounds elements access".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_491_VALUE.p() }),
                    ),
                );
                rt::object!(
                    return_undefined = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                // Check if we're allowed to handle OOB accesses.
                let allow_out_of_bounds = CodeStubAssembler::is_set_word32::<{ BitFieldBool6U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(allow_out_of_bounds),
                    miss,
                    GotoHint::None,
                );
                // Negative indices aren't valid array indices (according to
                // the ECMA_SCRIPT specification), and are stored as properties
                // in V8, not elements. So we cannot handle them here, except
                // in case of typed arrays, where integer indexed properties
                // aren't looked up in the prototype chain.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array(
                        this as *mut CodeStubAssembler,
                        cast_2!(this, holder),
                    )),
                    return_undefined,
                    GotoHint::None,
                );
                if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than_or_equal(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                                var_intptr_index,
                            )),
                            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                                &raw mut (*this).base.base_code_assembler,
                                JSObject::MAX_ELEMENT_INDEX as isize,
                            )),
                        )),
                        miss,
                        GotoHint::None,
                    );
                } else {
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                                var_intptr_index,
                            )),
                            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                                &raw mut (*this).base.base_code_assembler,
                                0,
                            )),
                        )),
                        miss,
                        GotoHint::None,
                    );
                }
                // For all other receivers we need to check that the prototype chain
                // doesn't contain any elements.
                Self::branch_if_prototypes_have_no_elements(
                    this,
                    CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, holder)),
                    return_undefined,
                    miss,
                );
                bind!(this, return_undefined);
                ExitPoint::return_(
                    exit_point,
                    if matches!(access_mode, LoadAccessMode::Has) {
                        TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                            this as *mut CodeStubAssembler,
                        ))
                    } else {
                        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                            this as *mut CodeStubAssembler,
                        ))
                    },
                );
            }
            bind!(this, if_hole);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"read hole and convert to undefined".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool8U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_no_elements_protector_cell_invalid(
                    this as *mut CodeStubAssembler,
                )),
                miss,
                GotoHint::None,
            );
            ExitPoint::return_(
                exit_point,
                if matches!(access_mode, LoadAccessMode::Has) {
                    TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                        this as *mut CodeStubAssembler,
                    ))
                } else {
                    TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        this as *mut CodeStubAssembler,
                    ))
                },
            );
            if !matches!(access_mode, LoadAccessMode::Has) {
                bind!(this, if_indexed_string);
                {
                    rt::object!(
                        if_oob_string = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::Deferred
                        )
                    );
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"indexed string".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_955_VALUE.p() }),
                        ),
                    );
                    let string_holder =
                        <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ));
                    let index = CodeStubAssembler::try_to_intptr(
                        this as *mut CodeStubAssembler,
                        LazyLoadICParameters::name(p),
                        miss,
                        std::ptr::null_mut::<TypedCodeAssemblerVariable<Int32T>>(),
                    );
                    let length = CodeAssembler::unsigned_word_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::load_string_length_as_word(
                            this as *mut CodeStubAssembler,
                            string_holder,
                        )),
                    );
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than_or_equal(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(index),
                            TNode::<WordT>::from_t_node_uint_ptr_t(length),
                        )),
                        if_oob_string,
                        GotoHint::None,
                    );
                    let code = CodeStubAssembler::string_char_code_at(
                        this as *mut CodeStubAssembler,
                        string_holder,
                        CodeAssembler::unsigned_word_t(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(index),
                        ),
                    );
                    let result =
                        CodeStubAssembler::string_from_single_char_code_uint16_t(this as *mut CodeStubAssembler, code);
                    CodeAssembler::return_(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Object>::from_t_node_string(result),
                    );
                    bind!(this, if_oob_string);
                    if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
                        // Indices >= 4294967295 are stored as named properties; handle them
                        // in the runtime.
                        CodeAssembler::goto_if_not(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than_or_equal(
                                &raw mut (*this).base.base_code_assembler,
                                TNode::<WordT>::from_t_node_int_ptr_t(index),
                                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                                    &raw mut (*this).base.base_code_assembler,
                                    JSObject::MAX_ELEMENT_INDEX as isize,
                                )),
                            )),
                            miss,
                            GotoHint::None,
                        );
                    } else {
                        CodeAssembler::goto_if(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                                &raw mut (*this).base.base_code_assembler,
                                TNode::<WordT>::from_t_node_int_ptr_t(index),
                                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                                    &raw mut (*this).base.base_code_assembler,
                                    0,
                                )),
                            )),
                            miss,
                            GotoHint::None,
                        );
                    }
                    let allow_out_of_bounds = CodeStubAssembler::is_set_word32::<{ BitFieldBool6U32::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(handler_word),
                    );
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(allow_out_of_bounds),
                        miss,
                        GotoHint::None,
                    );
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_no_elements_protector_cell_invalid(
                            this as *mut CodeStubAssembler,
                        )),
                        miss,
                        GotoHint::None,
                    );
                    CodeAssembler::return_(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                }
            }
            bind!(this, if_property);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"property_load".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_42_VALUE.p() }),
                ),
            );
        }
        if matches!(access_mode, LoadAccessMode::Has) {
            Self::handle_load_ic_smi_handler_has_named_case(this, p, holder, handler_kind, miss, exit_point, ic_mode);
        } else {
            Self::handle_load_ic_smi_handler_load_named_case(
                this,
                p,
                holder,
                handler_kind,
                TNode::<Word32T>::from_t_node_int32_t(handler_word),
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

    pub unsafe fn handle_load_ic_smi_handler_load_named_case(
        this: *mut Self,
        mut p: *const LazyLoadICParameters,
        mut holder: TNode<Object>,
        handler_kind: TNode<Uint32T>,
        handler_word: TNode<Word32T>,
        rebox_double: *mut CodeAssemblerLabel,
        var_double_value: *mut TypedCodeAssemblerVariable<Float64T>,
        handler: TNode<UnionHeapObject>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        mut ic_mode: ICMode,
        on_nonexistent: OnNonExistent,
        support_elements: ElementSupport,
    ) {
        rt::object!(
            constant = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            field = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            normal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            interceptor = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            nonexistent = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            accessor = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            global = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            module_export = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            proxy = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            native_data_property = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            api_getter = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Field as i32,
                )),
            )),
            field,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::ConstantFromPrototype as i32,
                )),
            )),
            constant,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::NonExistent as i32,
                )),
            )),
            nonexistent,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Normal as i32,
                )),
            )),
            normal,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::AccessorFromPrototype as i32,
                )),
            )),
            accessor,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::NativeDataProperty as i32,
                )),
            )),
            native_data_property,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::ApiGetter as i32,
                )),
            )),
            api_getter,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Global as i32,
                )),
            )),
            global,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Slow as i32,
                )),
            )),
            slow,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Proxy as i32,
                )),
            )),
            proxy,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::ModuleExport as i32,
                )),
            )),
            module_export,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Interceptor as i32,
                )),
            )),
            interceptor,
            generic,
            BranchHint::None,
        );
        bind!(this, field);
        Self::handle_load_field(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            handler_word,
            var_double_value,
            rebox_double,
            miss,
            exit_point,
        );
        bind!(this, nonexistent);
        // This is a handler for a load of a non-existent value.
        if matches!(on_nonexistent, OnNonExistent::ThrowReferenceError) {
            ExitPoint::return_call_runtime_context(
                exit_point,
                FunctionId::ThrowReferenceError,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::name(p),
            );
        } else {
            ExitPoint::return_(
                exit_point,
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        bind!(this, constant);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"constant_load".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1721_VALUE.p() }),
            ),
        );
        ExitPoint::return_(exit_point, holder);
        bind!(this, normal);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"load_normal".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1419_VALUE.p() }),
                ),
            );
            let properties = CodeStubAssembler::load_slow_properties(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                found = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                lookup = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let mut encoding = BitFieldLoadHandlerKind::encode_load_handler_kind(LoadHandlerKind::Normal);
            encoding = BitFieldU32_7_23::update_u32_u32::<
                { BitFieldU32_7_23::MASK_U32 },
                { BitFieldU32_7_23::MAX },
                { BIT_FIELD_SHIFT_7 },
            >(encoding, BitFieldU32_7_23::MAX);
            let max_normal_handler =
                CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, encoding);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    handler_word,
                    TNode::<Word32T>::from_t_node_uint32_t(max_normal_handler),
                )),
                lookup,
                GotoHint::None,
            );
            let index = CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_7 }, { BitFieldU32_7_23::MASK_U32 }>(
                this as *mut CodeStubAssembler,
                handler_word,
            );
            let index_ptr = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(index),
                )),
            );
            let element_index = CodeStubAssembler::entry_to_index::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            >(this as *mut CodeStubAssembler, index_ptr);
            let properties_length = CodeStubAssembler::load_fixed_array_base_length(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_fixed_array_base_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(element_index),
                    TNode::<WordT>::from_t_node_int_ptr_t(properties_length),
                )),
                lookup,
                GotoHint::None,
            );
            let key = CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    properties,
                    rt::EMPTY.as_ptr(),
                )),
                element_index,
                0,
                CheckBounds::Always,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(key),
                    TNode::<UnionObject>::from_t_node_object(LazyLoadICParameters::name(p)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_824_VALUE.p() }),
                )),
                lookup,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(var_name_index, element_index);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, found);
            bind!(this, lookup);
            CodeStubAssembler::name_dictionary_lookup::<
                NameDictionary,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            >(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    LazyLoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                found,
                var_name_index,
                miss,
                LookupMode::FindExisting,
            );
            bind!(this, found);
            {
                rt::object!(
                    TypedCodeAssemblerVariable<Uint32T>,
                    var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Object>,
                    var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                CodeStubAssembler::load_property_from_dictionary_name_dictionary(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    var_details,
                    var_value,
                );
                let expected_receiver_mode: ExpectedReceiverMode = if LazyLoadICParameters::is_load_super_ic(p) {
                    ExpectedReceiverMode::ExpectingAnyReceiver
                } else {
                    ExpectedReceiverMode::ExpectingJSReceiver
                };
                let value = CodeStubAssembler::call_getter_if_accessor_and_bailout_on_lazy_closures(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                    optional::<TNode<JSReceiver>>::from_v_checked_node::<Object>(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    )),
                    TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
                    LazyLoadICParameters::context(p),
                    LazyLoadICParameters::receiver(p),
                    expected_receiver_mode,
                    LazyLoadICParameters::name(p),
                    miss,
                    GetOwnPropertyMode::CallJSGetterDontUseCachedName,
                );
                ExitPoint::return_(exit_point, value);
            }
        }
        bind!(this, accessor);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"accessor_load".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1042_VALUE.p() }),
            ),
        );
        // The "holder" slot (data1) in the from-prototype LoadHandler is instead
        // directly the getter function.
        let getter = cast_2!(this, holder);
        ExitPoint::return_(
            exit_point,
            TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_2::<HeapObject>(
                this as *mut CodeStubAssembler,
                LazyLoadICParameters::context(p),
                getter,
                LazyLoadICParameters::receiver(p),
            )),
        );
        bind!(this, native_data_property);
        Self::handle_load_callback_property(
            this,
            p,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            handler_word,
            exit_point,
        );
        bind!(this, api_getter);
        if LazyLoadICParameters::receiver(p).to_node_ptr() != LazyLoadICParameters::lookup_start_object(p).to_node_ptr()
        {
            // Force super ICs using API getters into the slow path, so that we get
            // the correct receiver checks.
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, slow);
        } else {
            Self::handle_load_accessor(
                this,
                p,
                <CodeAssemblerCheckedNode<Object, true>>::to_function_template_info_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                handler_word,
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_data_handler_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        handler,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                handler_kind,
                exit_point,
            );
        }
        bind!(this, proxy);
        {
            // TODO(mythria): LoadGlobals don't use this path. LoadGlobals need special
            // handling with proxies which is currently not supported by builtins. So
            // for such cases, we should install a slow path and never reach here. Fix
            // it to not generate this for LoadGlobals.
            rt::object!(
                slow_proxy = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    handler,
                )),
                slow_proxy,
                GotoHint::None,
            );
            let handler_object = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        handler_object,
                    )),
                    TNode::<UnionObject>::from_t_node_map_read_only(CodeStubAssembler::load_handler5_map_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1689_VALUE.p() }),
                )),
                slow_proxy,
                GotoHint::None,
            );
            let data_handler = <CodeAssemblerCheckedNode<HeapObject, true>>::to_data_handler_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    handler_object,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let proxy_obj = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_proxy_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    LazyLoadICParameters::lookup_start_object(p),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let result = CodeAssembler::call_builtin_t_node_builtin::<
                JSProxy,
                Object,
                UnionHeapNumberBigInt,
                DataHandler,
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                builtin::ProxyGetPropertyFastPath,
                TNode::<Object>::from_t_node_context(LazyLoadICParameters::context(p)),
                proxy_obj,
                LazyLoadICParameters::name(p),
                LazyLoadICParameters::receiver(p),
                data_handler,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(result),
                    TNode::<UnionObject>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1181_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            ExitPoint::return_(exit_point, result);
            bind!(this, slow_proxy);
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_index = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_unique_name = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                to_name_failed = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            if matches!(support_elements, ElementSupport::SupportElements) {
                CodeStubAssembler::try_to_name(
                    this as *mut CodeStubAssembler,
                    LazyLoadICParameters::name(p),
                    if_index,
                    var_index,
                    if_unique_name,
                    var_unique,
                    to_name_failed,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                );
                bind!(this, if_unique_name);
                ExitPoint::return_call_builtin::<Object, Name, UnionHeapNumberBigInt, Smi>(
                    exit_point,
                    builtin::ProxyGetProperty,
                    LazyLoadICParameters::context(p),
                    holder,
                    TypedCodeAssemblerVariable::<Name>::value(var_unique),
                    LazyLoadICParameters::receiver(p),
                    CodeAssembler::smi_constant_on_non_existent(
                        &raw mut (*this).base.base_code_assembler,
                        on_nonexistent,
                    ),
                );
                bind!(this, if_index);
                // TODO(mslekova): introduce try_to_name that doesn't try to compute
                // the intptr index value
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, to_name_failed);
                bind!(this, to_name_failed);
                // TODO(duongn): use GetPropertyWithReceiver builtin once
                // |lookup_element_in_holder| supports elements.
                ExitPoint::return_call_runtime_js_any(
                    exit_point,
                    FunctionId::GetPropertyWithReceiver,
                    LazyLoadICParameters::context(p),
                    holder,
                    LazyLoadICParameters::name(p),
                    LazyLoadICParameters::receiver(p),
                    CodeAssembler::smi_constant_on_non_existent(
                        &raw mut (*this).base.base_code_assembler,
                        on_nonexistent,
                    ),
                );
            } else {
                ExitPoint::return_call_builtin::<Object, Object, UnionHeapNumberBigInt, Smi>(
                    exit_point,
                    builtin::ProxyGetProperty,
                    LazyLoadICParameters::context(p),
                    holder,
                    LazyLoadICParameters::name(p),
                    LazyLoadICParameters::receiver(p),
                    CodeAssembler::smi_constant_on_non_existent(
                        &raw mut (*this).base.base_code_assembler,
                        on_nonexistent,
                    ),
                );
            }
        }
        bind!(this, global);
        // Ensure the property cell doesn't contain the hole.
        let value = TorqueGeneratedExportedMacrosAssembler::LoadPropertyCellValue(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_property_cell_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_property_cell_hole(
                this as *mut CodeStubAssembler,
                value,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1061_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let details = CodeAssembler::unsigned(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                this as *mut CodeStubAssembler,
                cast_2!(this, holder),
                offset_of!(PropertyCell, property_details_raw) as i32,
            )),
        );
        let expected_receiver_mode: ExpectedReceiverMode = if LazyLoadICParameters::is_load_super_ic(p) {
            ExpectedReceiverMode::ExpectingAnyReceiver
        } else {
            ExpectedReceiverMode::ExpectingJSReceiver
        };
        ExitPoint::return_(
            exit_point,
            CodeStubAssembler::call_getter_if_accessor_and_bailout_on_lazy_closures(
                this as *mut CodeStubAssembler,
                value,
                optional::<TNode<JSReceiver>>::from_nullopt_t(NULLOPT),
                details,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::receiver(p),
                expected_receiver_mode,
                LazyLoadICParameters::name(p),
                miss,
                GetOwnPropertyMode::CallJSGetterDontUseCachedName,
            ),
        );
        bind!(this, interceptor);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"load_interceptor".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2026_VALUE.p() }),
                ),
            );
            rt::object!(
                if_not_intercepted = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let interceptor_info = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_interceptor_info_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    Self::load_handler_data_field(
                        this,
                        <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_data_handler_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                                &raw mut (*this).base.base_code_assembler,
                                handler,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        2,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // Handlers for interceptors are always complex even when holder is a
            // lookup start object because we are interested in caching interceptor
            // info in the data handler.
            let the_holder: TNode<Object> = {
                rt::temp!(t, function_2<TNode<Object>>);
                rt::temp!(t_2, function_2<TNode<Object>>);
                CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_null(
                        this as *mut CodeStubAssembler,
                        holder,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_767_VALUE.p() }),
                    ),
                    {
                        function_2::<TNode<Object>>::construct::<
                            AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure,
                        >(
                            t.p(),
                            AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure {
                                ic_mode: &raw mut ic_mode,
                                p: &raw mut p,
                            },
                        );
                        t.live()
                    },
                    {
                        function_2::<TNode<Object>>::construct::<
                            AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2,
                        >(
                            t_2.p(),
                            AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2 { holder: &raw mut holder },
                        );
                        t_2.live()
                    },
                    BranchHint::None,
                )
            };
            let result = CodeAssembler::call_builtin_t_node_object::<Object, InterceptorInfo, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::CallNamedInterceptorGetter,
                TNode::<Object>::from_t_node_context(LazyLoadICParameters::context(p)),
                LazyLoadICParameters::name(p),
                interceptor_info,
                the_holder,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_not_intercepted_sentinel(
                    this as *mut CodeStubAssembler,
                    result,
                )),
                if_not_intercepted,
                GotoHint::None,
            );
            ExitPoint::return_(exit_point, result);
            bind!(this, if_not_intercepted);
            {
                rt::object!(
                    if_masking = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_non_masking = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let non_masking = CodeStubAssembler::is_set_word32::<{ BitFieldBool6U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    handler_word,
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(non_masking),
                    if_non_masking,
                    if_masking,
                    BranchHint::None,
                );
                bind!(this, if_non_masking);
                // The lookup is over, property was not found.
                if matches!(on_nonexistent, OnNonExistent::ThrowReferenceError) {
                    ExitPoint::return_call_runtime_context(
                        exit_point,
                        FunctionId::ThrowReferenceError,
                        LazyLoadICParameters::context(p),
                        LazyLoadICParameters::name(p),
                    );
                } else {
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                }
                bind!(this, if_masking);
                // Proceed lookup past interceptor.
                ExitPoint::return_call_runtime_object(
                    exit_point,
                    FunctionId::LoadPropertyPastInterceptor,
                    LazyLoadICParameters::context(p),
                    LazyLoadICParameters::name(p),
                    LazyLoadICParameters::receiver(p),
                    the_holder,
                    interceptor_info,
                    LazyLoadICParameters::slot(p),
                    LazyLoadICParameters::vector(p),
                );
            }
        }
        bind!(this, slow);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"load_slow".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_967_VALUE.p() }),
            ),
        );
        if matches!(ic_mode, ICMode::GlobalIC) {
            ExitPoint::return_call_runtime_t_node_function_id::<Object, TaggedIndex, HeapObject>(
                exit_point,
                FunctionId::LoadGlobalIC_Slow,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::name(p),
                LazyLoadICParameters::slot(p),
                LazyLoadICParameters::vector(p),
            );
        } else {
            ExitPoint::return_call_runtime_t_node_function_id::<UnionHeapNumberBigInt, Object, UnionHeapNumberBigInt>(
                exit_point,
                FunctionId::GetProperty,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::lookup_start_object(p),
                LazyLoadICParameters::name(p),
                LazyLoadICParameters::receiver(p),
            );
        }
        bind!(this, generic);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"load_generic".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1187_VALUE.p() }),
            ),
        );
        ExitPoint::return_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, HeapObject>(
            exit_point,
            builtin::KeyedLoadIC_Megamorphic,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::receiver(p),
            LazyLoadICParameters::name(p),
            LazyLoadICParameters::slot(p),
            LazyLoadICParameters::vector(p),
        );
        bind!(this, module_export);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"module export".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_752_VALUE.p() }),
                ),
            );
            let index = CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                25,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_25::MASK_U32 },
            >(this as *mut CodeStubAssembler, handler_word);
            let module = CodeStubAssembler::load_object_field_module(
                this as *mut CodeStubAssembler,
                cast_2!(this, holder),
                offset_of!(JSModuleNamespace, module) as i32,
            );
            let exports = CodeStubAssembler::load_object_field_object_hash_table(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_module(module),
                offset_of!(Module, exports) as i32,
            );
            let cell =
                <CodeAssemblerCheckedNode<Object, true>>::to_cell_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_fixed_array_element_t_node_uint_ptr_t(
                        this as *mut CodeStubAssembler,
                        TNode::<FixedArray>::from_t_node_object_hash_table(exports),
                        index,
                        0,
                        CheckBounds::Always,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // The handler is only installed for exports that exist.
            let value = CodeStubAssembler::load_cell_value(this as *mut CodeStubAssembler, cell);
            rt::object!(
                is_the_hole = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_tdz_hole(
                    this as *mut CodeStubAssembler,
                    value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1830_VALUE.p() }),
                )),
                is_the_hole,
                GotoHint::None,
            );
            ExitPoint::return_(exit_point, value);
            bind!(this, is_the_hole);
            ExitPoint::return_call_runtime_context(
                exit_point,
                FunctionId::ThrowReferenceError,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::name(p),
            );
        }
        bind!(this, rebox_double);
        ExitPoint::return_(
            exit_point,
            TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Float64T>::value(var_double_value),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure {
    pub ic_mode: *mut ICMode,
    pub p: *mut *const LazyLoadICParameters,
}

impl AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        if matches!(*(*this).ic_mode, ICMode::GlobalIC) {
            // In case of LoadGlobalIC the lookup start object is JSGlobalObject
            // and receiver is JSGlobalProxy, so instead of loading the global
            // proxy from the former we just use the latter.
            TNode::<Object>::from_t_node_js_any(LazyLoadICParameters::receiver(*(*this).p))
        } else {
            TNode::<Object>::from_t_node_js_any(LazyLoadICParameters::lookup_start_object(*(*this).p))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2 {
    pub holder: *mut TNode<Object>,
}

impl AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).holder }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure::call(this)
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerHandleLoadICSmiHandlerLoadNamedCaseClosure_2::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn handle_load_ic_smi_handler_has_named_case(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        holder: TNode<Object>,
        handler_kind: TNode<Uint32T>,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: ICMode,
    ) {
        rt::object!(
            return_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_lookup = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            normal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            global = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Field as i32,
                )),
            )),
            return_true,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::ConstantFromPrototype as i32,
                )),
            )),
            return_true,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::NonExistent as i32,
                )),
            )),
            return_false,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Normal as i32,
                )),
            )),
            normal,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::AccessorFromPrototype as i32,
                )),
            )),
            return_true,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::NativeDataProperty as i32,
                )),
            )),
            return_true,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::ApiGetter as i32,
                )),
            )),
            return_true,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Slow as i32,
                )),
            )),
            slow,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    LoadHandlerKind::Global as i32,
                )),
            )),
            global,
            return_lookup,
            BranchHint::None,
        );
        bind!(this, return_true);
        ExitPoint::return_(
            exit_point,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, return_false);
        ExitPoint::return_(
            exit_point,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, return_lookup);
        ExitPoint::return_call_builtin_context::<UnionHeapNumberBigInt, Object>(
            exit_point,
            builtin::HasProperty,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::receiver(p),
            LazyLoadICParameters::name(p),
        );
        bind!(this, normal);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"has_normal".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1957_VALUE.p() }),
                ),
            );
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_slow_properties(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<Object>(
                                &raw mut (*this).base.base_code_assembler,
                                holder,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                found = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeStubAssembler::name_dictionary_lookup::<
                NameDictionary,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            >(
                this as *mut CodeStubAssembler,
                properties,
                <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    LazyLoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                found,
                var_name_index,
                miss,
                LookupMode::FindExisting,
            );
            bind!(this, found);
            ExitPoint::return_(
                exit_point,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        bind!(this, global);
        // Ensure the property cell doesn't contain the hole.
        let value = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            cast_2!(this, holder),
            offset_of!(PropertyCell, value) as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_property_cell_hole(
                this as *mut CodeStubAssembler,
                value,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_241_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        ExitPoint::return_(
            exit_point,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, slow);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"load_slow".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_788_VALUE.p() }),
            ),
        );
        if matches!(ic_mode, ICMode::GlobalIC) {
            ExitPoint::return_call_runtime_t_node_function_id::<Object, TaggedIndex, HeapObject>(
                exit_point,
                FunctionId::LoadGlobalIC_Slow,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::name(p),
                LazyLoadICParameters::slot(p),
                LazyLoadICParameters::vector(p),
            );
        } else {
            ExitPoint::return_call_runtime_function_id(
                exit_point,
                FunctionId::HasProperty,
                LazyLoadICParameters::context(p),
                LazyLoadICParameters::receiver(p),
                LazyLoadICParameters::name(p),
            );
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
        this: *mut Self,
        p: *const LazyLoadICParameters,
        handler: TNode<DataHandler>,
        on_code_handler: *const function_88,
        on_found_on_lookup_start_object: *const function_93,
        miss: *mut CodeAssemblerLabel,
        ic_mode: ICMode,
    ) -> TNode<Object> {
        //
        // Check prototype validity cell.
        //
        let maybe_validity_cell = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(LoadHandler, base.validity_cell) as i32,
        );
        let validity_cell_value = Self::check_prototype_validity_cell(this, maybe_validity_cell, miss);
        // check_prototype_validity_cell guarantees that the returned value is not
        // a cleared weak reference value.
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(LoadHandler, base.smi_handler) as i32,
        );
        if function_88::to_bool(on_code_handler) {
            rt::object!(
                if_smi_handler = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(smi_or_code_handler),
                )),
                if_smi_handler,
                GotoHint::None,
            );
            let code = Self::cast_to_code(this, TNode::<UnionHeapObject>::from_t_node_object(smi_or_code_handler));
            function_88::call(on_code_handler, code);
            bind!(this, if_smi_handler);
        }
        let handler_flags = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                smi_or_code_handler,
                rt::EMPTY.as_ptr(),
            )),
        );
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (BitFieldBool5U32::MASK_BOOL | BitFieldBool4U32::MASK_BOOL) as i32;
        if !matches!(ic_mode, ICMode::GlobalIC) {
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_do_access_check = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_lookup_on_lookup_start_object = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_clear_word(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(handler_flags),
                    mask as u32,
                )),
                done,
                GotoHint::None,
            );
            // Only one of the bits can be set at a time.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(handler_flags),
                )),
                if_do_access_check,
                if_lookup_on_lookup_start_object,
                BranchHint::None,
            );
            bind!(this, if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context = <CodeAssemblerCheckedNode<HeapObject, true>>::to_native_context_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak(this as *mut CodeStubAssembler, validity_cell_value),
                    rt::EMPTY.as_ptr(),
                ),
            );
            Self::emit_access_check(
                this,
                expected_native_context,
                LazyLoadICParameters::context(p),
                TNode::<Object>::from_t_node_js_any(LazyLoadICParameters::lookup_start_object(p)),
                done,
                miss,
            );
            bind!(this, if_lookup_on_lookup_start_object);
            {
                // Dictionary lookup on lookup start object is not necessary for
                // Load/StoreGlobalIC (which is the only case when the
                // lookup_start_object can be a JSGlobalObject) because prototype
                // validity cell check already guards modifications of the global
                // object.
                let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::load_slow_properties(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_receiver_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                    &raw mut (*this).base.base_code_assembler,
                                    LazyLoadICParameters::lookup_start_object(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    found = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        var_name_index as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::name_dictionary_lookup::<
                    NameDictionary,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                >(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            LazyLoadICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    found,
                    var_name_index,
                    done,
                    LookupMode::FindExisting,
                );
                bind!(this, found);
                if function_93::to_bool(on_found_on_lookup_start_object) {
                    function_93::call(
                        on_found_on_lookup_start_object,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                } else {
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, miss);
                }
            }
            bind!(this, done);
        }
        smi_or_code_handler
    }

    pub unsafe fn handle_proto_handler_store_handler(
        this: *mut Self,
        p: *const StoreICParameters,
        handler: TNode<DataHandler>,
        on_code_handler: *const function_88,
        on_found_on_lookup_start_object: *const function_93,
        miss: *mut CodeAssemblerLabel,
        ic_mode: ICMode,
    ) -> TNode<Object> {
        //
        // Check prototype validity cell.
        //
        let maybe_validity_cell = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(StoreHandler, base.validity_cell) as i32,
        );
        let validity_cell_value = Self::check_prototype_validity_cell(this, maybe_validity_cell, miss);
        // check_prototype_validity_cell guarantees that the returned value is not
        // a cleared weak reference value.
        //
        // Check smi handler bits.
        //
        let smi_or_code_handler = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            offset_of!(StoreHandler, base.smi_handler) as i32,
        );
        if function_88::to_bool(on_code_handler) {
            rt::object!(
                if_smi_handler = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(smi_or_code_handler),
                )),
                if_smi_handler,
                GotoHint::None,
            );
            let code = Self::cast_to_code(this, TNode::<UnionHeapObject>::from_t_node_object(smi_or_code_handler));
            function_88::call(on_code_handler, code);
            bind!(this, if_smi_handler);
        }
        let handler_flags = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                smi_or_code_handler,
                rt::EMPTY.as_ptr(),
            )),
        );
        // Lookup on receiver and access checks are not necessary for global ICs
        // because in the former case the validity cell check guards modifications
        // of the global object and the latter is not applicable to the global
        // object.
        let mask = (BitFieldBool5U32::MASK_BOOL | BitFieldBool4U32::MASK_BOOL) as i32;
        if !matches!(ic_mode, ICMode::GlobalIC) {
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_do_access_check = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_lookup_on_lookup_start_object = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_clear_word(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(handler_flags),
                    mask as u32,
                )),
                done,
                GotoHint::None,
            );
            // Only one of the bits can be set at a time.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(handler_flags),
                )),
                if_do_access_check,
                if_lookup_on_lookup_start_object,
                BranchHint::None,
            );
            bind!(this, if_do_access_check);
            // The expected native context is stored as a weak reference in
            // the validity cell and validity cell check guarantees that it's not
            // cleared.
            let expected_native_context = <CodeAssemblerCheckedNode<HeapObject, true>>::to_native_context_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak(this as *mut CodeStubAssembler, validity_cell_value),
                    rt::EMPTY.as_ptr(),
                ),
            );
            Self::emit_access_check(
                this,
                expected_native_context,
                StoreICParameters::context(p),
                StoreICParameters::lookup_start_object(p),
                done,
                miss,
            );
            bind!(this, if_lookup_on_lookup_start_object);
            {
                // Dictionary lookup on lookup start object is not necessary for
                // Load/StoreGlobalIC (which is the only case when the
                // lookup_start_object can be a JSGlobalObject) because prototype
                // validity cell check already guards modifications of the global
                // object.
                let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::load_slow_properties(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(
                                &mut CodeAssembler::cast_t_node::<Object>(
                                    &raw mut (*this).base.base_code_assembler,
                                    StoreICParameters::lookup_start_object(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    found = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        var_name_index as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::name_dictionary_lookup::<
                    NameDictionary,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                >(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    found,
                    var_name_index,
                    done,
                    LookupMode::FindExisting,
                );
                bind!(this, found);
                if function_93::to_bool(on_found_on_lookup_start_object) {
                    function_93::call(
                        on_found_on_lookup_start_object,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                } else {
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, miss);
                }
            }
            bind!(this, done);
        }
        smi_or_code_handler
    }

    pub unsafe fn handle_load_ic_proto_handler(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        handler: TNode<DataHandler>,
        var_holder: *mut TypedCodeAssemblerVariable<Object>,
        var_smi_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        if_smi_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        ic_mode: ICMode,
        access_mode: LoadAccessMode,
    ) {
        // Code sub-handlers are not expected in LoadICs, so no |on_code_handler|.
        // on_found_on_lookup_start_object
        let smi_handler: TNode<Smi> = {
            rt::temp!(t, function_88);
            rt::temp!(t_2, function_93);
            *t.p() = function_88::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                Self::handle_proto_handler_load_handler(
                    this,
                    p,
                    handler,
                    t.live(),
                    {
                        function_93::construct::<HandleLoadICProtoHandlerClosure>(
                            t_2.p(),
                            HandleLoadICProtoHandlerClosure {
                                this_: this,
                                access_mode,
                                exit_point,
                                p,
                                var_holder,
                                miss,
                            },
                        );
                        t_2.live()
                    },
                    miss,
                    ic_mode,
                ),
                rt::EMPTY.as_ptr(),
            ))
        };
        let maybe_holder_or_constant = Self::load_handler_data_field(this, handler, 1);
        rt::object!(
            load_from_cached_holder = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                maybe_holder_or_constant,
            )),
            is_smi,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(maybe_holder_or_constant),
                TNode::<UnionObject>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2004_VALUE.p() }),
            )),
            done,
            load_from_cached_holder,
            BranchHint::None,
        );
        bind!(this, is_smi);
        // If the "maybe_holder_or_constant" in the handler is a smi, then it's
        // guaranteed that it's not a holder object, but a constant value.
        if matches!(access_mode, LoadAccessMode::Has) {
            ExitPoint::return_(
                exit_point,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            ExitPoint::return_(
                exit_point,
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    maybe_holder_or_constant,
                    rt::EMPTY.as_ptr(),
                )),
            );
        }
        bind!(this, load_from_cached_holder);
        // For regular holders, having passed the receiver map check and
        // the validity cell check implies that |holder| is
        // alive. However, for global object receivers, |maybe_holder| may
        // be cleared.
        let holder = CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
            this as *mut CodeStubAssembler,
            maybe_holder_or_constant,
            miss,
        );
        TypedCodeAssemblerVariable::<Object>::assign(var_holder, TNode::<Object>::from_t_node_heap_object(holder));
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        TypedCodeAssemblerVariable::<UnionHeapObject>::assign(
            var_smi_handler,
            TNode::<UnionHeapObject>::from_t_node_smi(smi_handler),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_smi_handler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleLoadICProtoHandlerClosure {
    pub this_: *mut AccessorAssembler,
    pub access_mode: LoadAccessMode,
    pub exit_point: *mut ExitPoint,
    pub p: *const LazyLoadICParameters,
    pub var_holder: *mut TypedCodeAssemblerVariable<Object>,
    pub miss: *mut CodeAssemblerLabel,
}

impl HandleLoadICProtoHandlerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, properties: TNode<NameDictionary>, name_index: TNode<IntPtrT>) {
        if matches!((*this).access_mode, LoadAccessMode::Has) {
            ExitPoint::return_(
                (*this).exit_point,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    (*this).this_ as *mut CodeStubAssembler,
                )),
            );
        } else {
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    &raw mut (*(*this).this_).base.base_code_assembler
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*(*this).this_).base.base_code_assembler)
            );
            CodeStubAssembler::load_property_from_dictionary_name_dictionary(
                (*this).this_ as *mut CodeStubAssembler,
                properties,
                name_index,
                var_details,
                var_value,
            );
            let expected_receiver_mode: ExpectedReceiverMode = if LazyLoadICParameters::is_load_super_ic((*this).p) {
                ExpectedReceiverMode::ExpectingAnyReceiver
            } else {
                ExpectedReceiverMode::ExpectingJSReceiver
            };
            let value = CodeStubAssembler::call_getter_if_accessor_and_bailout_on_lazy_closures(
                (*this).this_ as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
                optional::<TNode<JSReceiver>>::from_v_checked_node::<Object>(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*(*this).this_).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Object>::value((*this).var_holder),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
                LazyLoadICParameters::context((*this).p),
                LazyLoadICParameters::receiver((*this).p),
                expected_receiver_mode,
                LazyLoadICParameters::name((*this).p),
                (*this).miss,
                GetOwnPropertyMode::CallJSGetterDontUseCachedName,
            );
            ExitPoint::return_((*this).exit_point, value);
        }
    }
}

impl scope::Call<TNode<NameDictionary>, TNode<IntPtrT>> for HandleLoadICProtoHandlerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, properties: TNode<NameDictionary>, name_index: TNode<IntPtrT>) {
        HandleLoadICProtoHandlerClosure::call(this, properties, name_index)
    }
}

impl AccessorAssembler {
    pub unsafe fn emit_access_check(
        this: *mut Self,
        expected_native_context: TNode<NativeContext>,
        context: TNode<Context>,
        lookup_start_object: TNode<Object>,
        can_access: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
    ) {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_native_context(expected_native_context),
                TNode::<UnionObject>::from_t_node_native_context(native_context),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1596_VALUE.p() }),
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
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(lookup_start_object),
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_primitive(
                this as *mut CodeStubAssembler,
                cast_2!(this, lookup_start_object),
            )),
            miss,
            GotoHint::None,
        );
        // For |lookup_start_object|s bound to a native context we can proceed
        // with comparing security tokens of current and expected native contexts.
        let expected_token = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(expected_native_context),
            ContextField::SECURITY_TOKEN_INDEX as i32,
        );
        let current_token = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::SECURITY_TOKEN_INDEX as i32,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(expected_token),
                TNode::<UnionObject>::from_t_node_object(current_token),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() }),
            )),
            can_access,
            miss,
            BranchHint::None,
        );
    }

    pub unsafe fn jump_if_data_property(
        this: *mut Self,
        details: TNode<Uint32T>,
        writable: *mut CodeAssemblerLabel,
        readonly: *mut CodeAssemblerLabel,
    ) {
        if !readonly.is_null() {
            // Accessor properties never have the READ_ONLY attribute set.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(details),
                    PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
                )),
                readonly,
                GotoHint::None,
            );
        }
        let kind = CodeStubAssembler::decode_word32::<
            { BIT_FIELD_SHIFT_0 },
            { BitFieldPropertyKind::MASK_PROPERTY_KIND },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_uint32_t(details));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyKind::Data as i32,
                )),
            )),
            writable,
            GotoHint::None,
        );
        // Fall through if it's an accessor property.
    }

    pub unsafe fn handle_store_ic_native_data_property(
        this: *mut Self,
        p: *const StoreICParameters,
        holder: TNode<HeapObject>,
        handler_word: TNode<Word32T>,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"native_data_property_store".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1417_VALUE.p() }),
            ),
        );
        let descriptor = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                10,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_10::MASK_U32 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let accessor_info = <CodeAssemblerCheckedNode<Object, true>>::to_accessor_info_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                Self::load_descriptor_value(
                    this,
                    CodeStubAssembler::load_map(this as *mut CodeStubAssembler, holder),
                    descriptor,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::tail_call_runtime_accessor_info(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::StoreCallbackProperty,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::receiver(p),
            holder,
            accessor_info,
            StoreICParameters::name(p),
            StoreICParameters::value(p),
        );
    }

    pub unsafe fn handle_store_ic_handler_case(
        this: *mut Self,
        p: *const StoreICParameters,
        handler: TNode<UnionHeapObject>,
        miss: *mut CodeAssemblerLabel,
        ic_mode: ICMode,
        support_elements: ElementSupport,
    ) {
        rt::object!(
            if_smi_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_nonsmi_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_proto_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            store_transition_or_accessor = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(this as *mut CodeStubAssembler, handler)),
            if_smi_handler,
            if_nonsmi_handler,
            BranchHint::None,
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // |handler| is a Smi, encoding what to do. See SmiHandler methods
        // for the encoding format.
        bind!(this, if_smi_handler);
        {
            let holder = TNode::<Object>::from_t_node_js_any(StoreICParameters::receiver(p));
            let handler_word = CodeStubAssembler::smi_to_int32(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    handler,
                    rt::EMPTY.as_ptr(),
                )),
            );
            rt::object!(
                if_fast_smi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_proxy = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            const { assert!(StoreHandlerKind::GlobalProxy as isize + 1 == StoreHandlerKind::Normal as isize) };
            const { assert!(StoreHandlerKind::Normal as isize + 1 == StoreHandlerKind::Interceptor as isize) };
            const { assert!(StoreHandlerKind::Interceptor as isize + 1 == StoreHandlerKind::Slow as isize) };
            const { assert!(StoreHandlerKind::Slow as isize + 1 == StoreHandlerKind::Proxy as isize) };
            const { assert!(StoreHandlerKind::Proxy as isize + 1 == StoreHandlerKind::Generic as isize) };
            const { assert!(StoreHandlerKind::Generic as isize + 1 == StoreHandlerKind::KindsNumber as isize) };
            let handler_kind =
                CodeStubAssembler::decode_word32::<
                    { BIT_FIELD_SHIFT_0 },
                    { BitFieldStoreHandlerKind::MASK_STORE_HANDLER_KIND },
                >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_int32_t(handler_word));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::GlobalProxy as i32,
                    )),
                )),
                if_fast_smi,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::Proxy as i32,
                    )),
                )),
                if_proxy,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::Slow as i32,
                    )),
                )),
                if_slow,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::Generic as i32,
                    )),
                )),
                if_generic,
                GotoHint::None,
            );
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_slow_properties(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<Object>(
                                &raw mut (*this).base.base_code_assembler,
                                holder,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            if StoreICParameters::is_any_define_own(p) {
                CodeStubAssembler::name_dictionary_lookup::<
                    NameDictionary,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                >(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    if_slow,
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<IntPtrT>>(),
                    miss,
                    LookupMode::FindExisting,
                );
            } else {
                CodeStubAssembler::name_dictionary_lookup::<
                    NameDictionary,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                >(
                    this as *mut CodeStubAssembler,
                    properties,
                    <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    dictionary_found,
                    var_name_index,
                    miss,
                    LookupMode::FindExisting,
                );
            }
            // When dealing with class fields defined with define_keyed_own_ic or
            // define_named_own_ic, use the slow path to check the existing property.
            if !StoreICParameters::is_any_define_own(p) {
                bind!(this, dictionary_found);
                {
                    rt::object!(
                        if_constant = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        done = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let details = CodeStubAssembler::load_details_by_key_index_container::<
                        NameDictionary,
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        this as *mut CodeStubAssembler,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                    // Check that the property is a writable data property (no accessor).
                    let type_and_read_only_mask =
                        BitFieldPropertyKind::MASK_PROPERTY_KIND as i32 | PropertyDetails::ATTRIBUTES_READ_ONLY_MASK;
                    const { assert!(PropertyKind::Data as i32 == 0) };
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                            this as *mut CodeStubAssembler,
                            TNode::<Word32T>::from_t_node_uint32_t(details),
                            type_and_read_only_mask as u32,
                        )),
                        miss,
                        GotoHint::None,
                    );
                    CodeStubAssembler::store_value_by_key_index(
                        this as *mut CodeStubAssembler,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                        StoreICParameters::value(p),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, StoreICParameters::value(p));
                }
            }
            bind!(this, if_fast_smi);
            {
                rt::object!(
                    data = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    native_data_property = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            StoreHandlerKind::NativeDataProperty as i32,
                        )),
                    )),
                    native_data_property,
                    data,
                    BranchHint::None,
                );
                bind!(this, native_data_property);
                Self::handle_store_ic_native_data_property(
                    this,
                    p,
                    cast_2!(this, holder),
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                );
                bind!(this, data);
                // Handle non-transitioning field stores.
                Self::handle_store_ic_smi_handler_case(
                    this,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    )),
                    StoreICParameters::value(p),
                    StoreICParameters::mode(p),
                    miss,
                );
            }
            bind!(this, if_proxy);
            Self::handle_store_to_proxy(
                this,
                p,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_proxy_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        holder,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                miss,
                support_elements,
            );
            bind!(this, if_slow);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"store_slow".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2037_VALUE.p() }),
                ),
            );
            // The slow case calls into the runtime to complete the store without
            // causing an IC miss that would otherwise cause a transition to the
            // generic stub.
            if matches!(ic_mode, ICMode::GlobalIC) {
                CodeAssembler::tail_call_runtime_t_node_object_2::<TaggedIndex, HeapObject, UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StoreGlobalIC_Slow,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::value(p),
                    StoreICParameters::slot(p),
                    StoreICParameters::vector(p),
                    StoreICParameters::receiver(p),
                    StoreICParameters::name(p),
                );
            } else {
                let mut id = FunctionId::DebugBreakOnBytecode;
                if StoreICParameters::is_any_define_named_own(p) {
                    id = FunctionId::DefineNamedOwnIC_Slow;
                } else if StoreICParameters::is_define_keyed_own(p) {
                    id = FunctionId::DefineKeyedOwnIC_Slow;
                } else {
                    id = FunctionId::KeyedStoreIC_Slow;
                }
                CodeAssembler::tail_call_runtime_object_js_any(
                    &raw mut (*this).base.base_code_assembler,
                    id,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::value(p),
                    StoreICParameters::receiver(p),
                    StoreICParameters::name(p),
                );
            }
            bind!(this, if_generic);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"store_generic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1791_VALUE.p() }),
                ),
            );
            CodeAssembler::tail_call_builtin_t_node_object::<
                UnionHeapNumberBigInt,
                Object,
                Object,
                TaggedIndex,
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                builtin::KeyedStoreIC_Megamorphic,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                StoreICParameters::receiver(p),
                StoreICParameters::name(p),
                StoreICParameters::value(p),
                StoreICParameters::slot(p),
                StoreICParameters::vector(p),
            );
        }
        bind!(this, if_nonsmi_handler);
        let ref_handler = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_reference_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                handler,
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_or_cleared_heap_object_reference(
                this as *mut CodeStubAssembler,
                ref_handler,
            )),
            store_transition_or_accessor,
            GotoHint::None,
        );
        let strong_handler = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                handler,
                rt::EMPTY.as_ptr(),
            ),
        );
        let handler_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, strong_handler);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_code_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(handler_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_724_VALUE.p() }),
            )),
            call_handler,
            if_proto_handler,
            BranchHint::None,
        );
        bind!(this, if_proto_handler);
        // Note, although DefineOwnICs don't reqiure checking for prototype
        // chain modifications the proto handlers shape is still used for
        // StoreHandler::store_element_transition in order to store both Code
        // handler and transition target map.
        Self::handle_store_ic_proto_handler(
            this,
            p,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_store_handler_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                strong_handler,
                rt::EMPTY.as_ptr(),
            )),
            if_slow,
            miss,
            ic_mode,
            support_elements,
        );
        // |handler| is a heap object. Must be code, call it.
        bind!(this, call_handler);
        let code_handler = Self::cast_to_code(this, TNode::<UnionHeapObject>::from_t_node_heap_object(strong_handler));
        CodeAssembler::tail_call_stub::<UnionHeapNumberBigInt, Object, Object, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            &StoreWithVectorDescriptor::new().base.base,
            code_handler,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
            StoreICParameters::value(p),
            StoreICParameters::slot(p),
            StoreICParameters::vector(p),
        );
        bind!(this, store_transition_or_accessor);
        {
            // Load value or miss if the {handler} weak cell is cleared.
            let strong_handler = CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                this as *mut CodeStubAssembler,
                handler,
                miss,
            );
            rt::object!(
                store_transition = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                store_accessor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let strong_handler_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, strong_handler);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_accessor_pair_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(strong_handler_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1587_VALUE.p() }),
                )),
                store_accessor,
                store_transition,
                BranchHint::None,
            );
            bind!(this, store_accessor);
            let pair = <CodeAssemblerCheckedNode<HeapObject, true>>::to_accessor_pair_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    strong_handler,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let setter =
                <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_accessor_pair_setter(this as *mut CodeStubAssembler, pair),
                    rt::EMPTY.as_ptr(),
                ));
            // As long as this code path is not used for StoreSuperIC the receiver
            // is known to be neither undefined nor null.
            let mode = ConvertReceiverMode::NotNullOrUndefined;
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_function_object(
                    this as *mut CodeStubAssembler,
                    StoreICParameters::context(p),
                    setter,
                    mode,
                    StoreICParameters::receiver(p),
                    StoreICParameters::value(p),
                )),
            );
            bind!(this, store_transition);
            let map = <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                strong_handler,
                rt::EMPTY.as_ptr(),
            ));
            Self::handle_store_ic_transition_map_handler_case(
                this,
                p,
                map,
                miss,
                if StoreICParameters::is_any_define_own(p) {
                    StoreTransitionMapFlags::DontCheckPrototypeValidity
                } else {
                    StoreTransitionMapFlags::CheckPrototypeValidity
                },
            );
            CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, StoreICParameters::value(p));
        }
    }

    pub unsafe fn handle_store_ic_transition_map_handler_case(
        this: *mut Self,
        p: *const StoreICParameters,
        transition_map: TNode<Map>,
        miss: *mut CodeAssemblerLabel,
        flags: StoreTransitionMapFlags,
    ) {
        if (flags as i32 & StoreTransitionMapFlags::CheckPrototypeValidity as i32) != 0 {
            let maybe_validity_cell = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(transition_map),
                offset_of!(Map, prototype_validity_cell) as i32,
            );
            Self::check_prototype_validity_cell(this, maybe_validity_cell, miss);
        }
        let bitfield3 = CodeStubAssembler::load_map_bit_field3(this as *mut CodeStubAssembler, transition_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool24::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(bitfield3),
            )),
            miss,
            GotoHint::None,
        );
        // Load last descriptor details.
        let nof = CodeStubAssembler::decode_word_from_word32::<
            i32,
            10,
            10,
            u32,
            { BIT_FIELD_SHIFT_10 },
            { BitFieldI32_10_10::MASK_I32 },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_uint32_t(bitfield3));
        let descriptors = CodeStubAssembler::load_map_descriptors(this as *mut CodeStubAssembler, transition_map);
        let factor = CodeAssembler::int_ptr_constant(
            &raw mut (*this).base.base_code_assembler,
            DescriptorArray::ENTRY_SIZE as isize,
        );
        let last_key_index = CodeAssembler::unchecked_cast_t_node::<WordT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::int_ptr_add_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    DescriptorArray::to_key_index(-1) as isize,
                )),
                CodeAssembler::int_ptr_mul_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(nof),
                    TNode::<WordT>::from_t_node_int_ptr_t(factor),
                ),
            ),
        );
        if (flags as i32 & StoreTransitionMapFlags::ValidateTransitionHandler as i32) != 0 {
            let key =
                CodeStubAssembler::load_key_by_key_index(this as *mut CodeStubAssembler, descriptors, last_key_index);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_name(key),
                    TNode::<UnionObject>::from_t_node_object(StoreICParameters::name(p)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_381_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
        }
        let details =
            CodeStubAssembler::load_details_by_key_index(this as *mut CodeStubAssembler, descriptors, last_key_index);
        if (flags as i32 & StoreTransitionMapFlags::ValidateTransitionHandler as i32) != 0 {
            // Follow transitions only in the following cases:
            // 1) name is a non-private symbol and attributes equal to NONE,
            // 2) name is a private symbol and attributes equal to DONT_ENUM.
            rt::object!(
                attributes_ok = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let kind_and_attributes_dont_delete_read_only_mask = BitFieldPropertyKind::MASK_PROPERTY_KIND as i32
                | PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK
                | PropertyDetails::ATTRIBUTES_READ_ONLY_MASK;
            const { assert!(PropertyKind::Data as i32 == 0) };
            // Both DONT_DELETE and ReadOnly attributes must not be set and it has to be
            // a Data property.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(details),
                    kind_and_attributes_dont_delete_read_only_mask as u32,
                )),
                miss,
                GotoHint::None,
            );
            // DONT_ENUM attribute is allowed only for private symbols and vice versa.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_uint32_t(details),
                        PropertyDetails::ATTRIBUTES_DONT_ENUM_MASK as u32,
                    )),
                    TNode::<Word32T>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        cast_2!(this, StoreICParameters::name(p)),
                    )),
                )),
                attributes_ok,
                miss,
                BranchHint::None,
            );
            bind!(this, attributes_ok);
        }
        Self::overwrite_existing_fast_data_property(
            this,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    StoreICParameters::receiver(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            transition_map,
            descriptors,
            last_key_index,
            details,
            StoreICParameters::value(p),
            miss,
            true,
        );
    }

    /// Updates flags on |dict| if |name| is an interesting property.
    pub unsafe fn update_may_have_interesting_property(
        this: *mut Self,
        dict: TNode<NameDictionary>,
        name: TNode<Name>,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"UpdateMayHaveInterestingProperty".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1759_VALUE.p() }),
            ),
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_interesting_property(
                this as *mut CodeStubAssembler,
                name,
            )),
            done,
            GotoHint::None,
        );
        let mut flags = CodeStubAssembler::get_name_dictionary_flags(this as *mut CodeStubAssembler, dict);
        flags = CodeStubAssembler::smi_or(
            this as *mut CodeStubAssembler,
            flags,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base_code_assembler,
                BitFieldBool0U32::encode_bool::<{ BIT_FIELD_SHIFT_0 }>(true) as i32,
            ),
        );
        CodeStubAssembler::set_name_dictionary_flags(this as *mut CodeStubAssembler, dict, flags);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
    }

    pub unsafe fn check_field_type(
        this: *mut Self,
        descriptors: TNode<DescriptorArray>,
        name_index: TNode<IntPtrT>,
        representation: TNode<Word32T>,
        value: TNode<Object>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            r_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            r_double = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            r_heapobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            all_fine = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                representation,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RepresentationKind::Smi as i32,
                )),
            )),
            r_smi,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                representation,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RepresentationKind::Double as i32,
                )),
            )),
            r_double,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                representation,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RepresentationKind::HeapObject as i32,
                )),
            )),
            r_heapobject,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                representation,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RepresentationKind::None as i32,
                )),
            )),
            bailout,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, all_fine);
        bind!(this, r_smi);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            all_fine,
            bailout,
            BranchHint::None,
        );
        bind!(this, r_double);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            all_fine,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                cast_2!(this, value),
            )),
            all_fine,
            bailout,
            BranchHint::None,
        );
        bind!(this, r_heapobject);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            bailout,
            GotoHint::None,
        );
        let field_type =
            CodeStubAssembler::load_field_type_by_key_index(this as *mut CodeStubAssembler, descriptors, name_index);
        let any_type = FieldType::any().base.base.ptr();
        // FieldType::Any can hold any value.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(field_type),
                TNode::<UnionObject>::from_t_node_object(CodeAssembler::bitcast_word_to_tagged(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        any_type as isize,
                    )),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_97_VALUE.p() }),
            )),
            all_fine,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        cast_2!(this, value),
                    )),
                )),
                TNode::<UnionObject>::from_t_node_maybe_object(field_type),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1825_VALUE.p() }),
            )),
            all_fine,
            bailout,
            BranchHint::None,
        );
        bind!(this, all_fine);
    }

    pub unsafe fn is_property_details_const(this: *mut Self, details: TNode<Uint32T>) -> TNode<BoolT> {
        CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                { BIT_FIELD_SHIFT_1 },
                { BitFieldPropertyConstness1::MASK_PROPERTY_CONSTNESS },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(details),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                PropertyConstness::Const as i32,
            )),
        )
    }

    pub unsafe fn overwrite_existing_fast_data_property(
        this: *mut Self,
        object: TNode<HeapObject>,
        object_map: TNode<Map>,
        descriptors: TNode<DescriptorArray>,
        descriptor_name_index: TNode<IntPtrT>,
        details: TNode<Uint32T>,
        value: TNode<Object>,
        slow: *mut CodeAssemblerLabel,
        do_transitioning_store: bool,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_field = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_descriptor = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                    { BIT_FIELD_SHIFT_5 },
                    { BitFieldPropertyLocation::MASK_PROPERTY_LOCATION },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(details),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyLocation::Field as i32,
                )),
            )),
            if_field,
            if_descriptor,
            BranchHint::None,
        );
        bind!(this, if_field);
        {
            let representation = CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_6 }, { BitFieldU32_6_3::MASK_U32 }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(details),
            );
            Self::check_field_type(
                this,
                descriptors,
                descriptor_name_index,
                TNode::<Word32T>::from_t_node_uint32_t(representation),
                value,
                slow,
            );
            let field_word_offset =
                CodeStubAssembler::decode_word_from_word32::<
                    u16,
                    19,
                    11,
                    u32,
                    { BIT_FIELD_SHIFT_19 },
                    { BitFieldU16_19::MASK_U16 },
                >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_uint32_t(details));
            let is_in_object = CodeStubAssembler::is_set_word32::<{ BitFieldBool30::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(details),
            );
            rt::object!(
                inobject = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                backing_store = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_in_object),
                inobject,
                backing_store,
                BranchHint::None,
            );
            bind!(this, inobject);
            {
                let field_offset = CodeAssembler::signed_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::times_tagged_size_uint_ptr_t(
                        this as *mut CodeStubAssembler,
                        field_word_offset,
                    )),
                );
                rt::object!(
                    tagged_rep = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    double_rep = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(representation),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            RepresentationKind::Double as i32,
                        )),
                    )),
                    double_rep,
                    tagged_rep,
                    BranchHint::None,
                );
                bind!(this, double_rep);
                let double_value = CodeStubAssembler::change_number_to_float64(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_number_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                if do_transitioning_store {
                    let heap_number = CodeStubAssembler::allocate_heap_number_with_value(
                        this as *mut CodeStubAssembler,
                        double_value,
                    );
                    CodeStubAssembler::store_map(this as *mut CodeStubAssembler, object, object_map);
                    CodeStubAssembler::store_object_field_int_ptr_t_object(
                        this as *mut CodeStubAssembler,
                        object,
                        field_offset,
                        TNode::<Object>::from_t_node_heap_number(heap_number),
                    );
                } else {
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(Self::is_property_details_const(this, details)),
                        slow,
                        GotoHint::None,
                    );
                    let heap_number = <CodeAssemblerCheckedNode<Object, true>>::to_heap_number_union_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            CodeStubAssembler::load_object_field_int_ptr_t(
                                this as *mut CodeStubAssembler,
                                object,
                                field_offset,
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    CodeStubAssembler::store_heap_number_value(
                        this as *mut CodeStubAssembler,
                        heap_number,
                        double_value,
                    );
                    // Migrate UninitializedHeapNumber to mutable HeapNumber.
                    CodeStubAssembler::store_map_no_write_barrier(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_heap_number_union(heap_number),
                        RootIndex::HeapNumberMap,
                    );
                }
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, tagged_rep);
                if do_transitioning_store {
                    CodeStubAssembler::store_map(this as *mut CodeStubAssembler, object, object_map);
                } else {
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(Self::is_property_details_const(this, details)),
                        slow,
                        GotoHint::None,
                    );
                }
                CodeStubAssembler::store_object_field_int_ptr_t_object(
                    this as *mut CodeStubAssembler,
                    object,
                    field_offset,
                    value,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            }
            bind!(this, backing_store);
            // TODO(leszeks): The field_word_offset already represents the offset
            // inside the property array, we could do a direct (scaled) access to the
            // property array.
            let backing_store_index = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::int_ptr_sub_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(field_word_offset),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (PropertyArray::offset_of_data_start() / TAGGED_SIZE) as isize,
                    )),
                ),
            );
            if do_transitioning_store {
                // Allocate mutable heap number before extending properties backing
                // store to ensure that heap verifier will not see the heap in
                // inconsistent state.
                rt::object!(
                    TypedCodeAssemblerVariable<Object>,
                    var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                    >(value, &raw mut (*this).base.base_code_assembler)
                );
                {
                    rt::object!(
                        cont = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<Word32T>::from_t_node_uint32_t(representation),
                            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                                &raw mut (*this).base.base_code_assembler,
                                RepresentationKind::Double as i32,
                            )),
                        )),
                        cont,
                        GotoHint::None,
                    );
                    let double_value = CodeStubAssembler::change_number_to_float64(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_number_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    );
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_value,
                        TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                            this as *mut CodeStubAssembler,
                            double_value,
                        )),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, cont);
                    bind!(this, cont);
                }
                let properties = Self::extend_properties_backing_store(this, object, backing_store_index);
                CodeStubAssembler::store_property_array_element(
                    this as *mut CodeStubAssembler,
                    properties,
                    backing_store_index,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                );
                CodeStubAssembler::store_map(this as *mut CodeStubAssembler, object, object_map);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            } else {
                rt::object!(
                    tagged_rep = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    double_rep = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::load_fast_properties(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(
                                &mut CodeAssembler::cast_t_node::<HeapObject>(
                                    &raw mut (*this).base.base_code_assembler,
                                    object,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                            true,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(representation),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            RepresentationKind::Double as i32,
                        )),
                    )),
                    double_rep,
                    tagged_rep,
                    BranchHint::None,
                );
                bind!(this, double_rep);
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(Self::is_property_details_const(this, details)),
                    slow,
                    GotoHint::None,
                );
                let heap_number = <CodeAssemblerCheckedNode<Object, true>>::to_heap_number_union_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::load_property_array_element(
                            this as *mut CodeStubAssembler,
                            properties,
                            backing_store_index,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let double_value = CodeStubAssembler::change_number_to_float64(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_number_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeStubAssembler::store_heap_number_value(this as *mut CodeStubAssembler, heap_number, double_value);
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                CodeStubAssembler::store_map_no_write_barrier(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_heap_number_union(heap_number),
                    RootIndex::HeapNumberMap,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, tagged_rep);
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(Self::is_property_details_const(this, details)),
                    slow,
                    GotoHint::None,
                );
                CodeStubAssembler::store_property_array_element(
                    this as *mut CodeStubAssembler,
                    properties,
                    backing_store_index,
                    value,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            }
        }
        bind!(this, if_descriptor);
        // Check that constant matches value.
        let constant = CodeStubAssembler::load_value_by_key_index(
            this as *mut CodeStubAssembler,
            descriptors,
            descriptor_name_index,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(value),
                TNode::<UnionObject>::from_t_node_object(constant),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_549_VALUE.p() }),
            )),
            slow,
            GotoHint::None,
        );
        if do_transitioning_store {
            CodeStubAssembler::store_map(this as *mut CodeStubAssembler, object, object_map);
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
    }

    pub unsafe fn check_prototype_validity_cell(
        this: *mut Self,
        maybe_validity_cell: TNode<Object>,
        miss: *mut CodeAssemblerLabel,
    ) -> TNode<UnionHeapObject> {
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_cell_value = TypedCodeAssemblerVariable::<UnionHeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(
                TNode::<UnionHeapObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    &raw mut (*this).base.base_code_assembler,
                    Map::NO_VALIDITY_CELL_SENTINEL
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(maybe_validity_cell),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                    &raw mut (*this).base.base_code_assembler,
                    Map::NO_VALIDITY_CELL_SENTINEL,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1114_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        let cell_value = TNode::<UnionHeapObject>::from_t_node_heap_object_union_heap_object(
            TorqueGeneratedExportedMacrosAssembler::LoadCellMaybeValue(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_cell_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    maybe_validity_cell,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        TypedCodeAssemblerVariable::<UnionHeapObject>::assign(var_cell_value, cell_value);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(cell_value),
                TNode::<UnionObject>::from_t_node_maybe_object(CodeStubAssembler::prototype_chain_invalid_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1028_VALUE.p() }),
            )),
            miss,
            done,
            BranchHint::None,
        );
        bind!(this, done);
        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_cell_value)
    }

    // StoreIC implementation.

    pub unsafe fn handle_store_ic_proto_handler(
        this: *mut Self,
        p: *const StoreICParameters,
        handler: TNode<StoreHandler>,
        slow: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        ic_mode: ICMode,
        support_elements: ElementSupport,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"HandleStoreICProtoHandler".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_764_VALUE.p() }),
            ),
        );
        rt::scoped!(function_88, on_code_handler = function_88::new());
        if matches!(support_elements, ElementSupport::SupportElements) {
            // Code sub-handlers are expected only in KeyedStoreICs.
            function_88::assign_move_::<AccessorAssemblerHandleStoreICProtoHandlerClosure>(
                &raw mut on_code_handler,
                &mut AccessorAssemblerHandleStoreICProtoHandlerClosure { this_: this, handler, p, miss },
            );
        }
        // on_found_on_lookup_start_object
        let smi_handler: TNode<Object> = {
            rt::temp!(t, function_93);
            Self::handle_proto_handler_store_handler(
                this,
                p,
                TNode::<DataHandler>::from_t_node_store_handler(handler),
                &raw const on_code_handler,
                {
                    function_93::construct::<AccessorAssemblerHandleStoreICProtoHandlerClosure_2>(
                        t.p(),
                        AccessorAssemblerHandleStoreICProtoHandlerClosure_2 { this_: this, miss, p },
                    );
                    t.live()
                },
                miss,
                ic_mode,
            )
        };
        {
            rt::object!(
                if_add_normal = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_store_global_proxy = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_api_setter = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_accessor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_native_data_property = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_interceptor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let handler_word = CodeStubAssembler::smi_to_int32(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    smi_handler,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let handler_kind =
                CodeStubAssembler::decode_word32::<
                    { BIT_FIELD_SHIFT_0 },
                    { BitFieldStoreHandlerKind::MASK_STORE_HANDLER_KIND },
                >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_int32_t(handler_word));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::Normal as i32,
                    )),
                )),
                if_add_normal,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::Slow as i32,
                    )),
                )),
                slow,
                GotoHint::None,
            );
            let maybe_holder =
                Self::load_handler_data_field(this, TNode::<DataHandler>::from_t_node_store_handler(handler), 1);
            let holder = CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                this as *mut CodeStubAssembler,
                maybe_holder,
                miss,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::GlobalProxy as i32,
                    )),
                )),
                if_store_global_proxy,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::AccessorFromPrototype as i32,
                    )),
                )),
                if_accessor,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::NativeDataProperty as i32,
                    )),
                )),
                if_native_data_property,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::ApiSetter as i32,
                    )),
                )),
                if_api_setter,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(handler_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        StoreHandlerKind::Interceptor as i32,
                    )),
                )),
                if_interceptor,
                GotoHint::None,
            );
            Self::handle_store_to_proxy(
                this,
                p,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_proxy_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                )),
                miss,
                support_elements,
            );
            bind!(this, if_interceptor);
            {
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"store_interceptor".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_76_VALUE.p() }),
                    ),
                );
                rt::object!(
                    if_not_intercepted = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base_code_assembler,
                        StoreICParameters::receiver(p),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                // Handlers for interceptors are always complex even when holder is a
                // lookup start object because we are interested in caching interceptor
                // info in the data handler.
                let interceptor_info = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_interceptor_info_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        Self::load_handler_data_field(
                            this,
                            TNode::<DataHandler>::from_t_node_store_handler(handler),
                            2,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let result = CodeAssembler::call_builtin_t_node_t_node::<
                    Object,
                    InterceptorInfo,
                    JSObject,
                    Smi,
                    Object,
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::CallNamedInterceptorSetter,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::name(p),
                    interceptor_info,
                    receiver,
                    CodeAssembler::smi_constant_smi(
                        &raw mut (*this).base.base_code_assembler,
                        Smi::from_int(Internals::INFER_SHOULD_THROW_MODE),
                    ),
                    StoreICParameters::value(p),
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_not_intercepted_sentinel(
                        this as *mut CodeStubAssembler,
                        result,
                    )),
                    if_not_intercepted,
                    GotoHint::None,
                );
                CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
                bind!(this, if_not_intercepted);
                CodeAssembler::tail_call_runtime_interceptor_info(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StorePropertyPastInterceptor,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::value(p),
                    receiver,
                    StoreICParameters::name(p),
                    interceptor_info,
                );
            }
            bind!(this, if_add_normal);
            {
                // This is a case of "transitioning store" to a dictionary mode object
                // when the property does not exist. The "existing property" case is
                // covered above by LookupOnLookupStartObject bit handling of the smi
                // handler.
                rt::object!(
                    slow_runtime_call = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let receiver_map = CodeStubAssembler::load_map(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::receiver(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                Self::invalidate_validity_cell_if_prototype(
                    this,
                    receiver_map,
                    optional::<TNode<Uint32T>>::from_nullopt_t(NULLOPT),
                );
                let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::load_slow_properties(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_receiver_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                    &raw mut (*this).base.base_code_assembler,
                                    StoreICParameters::receiver(p),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    StoreICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                ));
                CodeStubAssembler::add_to_dictionary(
                    this as *mut CodeStubAssembler,
                    properties,
                    name,
                    StoreICParameters::value(p),
                    slow_runtime_call,
                    optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
                );
                Self::update_may_have_interesting_property(this, properties, name);
                CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, StoreICParameters::value(p));
                bind!(this, slow_runtime_call);
                CodeAssembler::tail_call_runtime_object_object_2::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::AddDictionaryProperty,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::receiver(p),
                    StoreICParameters::name(p),
                    StoreICParameters::value(p),
                );
            }
            bind!(this, if_accessor);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"accessor_store".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1539_VALUE.p() }),
                ),
            );
            // The "holder" slot (data1) in the from-prototype StoreHandler is
            // instead directly the setter function.
            let setter =
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ));
            // As long as this code path is not used for StoreSuperIC the receiver
            // is known to be neither undefined nor null.
            let mode = ConvertReceiverMode::NotNullOrUndefined;
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_function_object(
                    this as *mut CodeStubAssembler,
                    StoreICParameters::context(p),
                    setter,
                    mode,
                    StoreICParameters::receiver(p),
                    StoreICParameters::value(p),
                )),
            );
            bind!(this, if_native_data_property);
            Self::handle_store_ic_native_data_property(
                this,
                p,
                holder,
                TNode::<Word32T>::from_t_node_int32_t(handler_word),
            );
            bind!(this, if_api_setter);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"api_setter".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_661_VALUE.p() }),
                ),
            );
            let function_template_info = <CodeAssemblerCheckedNode<HeapObject, true>>::to_function_template_info_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let maybe_context =
                Self::load_handler_data_field(this, TNode::<DataHandler>::from_t_node_store_handler(handler), 2);
            CodeStubAssembler::fast_check(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::is_not_cleared(this as *mut CodeStubAssembler, maybe_context),
            );
            let context = <CodeAssemblerCheckedNode<HeapObject, true>>::to_native_context_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak(this as *mut CodeStubAssembler, maybe_context),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let argc = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 1);
            let caller_context = StoreICParameters::context(p);
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_t_node::<
                    Int32T,
                    Context,
                    FunctionTemplateInfo,
                    UnionHeapNumberBigInt,
                    Object,
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::CallApiCallbackGeneric,
                    TNode::<Object>::from_t_node_native_context(context),
                    argc,
                    caller_context,
                    function_template_info,
                    StoreICParameters::receiver(p),
                    StoreICParameters::value(p),
                ),
            );
            bind!(this, if_store_global_proxy);
            {
                rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
                // store_global_ic_property_cell_case doesn't properly handle private names
                // but they are not expected here anyway.
                Self::store_global_ic_property_cell_case(
                    this,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_cell_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            holder,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    StoreICParameters::value(p),
                    &raw mut direct_exit,
                    miss,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleStoreICProtoHandlerClosure {
    pub this_: *mut AccessorAssembler,
    pub handler: TNode<StoreHandler>,
    pub p: *const StoreICParameters,
    pub miss: *mut CodeAssemblerLabel,
}

impl AccessorAssemblerHandleStoreICProtoHandlerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, code_handler: TNode<Code>) {
        // This is either element store or transitioning element store.
        rt::object!(
            if_element_store = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_transitioning_element_store = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_store_handler0_map(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_store_handler((*this).handler),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_818_VALUE.p() }),
            )),
            if_element_store,
            if_transitioning_element_store,
            BranchHint::None,
        );
        bind_4!(this, if_element_store);
        CodeAssembler::tail_call_stub::<UnionHeapNumberBigInt, Object, Object, TaggedIndex, HeapObject>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            &StoreWithVectorDescriptor::new().base.base,
            code_handler,
            TNode::<Object>::from_t_node_context(StoreICParameters::context((*this).p)),
            StoreICParameters::receiver((*this).p),
            StoreICParameters::name((*this).p),
            StoreICParameters::value((*this).p),
            StoreICParameters::slot((*this).p),
            StoreICParameters::vector((*this).p),
        );
        bind_4!(this, if_transitioning_element_store);
        let maybe_transition_map = AccessorAssembler::load_handler_data_field(
            (*this).this_,
            TNode::<DataHandler>::from_t_node_store_handler((*this).handler),
            1,
        );
        let transition_map =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    (*this).this_ as *mut CodeStubAssembler,
                    maybe_transition_map,
                    (*this).miss,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                (*this).this_ as *mut CodeStubAssembler,
                transition_map,
            )),
            (*this).miss,
            GotoHint::None,
        );
        CodeAssembler::tail_call_stub_t_node_object::<UnionHeapNumberBigInt, Map, Object, TaggedIndex, HeapObject>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            &StoreTransitionDescriptor::new().base.base,
            code_handler,
            TNode::<Object>::from_t_node_context(StoreICParameters::context((*this).p)),
            StoreICParameters::receiver((*this).p),
            StoreICParameters::name((*this).p),
            transition_map,
            StoreICParameters::value((*this).p),
            StoreICParameters::slot((*this).p),
            StoreICParameters::vector((*this).p),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleStoreICProtoHandlerClosure_2 {
    pub this_: *mut AccessorAssembler,
    pub miss: *mut CodeAssemblerLabel,
    pub p: *const StoreICParameters,
}

impl AccessorAssemblerHandleStoreICProtoHandlerClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, properties: TNode<NameDictionary>, name_index: TNode<IntPtrT>) {
        let details = CodeStubAssembler::load_details_by_key_index_container::<
            NameDictionary,
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >((*this).this_ as *mut CodeStubAssembler, properties, name_index);
        // Check that the property is a writable data property (no accessor).
        let type_and_read_only_mask =
            BitFieldPropertyKind::MASK_PROPERTY_KIND as i32 | PropertyDetails::ATTRIBUTES_READ_ONLY_MASK;
        const { assert!(PropertyKind::Data as i32 == 0) };
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(details),
                type_and_read_only_mask as u32,
            )),
            (*this).miss,
            GotoHint::None,
        );
        CodeStubAssembler::store_value_by_key_index(
            (*this).this_ as *mut CodeStubAssembler,
            properties,
            name_index,
            StoreICParameters::value((*this).p),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::return_(&raw mut (*(*this).this_).base.base_code_assembler, StoreICParameters::value((*this).p));
    }
}

impl builtins_array_gen::Call<TNode<Code>, ()> for AccessorAssemblerHandleStoreICProtoHandlerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, code_handler: TNode<Code>) {
        AccessorAssemblerHandleStoreICProtoHandlerClosure::call(this, code_handler)
    }
}

impl scope::Call<TNode<NameDictionary>, TNode<IntPtrT>> for AccessorAssemblerHandleStoreICProtoHandlerClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, properties: TNode<NameDictionary>, name_index: TNode<IntPtrT>) {
        AccessorAssemblerHandleStoreICProtoHandlerClosure_2::call(this, properties, name_index)
    }
}

impl AccessorAssembler {
    pub unsafe fn handle_store_to_proxy(
        this: *mut Self,
        p: *const StoreICParameters,
        proxy: TNode<JSProxy>,
        miss: *mut CodeAssemblerLabel,
        support_elements: ElementSupport,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_unique = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            if_index = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unique_name = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            to_name_failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        if matches!(support_elements, ElementSupport::SupportElements) {
            CodeStubAssembler::try_to_name(
                this as *mut CodeStubAssembler,
                StoreICParameters::name(p),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                to_name_failed,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            );
            bind!(this, if_unique_name);
            CodeAssembler::call_builtin_t_node_builtin::<JSProxy, Name, Object, UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::ProxySetProperty,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                proxy,
                TypedCodeAssemblerVariable::<Name>::value(var_unique),
                StoreICParameters::value(p),
                StoreICParameters::receiver(p),
            );
            CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, StoreICParameters::value(p));
            // The index case is handled earlier by the runtime.
            bind!(this, if_index);
            // TODO(mslekova): introduce try_to_name that doesn't try to compute
            // the intptr index value
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, to_name_failed);
            bind!(this, to_name_failed);
            CodeAssembler::tail_call_runtime_js_any_js_proxy(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::SetPropertyWithReceiver,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                proxy,
                StoreICParameters::name(p),
                StoreICParameters::value(p),
                StoreICParameters::receiver(p),
            );
        } else {
            let name = CodeAssembler::call_builtin_object::<Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::ToName,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                StoreICParameters::name(p),
            );
            CodeAssembler::tail_call_builtin::<JSProxy, Object, Object, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                builtin::ProxySetProperty,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                proxy,
                name,
                StoreICParameters::value(p),
                StoreICParameters::receiver(p),
            );
        }
    }

    pub unsafe fn handle_store_ic_smi_handler_case(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        value: TNode<Object>,
        mode: StoreICMode,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"field store".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1883_VALUE.p() }),
            ),
        );
        let field_representation = CodeStubAssembler::decode_word32::<
            { BIT_FIELD_SHIFT_17 },
            { BitFieldRepresentationKind::MASK_REPRESENTATION_KIND },
        >(this as *mut CodeStubAssembler, handler_word);
        rt::object!(
            if_smi_field = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_double_field = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_heap_object_field = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_tagged_field = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut case_values: [i32; 3] =
            [RepresentationKind::Tagged as i32, RepresentationKind::HeapObject as i32, RepresentationKind::Smi as i32];
        let mut case_labels: [*mut CodeAssemblerLabel; 3] = [if_tagged_field, if_heap_object_field, if_smi_field];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base_code_assembler,
            field_representation.to_node_ptr(),
            if_double_field,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            3,
        );
        bind!(this, if_tagged_field);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"store tagged field".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_291_VALUE.p() }),
            ),
        );
        Self::handle_store_field_and_return(
            this,
            handler_word,
            holder,
            value,
            optional::<TNode<Float64T>>::from_nullopt_t(NULLOPT),
            Representation::tagged(),
            mode,
            miss,
        );
        bind!(this, if_heap_object_field);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"heap object field checks".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_787_VALUE.p() }),
            ),
        );
        Self::check_heap_object_type_matches_descriptor(this, handler_word, holder, value, mode, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"store heap object field".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_185_VALUE.p() }),
            ),
        );
        Self::handle_store_field_and_return(
            this,
            handler_word,
            holder,
            value,
            optional::<TNode<Float64T>>::from_nullopt_t(NULLOPT),
            Representation::heap_object(),
            mode,
            miss,
        );
        bind!(this, if_smi_field);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"smi field checks".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1146_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"store smi field".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1669_VALUE.p() }),
            ),
        );
        Self::handle_store_field_and_return(
            this,
            handler_word,
            holder,
            value,
            optional::<TNode<Float64T>>::from_nullopt_t(NULLOPT),
            Representation::smi(),
            mode,
            miss,
        );
        bind!(this, if_double_field);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"double field checks".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1551_VALUE.p() }),
            ),
        );
        // V8_ENABLE_UNDEFINED_DOUBLE
        let double_value = CodeStubAssembler::try_tagged_to_float64(
            this as *mut CodeStubAssembler,
            value,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            miss,
        );
        Self::check_descriptor_considers_numbers_mutable(this, handler_word, holder, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"store double field".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1237_VALUE.p() }),
            ),
        );
        Self::handle_store_field_and_return(
            this,
            handler_word,
            holder,
            value,
            optional::<TNode<Float64T>>::from_v_ref(double_value),
            Representation::double(),
            mode,
            miss,
        );
    }

    pub unsafe fn check_heap_object_type_matches_descriptor(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        value: TNode<Object>,
        mode: StoreICMode,
        bailout: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            bailout,
            GotoHint::None,
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        match mode {
            StoreICMode::Default => {
                // Skip field type check in favor of constant value check when storing
                // to constant field.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                            { BIT_FIELD_SHIFT_0 },
                            { BitFieldStoreHandlerKind::MASK_STORE_HANDLER_KIND },
                        >(
                            this as *mut CodeStubAssembler, handler_word
                        )),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            StoreHandlerKind::ConstField as i32,
                        )),
                    )),
                    done,
                    GotoHint::None,
                );
            }
            StoreICMode::DefineNamedOwn | StoreICMode::DefineNamedOwnInLiteral | StoreICMode::DefineKeyedOwn => {}
        }
        let descriptor = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                10,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_10::MASK_U32 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let field_type = Self::load_descriptor_value_or_field_type(
            this,
            CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_object(holder),
            ),
            descriptor,
        );
        let any_type = FieldType::any().base.base.ptr();
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(field_type),
                TNode::<UnionObject>::from_t_node_object(CodeAssembler::bitcast_word_to_tagged(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        any_type as isize,
                    )),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1865_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        // Check that value type matches the field type.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        cast_2!(this, value),
                    )),
                )),
                TNode::<UnionObject>::from_t_node_maybe_object(field_type),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1137_VALUE.p() }),
            )),
            done,
            bailout,
            BranchHint::None,
        );
        bind!(this, done);
    }

    /// Double fields store double values in a mutable box, where stores are
    /// writes into this box rather than HeapNumber assignment.
    pub unsafe fn check_descriptor_considers_numbers_mutable(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        holder: TNode<JSObject>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        // We have to check that the representation is Double. Checking the value
        // (either in the field or being assigned) is not enough, as we could have
        // transitioned to Tagged but still be holding a HeapNumber, which would no
        // longer be allowed to be mutable.

        // TODO(leszeks): We could skip the representation check in favor of a
        // constant value check in handle_store_field_and_return here, but then
        // handle_store_field_and_return would need an IsHeapNumber check in case both the
        // representation changed and the value is no longer a HeapNumber.
        let descriptor_entry = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                10,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_10::MASK_U32 },
            >(this as *mut CodeStubAssembler, handler_word)),
        );
        let descriptors = CodeStubAssembler::load_map_descriptors(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_object(holder),
            ),
        );
        let details = CodeStubAssembler::load_details_by_descriptor_entry(
            this as *mut CodeStubAssembler,
            descriptors,
            descriptor_entry,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_equal_in_word32::<
                { BitFieldU32_6_3::MASK_U32 },
                6,
                3,
                { BitFieldU32_6_3::MAX },
                { BIT_FIELD_SHIFT_6 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(details),
                RepresentationKind::Double as u32,
            )),
            bailout,
            GotoHint::None,
        );
    }

    pub unsafe fn goto_if_not_same_number_bit_pattern(
        this: *mut Self,
        left: TNode<Float64T>,
        right: TNode<Float64T>,
        miss: *mut CodeAssemblerLabel,
    ) {
        if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
            // Single 64-bit compare on 64-bit archs (x64, arm64): bit-cast both
            // values to a 64-bit integer and compare. Replaces the previous two
            // 32-bit Word32Equal checks (with two sequential branches) by one
            // word64_equal + one branch on the store_field ConstField fast path
            // (every redundant constant double store hits this).
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word64_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_int64_t(CodeAssembler::bitcast_float64_to_int64(
                        &raw mut (*this).base.base_code_assembler,
                        left,
                    )),
                    TNode::<Word64T>::from_t_node_int64_t(CodeAssembler::bitcast_float64_to_int64(
                        &raw mut (*this).base.base_code_assembler,
                        right,
                    )),
                )),
                miss,
                GotoHint::None,
            );
        } else {
            let lhs_hi = CodeAssembler::float64_extract_high_word32(&raw mut (*this).base.base_code_assembler, left);
            let rhs_hi = CodeAssembler::float64_extract_high_word32(&raw mut (*this).base.base_code_assembler, right);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(lhs_hi),
                    TNode::<Word32T>::from_t_node_uint32_t(rhs_hi),
                )),
                miss,
                GotoHint::None,
            );
            let lhs_lo = CodeAssembler::float64_extract_low_word32(&raw mut (*this).base.base_code_assembler, left);
            let rhs_lo = CodeAssembler::float64_extract_low_word32(&raw mut (*this).base.base_code_assembler, right);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(lhs_lo),
                    TNode::<Word32T>::from_t_node_uint32_t(rhs_lo),
                )),
                miss,
                GotoHint::None,
            );
        }
    }

    pub unsafe fn handle_store_field_and_return(
        this: *mut Self,
        handler_word: TNode<Word32T>,
        mut holder: TNode<JSObject>,
        value: TNode<Object>,
        mut double_value: optional<TNode<Float64T>>,
        representation: Representation,
        mode: StoreICMode,
        miss: *mut CodeAssemblerLabel,
    ) {
        let store_value_as_double = representation.is_double();
        let maybe_initializing_store: bool = match mode {
            StoreICMode::DefineNamedOwn | StoreICMode::DefineNamedOwnInLiteral | StoreICMode::DefineKeyedOwn => true,
            StoreICMode::Default => false,
        };
        let is_inobject = CodeStubAssembler::is_set_word32::<{ BitFieldBool16::MASK_BOOL }>(
            this as *mut CodeStubAssembler,
            handler_word,
        );
        let mut property_storage: TNode<HeapObject> = {
            rt::temp!(t, function_2<TNode<HeapObject>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<HeapObject>>::construct::<AccessorAssemblerHandleStoreFieldAndReturnClosure_2>(
                t.p(),
                AccessorAssemblerHandleStoreFieldAndReturnClosure_2 { holder: &raw mut holder },
            );
            CodeStubAssembler::select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                this as *mut CodeStubAssembler,
                is_inobject,
                t.live(),
                {
                    function_2::<TNode<HeapObject>>::construct::<AccessorAssemblerHandleStoreFieldAndReturnClosure>(
                        t_2.p(),
                        AccessorAssemblerHandleStoreFieldAndReturnClosure { this_: this, holder: &raw mut holder },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        let offset_in_words = CodeStubAssembler::decode_word_from_word32::<
            u32,
            20,
            11,
            u32,
            { BIT_FIELD_SHIFT_20 },
            { BitFieldU32_20::MASK_U32 },
        >(this as *mut CodeStubAssembler, handler_word);
        let mut offset = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::times_tagged_size_uint_ptr_t(
                this as *mut CodeStubAssembler,
                offset_in_words,
            )),
        );
        // For Double fields, we want to mutate the current double-value
        // field rather than changing it to point at a new HeapNumber.
        if store_value_as_double {
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                actual_property_storage = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(property_storage, &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                actual_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(offset, &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                property_and_offset_ready = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Store the double value directly into the mutable HeapNumber.
            let field = CodeStubAssembler::load_object_field_int_ptr_t(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(actual_property_storage, cast_2!(this, field));
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                actual_offset,
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    offset_of!(HeapNumber, value) as isize,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, property_and_offset_ready);
            bind!(this, property_and_offset_ready);
            property_storage = TypedCodeAssemblerVariable::<HeapObject>::value(actual_property_storage);
            offset = TypedCodeAssemblerVariable::<IntPtrT>::value(actual_offset);
        }
        // Do constant value check if necessary. In
        // StoreICMode::DefineNamedOwnInLiteral, we can store to const fields without
        // invalidating the constness because the freshly created literal object is
        // not yet observable.
        rt::object!(
            do_store = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        match mode {
            StoreICMode::DefineNamedOwnInLiteral => {
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_store);
            }
            StoreICMode::Default | StoreICMode::DefineNamedOwn | StoreICMode::DefineKeyedOwn => {
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                            { BIT_FIELD_SHIFT_0 },
                            { BitFieldStoreHandlerKind::MASK_STORE_HANDLER_KIND },
                        >(
                            this as *mut CodeStubAssembler, handler_word
                        )),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            StoreHandlerKind::ConstField as i32,
                        )),
                    )),
                    do_store,
                    GotoHint::None,
                );
                if store_value_as_double {
                    let current_value = CodeStubAssembler::load_object_field_int_ptr_t_float64_t(
                        this as *mut CodeStubAssembler,
                        property_storage,
                        offset,
                    );
                    Self::goto_if_not_same_number_bit_pattern(
                        this,
                        current_value,
                        *optional::<TNode<Float64T>>::deref_mut(&raw mut double_value),
                        miss,
                    );
                    CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, value);
                } else {
                    let current_value = CodeStubAssembler::load_object_field_int_ptr_t(
                        this as *mut CodeStubAssembler,
                        property_storage,
                        offset,
                    );
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionObject>::from_t_node_object(current_value),
                            TNode::<UnionObject>::from_t_node_object(value),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_602_VALUE.p() }),
                        )),
                        miss,
                        GotoHint::None,
                    );
                    CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, value);
                }
            }
        }
        bind!(this, do_store);
        // Do the store.
        if store_value_as_double {
            CodeStubAssembler::store_object_field_no_write_barrier::<
                Float64T,
                { MachineRepresentationOf_3::<Float64T>::VALUE as u8 },
            >(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
                *optional::<TNode<Float64T>>::deref_mut(&raw mut double_value),
            );
            if maybe_initializing_store {
                // Migrate UninitializedHeapNumber to mutable HeapNumber.
                CodeStubAssembler::store_map_no_write_barrier(
                    this as *mut CodeStubAssembler,
                    property_storage,
                    RootIndex::HeapNumberMap,
                );
            }
        } else if representation.is_smi() {
            let value_smi =
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    value,
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::store_object_field_no_write_barrier::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(this as *mut CodeStubAssembler, property_storage, offset, value_smi);
        } else {
            CodeStubAssembler::store_object_field_int_ptr_t_object(
                this as *mut CodeStubAssembler,
                property_storage,
                offset,
                value,
            );
        }
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleStoreFieldAndReturnClosure_2 {
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssemblerHandleStoreFieldAndReturnClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> { *(*this).holder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerHandleStoreFieldAndReturnClosure {
    pub this_: *mut AccessorAssembler,
    pub holder: *mut TNode<JSObject>,
}

impl AccessorAssemblerHandleStoreFieldAndReturnClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::load_fast_properties(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<JSReceiver>::from_t_node_js_object(*(*this).holder),
            true,
        )
    }
}

impl Call<TNode<JSObject>, 0> for AccessorAssemblerHandleStoreFieldAndReturnClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSObject> {
        AccessorAssemblerHandleStoreFieldAndReturnClosure_2::call(this)
    }
}

impl Call<TNode<HeapObject>, 0> for AccessorAssemblerHandleStoreFieldAndReturnClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        AccessorAssemblerHandleStoreFieldAndReturnClosure::call(this)
    }
}

impl AccessorAssembler {
    /// Extends properties backing store by JSObject::FIELDS_ADDED elements,
    /// returns updated properties backing store.
    pub unsafe fn extend_properties_backing_store(
        this: *mut Self,
        object: TNode<HeapObject>,
        index: TNode<IntPtrT>,
    ) -> TNode<PropertyArray> {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"[ Extend storage".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1074_VALUE.p() }),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_properties = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_encoded_hash = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_length = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let properties = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            object,
            offset_of!(JSObject, base.properties_or_hash) as i32,
        );
        rt::object!(
            if_smi_hash = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_property_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            extend_store = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(properties),
            )),
            if_smi_hash,
            if_property_array,
            BranchHint::None,
        );
        bind!(this, if_smi_hash);
        let hash = CodeStubAssembler::smi_to_int32(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                properties,
                rt::EMPTY.as_ptr(),
            )),
        );
        let encoded_hash = CodeAssembler::word32_shl(
            &raw mut (*this).base.base_code_assembler,
            hash,
            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, BIT_FIELD_SHIFT_10),
        );
        TypedCodeAssemblerVariable::<Int32T>::assign(var_encoded_hash, encoded_hash);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_length,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            var_properties,
            TNode::<HeapObject>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, extend_store);
        bind!(this, if_property_array);
        TypedCodeAssemblerVariable::<HeapObject>::assign(var_properties, cast_2!(this, properties));
        let length_and_hash_int32 = CodeStubAssembler::load_and_untag_to_word32_object_field(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
            offset_of!(PropertyArray, length_and_hash) as i32,
        );
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_encoded_hash,
            CodeAssembler::word32_and(
                &raw mut (*this).base.base_code_assembler,
                length_and_hash_int32,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    BitFieldI32_10_20::MASK_I32 as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_length,
            CodeAssembler::change_int32_to_int_ptr(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    length_and_hash_int32,
                    CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        BitFieldI32_0_10::MASK_I32 as i32,
                    ),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, extend_store);
        bind!(this, extend_store);
        {
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                var_new_properties = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Previous property deletion could have left behind unused backing store
            // capacity even for a map that think it doesn't have any unused fields.
            // Perform a bounds check to see if we actually have to grow the array.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(index),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::parameter_to_int_ptr_int_ptr_t(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                    )),
                )),
                done,
                GotoHint::None,
            );
            let delta = CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                JSObject::FIELDS_ADDED as isize,
            );
            let new_capacity = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                delta,
            );
            // Grow properties array.
            // The size of a new properties backing store is guaranteed to be small
            // enough that the new backing store will be allocated in new space.
            let new_properties =
                CodeStubAssembler::allocate_property_array(this as *mut CodeStubAssembler, new_capacity);
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                var_new_properties,
                TNode::<HeapObject>::from_t_node_property_array(new_properties),
            );
            CodeStubAssembler::fill_property_array_with_undefined(
                this as *mut CodeStubAssembler,
                new_properties,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                new_capacity,
            );
            // |new_properties| is guaranteed to be in new space, so we can skip
            // the write barrier.
            CodeStubAssembler::copy_property_array_values(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
                new_properties,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_length),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
                StrongAlias::<DestroySourceTag, bool>::from_move(true),
            );
            let new_capacity_int32 =
                CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, new_capacity);
            let new_length_and_hash_int32 = CodeAssembler::word32_or(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_encoded_hash),
                new_capacity_int32,
            );
            CodeStubAssembler::store_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_property_array(new_properties),
                offset_of!(PropertyArray, length_and_hash) as i32,
                CodeStubAssembler::smi_from_int32(this as *mut CodeStubAssembler, new_length_and_hash_int32),
            );
            CodeStubAssembler::store_object_field_object(
                this as *mut CodeStubAssembler,
                object,
                offset_of!(JSObject, base.properties_or_hash) as i32,
                TNode::<Object>::from_t_node_property_array(new_properties),
            );
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"] Extend storage".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_377_VALUE.p() }),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, done);
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_array_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_new_properties),
                rt::EMPTY.as_ptr(),
            ))
        }
    }

    pub unsafe fn emit_fast_elements_bounds_check(
        this: *mut Self,
        object: TNode<JSObject>,
        elements: TNode<FixedArrayBase>,
        intptr_index: TNode<IntPtrT>,
        is_jsarray_condition: TNode<BoolT>,
        miss: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_length = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Fast elements bounds check".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1532_VALUE.p() }),
            ),
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            length_loaded = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_length as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(is_jsarray_condition),
            if_array,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_length,
            CodeStubAssembler::load_fixed_array_base_length(this as *mut CodeStubAssembler, elements),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, length_loaded);
        bind!(this, if_array);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_length,
            CodeStubAssembler::positive_smi_untag(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_fast_js_array_length(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<JSObject, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<
                        JSObject,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, length_loaded);
        bind!(this, length_loaded);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_length)),
            )),
            miss,
            GotoHint::None,
        );
    }

    pub unsafe fn emit_element_load(
        this: *mut Self,
        object: TNode<HeapObject>,
        elements_kind: TNode<Word32T>,
        intptr_index: TNode<IntPtrT>,
        is_jsarray_condition: TNode<BoolT>,
        if_hole: *mut CodeAssemblerLabel,
        rebox_double: *mut CodeAssemblerLabel,
        var_double_value: *mut TypedCodeAssemblerVariable<Float64T>,
        unimplemented_elements_kind: *mut CodeAssemblerLabel,
        out_of_bounds: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
        access_mode: LoadAccessMode,
    ) {
        rt::object!(
            if_rab_gsab_typed_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_typed_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast_packed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast_holey = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast_double = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast_holey_double = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_nonfast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_dictionary = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base_code_assembler,
                elements_kind,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND as i32,
                )),
            )),
            if_nonfast,
            if_fast,
            BranchHint::None,
        );
        bind!(this, if_fast);
        {
            let elements = TorqueGeneratedExportedMacrosAssembler::LoadJSObjectElements(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            Self::emit_fast_elements_bounds_check(
                this,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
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
            let mut labels: [*mut CodeAssemblerLabel; 12] = [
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
            CodeAssembler::switch_i32(
                &raw mut (*this).base.base_code_assembler,
                elements_kind.to_node_ptr(),
                unimplemented_elements_kind,
                &raw mut kinds as *const i32,
                &raw mut labels as *mut *mut CodeAssemblerLabel,
                arraysize!(kinds),
            );
            bind!(this, if_fast_packed);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"fast packed elements".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1793_VALUE.p() }),
                ),
            );
            {
                let mut t = rt::room!(CodeAssemblerCheckedNode<FixedArrayBase, true>);
                ExitPoint::return_(
                    exit_point,
                    if matches!(access_mode, LoadAccessMode::Has) {
                        TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                            this as *mut CodeStubAssembler,
                        ))
                    } else {
                        t = CodeAssembler::cast_t_node::<FixedArrayBase>(
                            &raw mut (*this).base.base_code_assembler,
                            elements,
                            rt::EMPTY.as_ptr(),
                        );
                        CodeStubAssembler::unsafe_load_fixed_array_element(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&raw mut t),
                            intptr_index,
                            0,
                        )
                    },
                );
            }
            bind!(this, if_fast_holey);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"fast holey elements".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1591_VALUE.p() }),
                ),
            );
            let element = CodeStubAssembler::unsafe_load_fixed_array_element(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                        &raw mut (*this).base.base_code_assembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                intptr_index,
                0,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(element),
                    TNode::<UnionObject>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_186_VALUE.p() }),
                )),
                if_hole,
                GotoHint::None,
            );
            ExitPoint::return_(
                exit_point,
                if matches!(access_mode, LoadAccessMode::Has) {
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    ))
                } else {
                    element
                },
            );
            bind!(this, if_fast_double);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"packed double elements".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1602_VALUE.p() }),
                ),
            );
            if matches!(access_mode, LoadAccessMode::Has) {
                ExitPoint::return_(
                    exit_point,
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            } else {
                TypedCodeAssemblerVariable::<Float64T>::assign(
                    var_double_value,
                    CodeStubAssembler::load_fixed_double_array_element(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                                &raw mut (*this).base.base_code_assembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        intptr_index,
                        std::ptr::null_mut::<CodeAssemblerLabel>(),
                        std::ptr::null_mut::<CodeAssemblerLabel>(),
                        MachineType::Float64(),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, rebox_double);
            }
            bind!(this, if_fast_holey_double);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"holey double elements".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_490_VALUE.p() }),
                ),
            );
            if matches!(access_mode, LoadAccessMode::Has) {
                CodeStubAssembler::load_fixed_double_array_element(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                        &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                            &raw mut (*this).base.base_code_assembler,
                            elements,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    intptr_index,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                    if_hole,
                    MachineType::None_(),
                );
                ExitPoint::return_(
                    exit_point,
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            } else {
                TypedCodeAssemblerVariable::<Float64T>::assign(
                    var_double_value,
                    CodeStubAssembler::load_fixed_double_array_element(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                                &raw mut (*this).base.base_code_assembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        intptr_index,
                        if_hole,
                        if_hole,
                        MachineType::Float64(),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, rebox_double);
            }
        }
        bind!(this, if_nonfast);
        {
            rt::object!(
                uint8_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                int8_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                uint16_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                int16_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                uint32_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                int32_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                float32_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                float64_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                bigint64_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                biguint64_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                float16_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            const {
                assert!(
                    ElementsKind::LAST_ELEMENTS_KIND as i32
                        == ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                )
            };
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    elements_kind,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                    )),
                )),
                if_rab_gsab_typed_array,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    elements_kind,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                    )),
                )),
                if_typed_array,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    elements_kind,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::DICTIONARY_ELEMENTS as i32,
                    )),
                )),
                if_dictionary,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, unimplemented_elements_kind);
            bind!(this, if_dictionary);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"dictionary elements".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1431_VALUE.p() }),
                ),
            );
            if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            JSObject::MAX_ELEMENT_INDEX as isize,
                        )),
                        TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                    )),
                    out_of_bounds,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            0,
                        )),
                    )),
                    out_of_bounds,
                    GotoHint::None,
                );
            }
            let elements = TorqueGeneratedExportedMacrosAssembler::LoadJSObjectElements(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::basic_load_number_dictionary_element(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_number_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                        &raw mut (*this).base.base_code_assembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                intptr_index,
                miss,
                if_hole,
            ));
            ExitPoint::return_(
                exit_point,
                if matches!(access_mode, LoadAccessMode::Has) {
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    ))
                } else {
                    value
                },
            );
            {
                rt::object!(
                    TypedCodeAssemblerVariable<RawPtrT>,
                    data_ptr = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                bind!(this, if_rab_gsab_typed_array);
                {
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"rab gsab typed elements".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_621_VALUE.p() }),
                        ),
                    );
                    rt::object!(
                        variable_length = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        normal = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        length_check_ok = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let array = <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_typed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let buffer = CodeStubAssembler::load_js_array_buffer_view_buffer(
                        this as *mut CodeStubAssembler,
                        TNode::<JSArrayBufferView>::from_t_node_js_typed_array(array),
                    );
                    // Bounds check (incl. detachedness check).
                    let length = CodeStubAssembler::load_variable_length_js_typed_array_length(
                        this as *mut CodeStubAssembler,
                        array,
                        buffer,
                        TypedArrayAccessMode::Read,
                        miss,
                        optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
                    );
                    CodeAssembler::branch_integral_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                            TNode::<WordT>::from_t_node_uint_ptr_t(length),
                        )),
                        length_check_ok,
                        out_of_bounds,
                        BranchHint::None,
                    );
                    bind!(this, length_check_ok);
                    if matches!(access_mode, LoadAccessMode::Has) {
                        ExitPoint::return_(
                            exit_point,
                            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                                this as *mut CodeStubAssembler,
                            )),
                        );
                    } else {
                        TypedCodeAssemblerVariable::<RawPtrT>::assign(
                            data_ptr,
                            CodeStubAssembler::load_js_typed_array_data_ptr(this as *mut CodeStubAssembler, array),
                        );
                        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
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
                        let typed_elements_kind_count = (ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND
                            as i32
                            - ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
                            + 1) as usize;
                        CodeAssembler::switch_i32(
                            &raw mut (*this).base.base_code_assembler,
                            elements_kind.to_node_ptr(),
                            miss,
                            &raw mut elements_kinds as *const i32,
                            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
                            typed_elements_kind_count,
                        );
                    }
                }
                bind!(this, if_typed_array);
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"typed elements".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1290_VALUE.p() }),
                    ),
                );
                // Check if buffer has been detached.
                let buffer = CodeStubAssembler::load_js_array_buffer_view_buffer(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_array_buffer_view_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        buffer,
                    )),
                    miss,
                    GotoHint::None,
                );
                // Bounds check.
                let length = CodeStubAssembler::load_js_typed_array_length(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_typed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                        TNode::<WordT>::from_t_node_uint_ptr_t(length),
                    )),
                    out_of_bounds,
                    GotoHint::None,
                );
                if matches!(access_mode, LoadAccessMode::Has) {
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                } else {
                    TypedCodeAssemblerVariable::<RawPtrT>::assign(
                        data_ptr,
                        CodeStubAssembler::load_js_typed_array_data_ptr(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_typed_array_t_node(
                                &mut CodeAssembler::cast_t_node::<HeapObject>(
                                    &raw mut (*this).base.base_code_assembler,
                                    object,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    );
                    let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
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
                    CodeAssembler::switch_i32(
                        &raw mut (*this).base.base_code_assembler,
                        elements_kind.to_node_ptr(),
                        miss,
                        &raw mut elements_kinds as *const i32,
                        &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
                        typed_elements_kind_count,
                    );
                }
                if !matches!(access_mode, LoadAccessMode::Has) {
                    bind!(this, uint8_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"UINT8_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() }),
                        ),
                    ); // Handles UINT8_CLAMPED_ELEMENTS too.
                    let element = TNode::<Int32T>::from_t_node_uint8_t(CodeAssembler::load_with_offset_uint8_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                    ));
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    bind!(this, int8_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"INT8_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_237_VALUE.p() }),
                        ),
                    );
                    let element = TNode::<Int32T>::from_t_node_int8_t(CodeAssembler::load_with_offset_int8_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                    ));
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    bind!(this, uint16_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"UINT16_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1766_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            1,
                        )),
                    );
                    let element = TNode::<Int32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    ));
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    bind!(this, int16_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"INT16_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1429_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            1,
                        )),
                    );
                    let element = TNode::<Int32T>::from_t_node_int16_t(CodeAssembler::load_with_offset_int16_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    ));
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    bind!(this, uint32_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"UINT32_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_211_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::load_with_offset_uint32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    );
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint32_to_tagged(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    bind!(this, int32_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"INT32_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_401_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::load_with_offset_int32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    );
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged(
                            this as *mut CodeStubAssembler,
                            element,
                        )),
                    );
                    bind!(this, float16_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"FLOAT16_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1860_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            1,
                        )),
                    );
                    let raw_element = CodeAssembler::load_with_offset_float16_raw_bits_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    );
                    TypedCodeAssemblerVariable::<Float64T>::assign(
                        var_double_value,
                        CodeStubAssembler::change_float16_to_float64(this as *mut CodeStubAssembler, raw_element),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, rebox_double);
                    bind!(this, float32_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"FLOAT32_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1577_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            2,
                        )),
                    );
                    let element = CodeAssembler::load_with_offset_float32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    );
                    TypedCodeAssemblerVariable::<Float64T>::assign(
                        var_double_value,
                        CodeAssembler::change_float32_to_float64(&raw mut (*this).base.base_code_assembler, element),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, rebox_double);
                    bind!(this, float64_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"FLOAT64_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1012_VALUE.p() }),
                        ),
                    );
                    let index = CodeAssembler::word_shl(
                        &raw mut (*this).base.base_code_assembler,
                        intptr_index,
                        TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            3,
                        )),
                    );
                    let element = CodeAssembler::load_with_offset_float64_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr).to_node_ptr(),
                        TNode::<WordT>::from_t_node_int_ptr_t(index),
                    );
                    TypedCodeAssemblerVariable::<Float64T>::assign(var_double_value, element);
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, rebox_double);
                    bind!(this, bigint64_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"BIGINT64_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1517_VALUE.p() }),
                        ),
                    );
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_numeric(
                            CodeStubAssembler::load_fixed_typed_array_element_as_tagged(
                                this as *mut CodeStubAssembler,
                                TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr),
                                CodeAssembler::unsigned_word_t(
                                    &raw mut (*this).base.base_code_assembler,
                                    TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                                ),
                                ElementsKind::BIGINT64_ELEMENTS,
                            ),
                        ),
                    );
                    bind!(this, biguint64_elements);
                    CodeAssembler::comment_message_with_source_location(
                        &raw mut (*this).base.base_code_assembler,
                        MessageWithSourceLocation::new(
                            c"BIGUINT64_ELEMENTS".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1040_VALUE.p() }),
                        ),
                    );
                    ExitPoint::return_(
                        exit_point,
                        TNode::<Object>::from_t_node_numeric(
                            CodeStubAssembler::load_fixed_typed_array_element_as_tagged(
                                this as *mut CodeStubAssembler,
                                TypedCodeAssemblerVariable::<RawPtrT>::value(data_ptr),
                                CodeAssembler::unsigned_word_t(
                                    &raw mut (*this).base.base_code_assembler,
                                    TNode::<WordT>::from_t_node_int_ptr_t(intptr_index),
                                ),
                                ElementsKind::BIGUINT64_ELEMENTS,
                            ),
                        ),
                    );
                }
            }
        }
    }

    pub unsafe fn invalidate_validity_cell_if_prototype(
        this: *mut Self,
        map: TNode<Map>,
        mut maybe_bitfield3: optional<TNode<Uint32T>>,
    ) {
        rt::object!(
            is_prototype = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            cont = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let bitfield3: TNode<Uint32T> = if maybe_bitfield3.to_bool() {
            *optional::<TNode<Uint32T>>::value_mut(&raw mut maybe_bitfield3)
        } else {
            CodeStubAssembler::load_map_bit_field3(this as *mut CodeStubAssembler, map)
        };
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(bitfield3),
                BitFieldBool20::MASK_BOOL,
            )),
            is_prototype,
            cont,
            BranchHint::None,
        );
        bind!(this, is_prototype);
        let maybe_prototype_info = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_map(map),
            offset_of!(Map, transitions_or_prototype_info) as i32,
        );
        // If there's no prototype info then there's nothing to invalidate.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(maybe_prototype_info),
            )),
            cont,
            GotoHint::None,
        );
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::invalidate_prototype_chains_function(),
        );
        CodeAssembler::call_c_function_machine_type_optional::<Map>(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<Map>>(MachineType::AnyTagged(), map),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, cont);
        bind!(this, cont);
    }

    // KeyedLoadIC_Generic implementation.

    pub unsafe fn generic_element_load(
        this: *mut Self,
        lookup_start_object: TNode<UnionBigInt_2>,
        lookup_start_object_map: TNode<Map>,
        lookup_start_object_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        slow: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_420_VALUE.p() }),
            ),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            if_custom = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_element_hole = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_oob = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            if_custom,
            GotoHint::None,
        );
        let elements_kind =
            CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, lookup_start_object_map);
        let is_jsarray_condition = CodeStubAssembler::is_js_array_instance_type(
            this as *mut CodeStubAssembler,
            lookup_start_object_instance_type,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_double_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            rebox_double = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_double_value as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Unimplemented elements kinds fall back to a runtime call.
        let unimplemented_elements_kind = slow;
        Self::emit_element_load(
            this,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(lookup_start_object),
            TNode::<Word32T>::from_t_node_int32_t(elements_kind),
            index,
            is_jsarray_condition,
            if_element_hole,
            rebox_double,
            var_double_value,
            unimplemented_elements_kind,
            if_oob,
            slow,
            &raw mut direct_exit,
            LoadAccessMode::Load,
        );
        bind!(this, rebox_double);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Float64T>::value(var_double_value),
            )),
        );
        bind!(this, if_oob);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"out of bounds".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1279_VALUE.p() }),
            ),
        );
        // On TypedArrays, all OOB loads (positive and negative) return undefined
        // without ever checking the prototype chain.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array_instance_type(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            return_undefined,
            GotoHint::None,
        );
        // Positive OOB indices within elements index range are effectively the same
        // as hole loads. Larger keys and negative keys are named loads.
        if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(index),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        JSObject::MAX_ELEMENT_INDEX as isize,
                    )),
                )),
                if_element_hole,
                slow,
                BranchHint::None,
            );
        } else {
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(index),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                slow,
                if_element_hole,
                BranchHint::None,
            );
        }
        bind!(this, if_element_hole);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"found the hole".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1643_VALUE.p() }),
            ),
        );
        Self::branch_if_prototypes_have_no_elements(this, lookup_start_object_map, return_undefined, slow);
        bind!(this, if_custom);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"check if string".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1388_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            slow,
            GotoHint::None,
        );
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"load string character".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1779_VALUE.p() }),
            ),
        );
        let length = CodeStubAssembler::load_string_length_as_word(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<
                UnionBigInt_2,
            >(
                &raw mut (*this).base.base_code_assembler,
                lookup_start_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(index),
                TNode::<WordT>::from_t_node_int_ptr_t(length),
            )),
            slow,
            GotoHint::None,
        );
        CodeAssembler::tail_call_builtin_builtin::<UnionBigInt_2, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::StringCharAt,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            lookup_start_object,
            index,
        );
        bind!(this, return_undefined);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    pub unsafe fn generic_property_load(
        this: *mut Self,
        lookup_start_object: TNode<UnionBigInt_2>,
        lookup_start_object_map: TNode<Map>,
        lookup_start_object_instance_type: TNode<Int32T>,
        p: *const LoadICParameters,
        slow: *mut CodeAssemblerLabel,
        use_stub_cache: AccessorAssemblerUseStubCache,
    ) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"key is unique name".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_135_VALUE.p() }),
            ),
        );
        rt::object!(
            if_found_on_lookup_start_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_property_dictionary = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            lookup_prototype_chain = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            special_receiver = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            LoadICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        // Receivers requiring non-standard accesses (interceptors, access
        // checks, strings and string wrappers) are handled in the runtime.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_instance_type(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
            )),
            special_receiver,
            GotoHint::None,
        );
        // Check if the lookup_start_object has fast or slow properties.
        let bitfield3 = CodeStubAssembler::load_map_bit_field3(this as *mut CodeStubAssembler, lookup_start_object_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool21::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(bitfield3),
            )),
            if_property_dictionary,
            GotoHint::None,
        );
        {
            // Try looking up the property on the lookup_start_object; if unsuccessful,
            // look for a handler in the stub cache.
            let descriptors =
                CodeStubAssembler::load_map_descriptors(this as *mut CodeStubAssembler, lookup_start_object_map);
            rt::object!(
                if_descriptor_found = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_stub_cache = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            let notfound: *mut CodeAssemblerLabel =
                if matches!(use_stub_cache, AccessorAssemblerUseStubCache::UseStubCache) {
                    try_stub_cache
                } else {
                    lookup_prototype_chain
                };
            CodeStubAssembler::descriptor_lookup(
                this as *mut CodeStubAssembler,
                name,
                descriptors,
                bitfield3,
                if_descriptor_found,
                var_name_index,
                notfound,
            );
            bind!(this, if_descriptor_found);
            CodeStubAssembler::load_property_from_fast_object(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_any_not_smi(lookup_start_object),
                lookup_start_object_map,
                descriptors,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                var_details,
                var_value,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_found_on_lookup_start_object);
            if matches!(use_stub_cache, AccessorAssemblerUseStubCache::UseStubCache) {
                rt::object!(
                    stub_cache = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                bind!(this, try_stub_cache);
                // When there is no feedback vector don't use stub cache.
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        this as *mut CodeStubAssembler,
                        TNode::<Object>::from_t_node_heap_object(LoadICParameters::vector(p)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1530_VALUE.p() }),
                    )),
                    stub_cache,
                    GotoHint::None,
                );
                // Fall back to the slow path for private symbols.
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        TNode::<HeapObject>::from_t_node_name(name),
                    )),
                    slow,
                    lookup_prototype_chain,
                    BranchHint::None,
                );
                bind!(this, stub_cache);
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"stub cache probe for fast property load".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1844_VALUE.p() }),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<UnionHeapObject>,
                    var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    found_handler = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        var_handler as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    stub_cache_miss = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                Self::try_probe_stub_cache(
                    this,
                    Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler)),
                    TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(lookup_start_object),
                    lookup_start_object_map,
                    name,
                    found_handler,
                    var_handler,
                    stub_cache_miss,
                );
                bind!(this, found_handler);
                {
                    rt::object!(lazy_p = LazyLoadICParameters::construct(p));
                    Self::handle_load_ic_handler_case(
                        this,
                        lazy_p,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                        stub_cache_miss,
                        &raw mut direct_exit,
                        ICMode::NonGlobalIC,
                        OnNonExistent::ReturnUndefined,
                        ElementSupport::OnlyProperties,
                        LoadAccessMode::Load,
                    );
                }
                bind!(this, stub_cache_miss);
                // TODO(jkummerow): Check if the property exists on the prototype
                // chain. If it doesn't, then there's no point in missing.
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"KeyedLoadGeneric_miss".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1897_VALUE.p() }),
                    ),
                );
                CodeAssembler::tail_call_runtime_t_node_t_node_t_node::<
                    UnionHeapNumberBigInt,
                    Name,
                    TaggedIndex,
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::KeyedLoadIC_Miss,
                    TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
                    LoadICParameters::receiver_and_lookup_start_object(p),
                    name,
                    LoadICParameters::slot(p),
                    LoadICParameters::vector(p),
                );
            }
        }
        bind!(this, if_property_dictionary);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"dictionary property load".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_253_VALUE.p() }),
                ),
            );
            // We checked for LAST_CUSTOM_ELEMENTS_RECEIVER before, which rules out
            // seeing global objects here (which would need special handling).

            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_slow_properties(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionBigInt_2>(
                                &raw mut (*this).base.base_code_assembler,
                                lookup_start_object,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::name_dictionary_lookup::<
                NameDictionary,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            >(
                this as *mut CodeStubAssembler,
                properties,
                name,
                dictionary_found,
                var_name_index,
                lookup_prototype_chain,
                LookupMode::FindExisting,
            );
            bind!(this, dictionary_found);
            CodeStubAssembler::load_property_from_dictionary_name_dictionary(
                this as *mut CodeStubAssembler,
                properties,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                var_details,
                var_value,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_found_on_lookup_start_object);
        }
        bind!(this, if_found_on_lookup_start_object);
        let expected_receiver_mode: ExpectedReceiverMode = if LoadICParameters::is_load_super_ic(p) {
            ExpectedReceiverMode::ExpectingAnyReceiver
        } else {
            ExpectedReceiverMode::ExpectingJSReceiver
        };
        let value = <CodeAssemblerCheckedNode<Object, true>>::to_js_any_or_shared_function_info_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::call_getter_if_accessor_and_bailout_on_lazy_closures(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                    optional::<TNode<JSReceiver>>::from_v_checked_node::<UnionBigInt_2>(
                        &mut CodeAssembler::cast_t_node::<UnionBigInt_2>(
                            &raw mut (*this).base.base_code_assembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
                    LoadICParameters::context(p),
                    LoadICParameters::receiver(p),
                    expected_receiver_mode,
                    LoadICParameters::name(p),
                    slow,
                    GetOwnPropertyMode::CallJSGetterDontUseCachedName,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::goto_if_lazy_closure(this as *mut CodeStubAssembler, value, slow);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any_or_shared_function_info(value),
        );
        bind!(this, lookup_prototype_chain);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Map>,
                var_holder_map = TypedCodeAssemblerVariable::<Map>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAP as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Int32T>,
                var_holder_instance_type = TypedCodeAssemblerVariable::<Int32T>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                return_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_private_symbol = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[
                            var_holder_map as *mut CodeAssemblerVariable,
                            var_holder_instance_type as *mut CodeAssemblerVariable
                        ] as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            TypedCodeAssemblerVariable::<Map>::assign(var_holder_map, lookup_start_object_map);
            TypedCodeAssemblerVariable::<Int32T>::assign(var_holder_instance_type, lookup_start_object_instance_type);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<HeapObject>::from_t_node_name(name),
                )),
                is_private_symbol,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
            bind!(this, loop_);
            {
                // Bailout if it can be an integer indexed exotic case.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array_instance_type(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Int32T>::value(var_holder_instance_type),
                    )),
                    slow,
                    GotoHint::None,
                );
                let proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Map>::value(var_holder_map),
                ));
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_heap_object(proto),
                        TNode::<UnionObject>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                            this as *mut CodeStubAssembler,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1475_VALUE.p() }),
                    )),
                    return_undefined,
                    GotoHint::None,
                );
                let proto_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, proto);
                let proto_instance_type =
                    CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, proto_map);
                TypedCodeAssemblerVariable::<Map>::assign(var_holder_map, proto_map);
                TypedCodeAssemblerVariable::<Int32T>::assign(
                    var_holder_instance_type,
                    TNode::<Int32T>::from_t_node_uint16_t(proto_instance_type),
                );
                rt::object!(
                    next_proto = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    return_value = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        var_value as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    goto_slow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::try_get_own_property(
                    this as *mut CodeStubAssembler,
                    LoadICParameters::context(p),
                    LoadICParameters::receiver(p),
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            proto,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    proto_map,
                    TNode::<Int32T>::from_t_node_uint16_t(proto_instance_type),
                    name,
                    return_value,
                    var_value,
                    next_proto,
                    goto_slow,
                    ExpectedReceiverMode::ExpectingAnyReceiver,
                );
                // This trampoline and the next are required to appease Turbofan's
                // variable merging.
                bind!(this, next_proto);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
                bind!(this, goto_slow);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, slow);
                bind!(this, return_value);
                CodeStubAssembler::goto_if_lazy_closure(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_or_shared_function_info_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            TypedCodeAssemblerVariable::<Object>::value(var_value),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    slow,
                );
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_value),
                );
            }
            bind!(this, is_private_symbol);
            // For private names that don't exist on the receiver, we bail
            // to the runtime to throw. For private symbols, we just return
            // undefined.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_any_private_name(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Name, true>>::to_symbol_t_node(&mut CodeAssembler::cast_t_node::<Name>(
                        &raw mut (*this).base.base_code_assembler,
                        name,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                slow,
                return_undefined,
                BranchHint::None,
            );
            bind!(this, return_undefined);
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        bind!(this, special_receiver);
        // TODO(ishell): Consider supporting WasmObjects.
        // TODO(jkummerow): Consider supporting JSModuleNamespace.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                this as *mut CodeStubAssembler,
                lookup_start_object_instance_type,
                instance_types::JS_PROXY_TYPE as i32,
            )),
            slow,
            GotoHint::None,
        );
        // Private field/symbol lookup is not supported.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<HeapObject>::from_t_node_name(name),
            )),
            slow,
            GotoHint::None,
        );
        ExitPoint::return_call_builtin::<UnionBigInt_2, Name, UnionHeapNumberBigInt, Smi>(
            &raw mut direct_exit,
            builtin::ProxyGetProperty,
            LoadICParameters::context(p),
            lookup_start_object,
            name,
            LoadICParameters::receiver(p),
            CodeAssembler::smi_constant_on_non_existent(
                &raw mut (*this).base.base_code_assembler,
                OnNonExistent::ReturnUndefined,
            ),
        );
    }
}

// Stub cache access helpers.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessorAssemblerStubCacheTable {
    Primary,
    Secondary,
}

impl AccessorAssembler {
    pub unsafe fn stub_cache_primary_offset(this: *mut Self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        // Compute the hash of the name (use entire hash field).
        let raw_hash_field = TorqueGeneratedExportedMacrosAssembler::LoadNameRawHashField(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            name,
        );
        // Using only the low bits in 64-bit mode is unlikely to increase the
        // risk of collision even if the heap is spread over an area larger than
        // 4Gb (and not at all if it isn't).
        let map_word = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_map(map),
        );
        let map32 = CodeStubAssembler::truncate_int_ptr_to_int32(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<WordT, IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word_xor(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(map_word),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::word_shr_int_ptr_t(
                        &raw mut (*this).base.base_code_assembler,
                        map_word,
                        StubCache::PRIMARY_TABLE_BITS,
                    )),
                ),
            ),
        );
        // Base the offset on a simple combination of name and map.
        let hash = CodeAssembler::int32_add_word32_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(raw_hash_field),
            TNode::<Word32T>::from_t_node_int32_t(map32),
        );
        let mask = ((StubCache::PRIMARY_TABLE_SIZE - 1) << StubCache::CACHE_INDEX_SHIFT) as u32;
        let result = CodeAssembler::change_uint32_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word32_and_word32_t_word32_t(
                &raw mut (*this).base.base_code_assembler,
                hash,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    mask as i32,
                )),
            ),
        );
        CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(result),
        )
    }

    pub unsafe fn stub_cache_secondary_offset(this: *mut Self, name: TNode<Name>, map: TNode<Map>) -> TNode<IntPtrT> {
        // See v8::internal::StubCache::secondary_offset().

        // Use the seed from the primary cache in the secondary cache.
        let name32 = CodeStubAssembler::truncate_int_ptr_to_int32(
            this as *mut CodeStubAssembler,
            CodeAssembler::bitcast_tagged_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_name(name),
            ),
        );
        let map32 = CodeStubAssembler::truncate_int_ptr_to_int32(
            this as *mut CodeStubAssembler,
            CodeAssembler::bitcast_tagged_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_map(map),
            ),
        );
        // Base the offset on a simple combination of name and map.
        let hash_a = TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
            &raw mut (*this).base.base_code_assembler,
            map32,
            name32,
        ));
        let hash_b = CodeAssembler::word32_shr_word32_t_i32(
            &raw mut (*this).base.base_code_assembler,
            hash_a,
            StubCache::SECONDARY_TABLE_BITS,
        );
        let hash = CodeAssembler::int32_add_word32_t(&raw mut (*this).base.base_code_assembler, hash_a, hash_b);
        let mask = (StubCache::SECONDARY_TABLE_SIZE - 1) << StubCache::CACHE_INDEX_SHIFT;
        let result = CodeAssembler::change_uint32_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word32_and_word32_t_word32_t(
                &raw mut (*this).base.base_code_assembler,
                hash,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    mask,
                )),
            ),
        );
        CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(result),
        )
    }

    pub unsafe fn try_probe_stub_cache_table(
        this: *mut Self,
        stub_cache: *mut StubCache,
        table_id: AccessorAssemblerStubCacheTable,
        mut entry_offset: TNode<IntPtrT>,
        name: TNode<Object>,
        map: TNode<Map>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        let table = StubCacheTable::table(table_id as u32);
        // The {table_offset} holds the entry offset times four (due to masking
        // and shifting optimizations).
        let multiplier = (size_of::<StubCacheEntry>() >> StubCache::CACHE_INDEX_SHIFT) as i32;
        entry_offset = CodeAssembler::int_ptr_mul(
            &raw mut (*this).base.base_code_assembler,
            entry_offset,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, multiplier as isize),
        );
        let key_base = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::create_sc_table_reference(&StubCache::key_reference(stub_cache, table)),
        );
        // Check that the key in the entry matches the name. The key of an empty
        // entry is Smi zero, which never equals a name.
        const { assert!(0 == offset_of!(StubCacheEntry, key)) };
        let cached_key = CodeAssembler::load_with_offset_object(
            &raw mut (*this).base.base_code_assembler,
            key_base.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(entry_offset),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(name),
                TNode::<UnionObject>::from_t_node_object(cached_key),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1022_VALUE.p() }),
            )),
            if_miss,
            GotoHint::None,
        );
        // Check that the map in the entry matches.
        let cached_map = CodeAssembler::load_with_offset_object(
            &raw mut (*this).base.base_code_assembler,
            key_base.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                entry_offset,
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    offset_of!(StubCacheEntry, map) as isize,
                ),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(map),
                TNode::<UnionObject>::from_t_node_object(cached_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_649_VALUE.p() }),
            )),
            if_miss,
            GotoHint::None,
        );
        let handler = CodeAssembler::reinterpret_cast::<UnionHeapObject>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::AnyTagged(),
                key_base.to_node_ptr(),
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    entry_offset,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        offset_of!(StubCacheEntry, value) as isize,
                    ),
                )
                .to_node_ptr(),
            ),
        );
        // We found the handler.
        TypedCodeAssemblerVariable::<UnionHeapObject>::assign(var_handler, handler);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_handler);
    }

    pub unsafe fn try_probe_stub_cache(
        this: *mut Self,
        stub_cache: *mut StubCache,
        lookup_start_object: TNode<UnionHeapNumberBigInt>,
        lookup_start_object_map: TNode<Map>,
        name: TNode<Name>,
        if_handler: *mut CodeAssemblerLabel,
        var_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        if_miss: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            try_secondary = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let counters = Isolate::counters(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler));
        CodeStubAssembler::increment_counter(
            this as *mut CodeStubAssembler,
            Counters::megamorphic_stub_cache_probes(counters),
            1,
        );
        // Probe the primary table.
        let primary_offset = Self::stub_cache_primary_offset(this, name, lookup_start_object_map);
        Self::try_probe_stub_cache_table(
            this,
            stub_cache,
            AccessorAssemblerStubCacheTable::Primary,
            primary_offset,
            TNode::<Object>::from_t_node_name(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            try_secondary,
        );
        bind!(this, try_secondary);
        // Probe the secondary table.
        let secondary_offset = Self::stub_cache_secondary_offset(this, name, lookup_start_object_map);
        Self::try_probe_stub_cache_table(
            this,
            stub_cache,
            AccessorAssemblerStubCacheTable::Secondary,
            secondary_offset,
            TNode::<Object>::from_t_node_name(name),
            lookup_start_object_map,
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, miss);
        CodeStubAssembler::increment_counter(
            this as *mut CodeStubAssembler,
            Counters::megamorphic_stub_cache_misses(counters),
            1,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_miss);
    }

    // Entry points into private implementation (one per stub).

    /// Specialized LoadIC for inlined bytecode handler, hand-tuned to omit frame
    /// construction on common paths.
    pub unsafe fn load_ic_bytecode_handler(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        exit_point: *mut ExitPoint,
    ) {
        // Must be kept in sync with LoadIC.

        // This function is hand-tuned to omit frame construction for common cases,
        // e.g.: monomorphic field and constant loads through smi handlers.
        // Polymorphic ICs with a hit in the first two entries also omit frames.
        // TODO(jgruber): Frame omission is fragile and can be affected by minor
        // changes in control flow and logic. We currently have no way of ensuring
        // that no frame is constructed, so it's easy to break this optimization by
        // accident.
        rt::object!(
            stub_call = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(LazyLoadICParameters::vector(p)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1152_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        let lookup_start_object_map = LazyLoadICParameters::receiver_and_lookup_start_object_map(p);
        // Inlined fast path.
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"LoadIC_BytecodeHandler_fast".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_526_VALUE.p() }),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapObject>,
                var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                try_polymorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let weak_lookup_start_object_map =
                TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
                ));
            let feedback = Self::try_monomorphic_case(
                this,
                LazyLoadICParameters::slot(p),
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        LazyLoadICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_lookup_start_object_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            bind!(this, if_handler);
            Self::handle_load_ic_handler_case(
                this,
                p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                exit_point,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
            bind!(this, try_polymorphic);
            let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_90_VALUE.p() }),
                )),
                stub_call,
                GotoHint::None,
            );
            Self::handle_polymorphic_case(
                this,
                weak_lookup_start_object_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                if_handler,
                var_handler,
                miss,
            );
        }
        bind!(this, stub_call);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_noninlined".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_220_VALUE.p() }),
            ),
        );
        // Call into the stub that implements the non-inlined parts of LoadIC.
        ExitPoint::return_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, HeapObject>(
            exit_point,
            builtin::LoadIC_Noninlined,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::receiver_and_lookup_start_object(p),
            LazyLoadICParameters::name(p),
            LazyLoadICParameters::slot(p),
            LazyLoadICParameters::vector(p),
        );
        bind!(this, no_feedback);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_nofeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1331_VALUE.p() }),
            ),
        );
        // Call into the stub that implements the non-inlined parts of LoadIC.
        ExitPoint::return_call_builtin_builtin::<UnionHeapNumberBigInt, Object, Smi>(
            exit_point,
            builtin::LoadIC_NoFeedback,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::receiver(p),
            LazyLoadICParameters::name(p),
            CodeAssembler::smi_constant_feedback_slot_kind(
                &raw mut (*this).base.base_code_assembler,
                FeedbackSlotKind::LoadProperty,
            ),
        );
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadIC_BytecodeHandler_miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1886_VALUE.p() }),
            ),
        );
        ExitPoint::return_call_runtime::<HeapObject>(
            exit_point,
            FunctionId::LoadIC_Miss,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::receiver(p),
            LazyLoadICParameters::name(p),
            LazyLoadICParameters::slot(p),
            LazyLoadICParameters::vector(p),
        );
    }

    // Stub generation entry points.

    /// LoadIC contains the full LoadIC logic, while load_ic_noninlined contains
    /// logic not inlined into Ignition bytecode handlers.
    pub unsafe fn load_ic(this: *mut Self, p: *const LoadICParameters) {
        // Must be kept in sync with load_ic_bytecode_handler.

        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            non_inlined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_polymorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let lookup_start_object_map = LoadICParameters::receiver_and_lookup_start_object_map(p);
        // Check monomorphic case.
        let weak_lookup_start_object_map =
            TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
            ));
        let feedback = Self::try_monomorphic_case(
            this,
            LoadICParameters::slot(p),
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        bind!(this, if_handler);
        {
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            Self::handle_load_ic_handler_case(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
        }
        bind!(this, try_polymorphic);
        let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
        );
        // Check polymorphic case.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadIC_try_polymorphic".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_832_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_369_VALUE.p() }),
            )),
            non_inlined,
            GotoHint::None,
        );
        Self::handle_polymorphic_case(
            this,
            weak_lookup_start_object_map,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, non_inlined);
        Self::load_ic_noninlined(
            this,
            p,
            lookup_start_object_map,
            strong_feedback,
            var_handler,
            if_handler,
            miss,
            &raw mut direct_exit,
        );
        bind!(this, miss);
        ExitPoint::return_call_runtime::<HeapObject>(
            &raw mut direct_exit,
            FunctionId::LoadIC_Miss,
            LoadICParameters::context(p),
            LoadICParameters::receiver_and_lookup_start_object(p),
            LoadICParameters::name(p),
            LoadICParameters::slot(p),
            LoadICParameters::vector(p),
        );
    }

    pub unsafe fn load_super_ic(this: *mut Self, p: *const LoadICParameters) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            non_inlined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_polymorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(LoadICParameters::vector(p)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    LoadICParameters::lookup_start_object(p),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        let weak_lookup_start_object_map =
            TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
            ));
        let feedback = Self::try_monomorphic_case(
            this,
            LoadICParameters::slot(p),
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        bind!(this, if_handler);
        {
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            Self::handle_load_ic_handler_case(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
        }
        bind!(this, no_feedback);
        Self::load_super_ic_no_feedback(this, p);
        bind!(this, try_polymorphic);
        let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
        );
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadSuperIC_try_polymorphic".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_677_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1043_VALUE.p() }),
            )),
            non_inlined,
            GotoHint::None,
        );
        Self::handle_polymorphic_case(
            this,
            weak_lookup_start_object_map,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, non_inlined);
        // load_ic_noninlined can be used here, since it handles the
        // lookup_start_object != receiver case gracefully.
        Self::load_ic_noninlined(
            this,
            p,
            lookup_start_object_map,
            strong_feedback,
            var_handler,
            if_handler,
            miss,
            &raw mut direct_exit,
        );
        bind!(this, miss);
        ExitPoint::return_call_runtime_t_node_t_node::<
            UnionHeapNumberBigInt,
            UnionHeapNumberBigInt,
            Object,
            TaggedIndex,
            HeapObject,
        >(
            &raw mut direct_exit,
            FunctionId::LoadWithReceiverIC_Miss,
            LoadICParameters::context(p),
            LoadICParameters::receiver(p),
            LoadICParameters::lookup_start_object(p),
            LoadICParameters::name(p),
            LoadICParameters::slot(p),
            LoadICParameters::vector(p),
        );
    }

    pub unsafe fn load_ic_field(
        this: *mut Self,
        p: *const LazyLoadICParameters,
        field_location: FieldLocation,
        field_kind: FieldKind,
        field_index: i32,
    ) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let mut receiver = TNode::<Object>::from_t_node_js_any(LazyLoadICParameters::receiver(p));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(receiver),
            )),
            miss,
            GotoHint::None,
        );
        let map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<Object, HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
            ),
        );
        let weak_map = TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(
            CodeStubAssembler::make_weak(this as *mut CodeStubAssembler, TNode::<HeapObject>::from_t_node_map(map)),
        );
        Self::try_monomorphic_case(
            this,
            LazyLoadICParameters::slot(p),
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                LazyLoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_map,
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, if_handler);
        let offset: TNode<IntPtrT>;
        let holder: TNode<HeapObject>;
        if field_index != Self::NOT_SPECIFIED_FIELD_INDEX {
            // Specified field index.
            // Currently we only support handlers for loading non-double fields with
            // specified location and index.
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
                (BitFieldLoadHandlerKind::MASK_LOAD_HANDLER_KIND
                    | BitFieldBool17::MASK_BOOL
                    | BitFieldBool18::MASK_BOOL
                    | BitFieldU32_6_11::MASK_U32) as i32,
            )
            .base
            .ptr()
                | SMI_TAG_MASK as usize;
            if smi_values_are31_bits() {
                check_eq!(SMI_SHIFT_SIZE + SMI_TAG_SIZE, 1, c"kSmiShiftSize + kSmiTagSize == 1");
                let handler_word = TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<UnionObject>::from_t_node_maybe_object(
                            TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                        ),
                    ),
                ));
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_and_word32_t_word32_t(
                            &raw mut (*this).base.base_code_assembler,
                            handler_word,
                            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                                &raw mut (*this).base.base_code_assembler,
                                mask as i32,
                            )),
                        ),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            (target_handler.base.ptr() & mask) as i32,
                        )),
                    )),
                    miss,
                    GotoHint::None,
                );
            } else {
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::word_and(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                                &raw mut (*this).base.base_code_assembler,
                                TNode::<UnionObject>::from_t_node_maybe_object(TypedCodeAssemblerVariable::<
                                    UnionHeapObject,
                                >::value(
                                    var_handler
                                )),
                            ),
                            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, mask as isize),
                        )),
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            (target_handler.base.ptr() & mask) as isize,
                        )),
                    )),
                    miss,
                    GotoHint::None,
                );
            }
            offset = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, field_offset as isize);
            holder = if matches!(field_location, FieldLocation::InObject) {
                cast_2!(this, receiver)
            } else {
                CodeStubAssembler::load_fast_properties(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                    true,
                )
            };
        } else {
            // Not specified field index.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                )),
                miss,
                GotoHint::None,
            );
            let smi_handler =
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                    rt::EMPTY.as_ptr(),
                ));
            let handler_word = CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, smi_handler);
            let mut mask = (BitFieldLoadHandlerKind::MASK_LOAD_HANDLER_KIND | BitFieldBool18::MASK_BOOL) as i32;
            // Only check field location if it is not NotSpecified.
            if !matches!(field_location, FieldLocation::NotSpecified) {
                // For non-double field, the field location must be specified since we
                // have handlers to deal with these situations.
                mask |= BitFieldBool17::MASK_BOOL as i32;
            }
            // Compute target_handler.
            let target_handler = LoadHandler::load_field_i32(
                /* ignored */ 0,
                matches!(field_location, FieldLocation::InObject),
                matches!(field_kind, FieldKind::Double),
                InternalIndex::not_found(),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                        &raw mut (*this).base.base_code_assembler,
                        handler_word,
                        CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, mask),
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        target_handler.value(),
                    )),
                )),
                miss,
                GotoHint::None,
            );
            let offset_in_words = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                    u32,
                    6,
                    11,
                    u32,
                    { BIT_FIELD_SHIFT_6 },
                    { BitFieldU32_6_11::MASK_U32 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                )),
            );
            offset = CodeStubAssembler::times_tagged_size(this as *mut CodeStubAssembler, offset_in_words);
            if matches!(field_location, FieldLocation::InObject) {
                holder = cast_2!(this, receiver);
            } else if matches!(field_location, FieldLocation::OutOfObject) {
                holder = CodeStubAssembler::load_fast_properties(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                    true,
                );
            } else {
                let is_inobject = CodeStubAssembler::is_set_word32::<{ BitFieldBool17::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(handler_word),
                );
                {
                    rt::temp!(t, function_2<TNode<HeapObject>>);
                    rt::temp!(t_2, function_2<TNode<HeapObject>>);
                    function_2::<TNode<HeapObject>>::construct::<AccessorAssemblerLoadICFieldClosure_2>(
                        t.p(),
                        AccessorAssemblerLoadICFieldClosure_2 { this_: this, receiver: &raw mut receiver },
                    );
                    holder = CodeStubAssembler::select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                        this as *mut CodeStubAssembler,
                        is_inobject,
                        t.live(),
                        {
                            function_2::<TNode<HeapObject>>::construct::<AccessorAssemblerLoadICFieldClosure>(
                                t_2.p(),
                                AccessorAssemblerLoadICFieldClosure { this_: this, receiver: &raw mut receiver },
                            );
                            t_2.live()
                        },
                        BranchHint::None,
                    );
                }
            }
        }
        // Load field by offset.
        let value = CodeStubAssembler::load_object_field_int_ptr_t(this as *mut CodeStubAssembler, holder, offset);
        if matches!(field_kind, FieldKind::NonDouble) {
            ExitPoint::return_(&raw mut direct_exit, value);
        } else {
            // This is not an "old" Smi value from before a Smi->Double transition.
            // Rather, it's possible that since the last update of this IC, the Double
            // field transitioned to a Tagged field, and was then assigned a Smi.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(value),
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    cast_2!(this, value),
                )),
                miss,
                GotoHint::None,
            );
            // Rebox double.
            ExitPoint::return_(
                &raw mut direct_exit,
                TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, cast_2!(this, value)),
                )),
            );
        }
        bind!(this, miss);
        ExitPoint::return_call_runtime::<HeapObject>(
            &raw mut direct_exit,
            FunctionId::LoadIC_Miss_FromBaseline,
            LazyLoadICParameters::context(p),
            LazyLoadICParameters::receiver(p),
            LazyLoadICParameters::name(p),
            LazyLoadICParameters::slot(p),
            LazyLoadICParameters::vector(p),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLoadICFieldClosure_2 {
    pub this_: *mut AccessorAssembler,
    pub receiver: *mut TNode<Object>,
}

impl AccessorAssemblerLoadICFieldClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        CodeAssembler::cast_t_node::<Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            *(*this).receiver,
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLoadICFieldClosure {
    pub this_: *mut AccessorAssembler,
    pub receiver: *mut TNode<Object>,
}

impl AccessorAssemblerLoadICFieldClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::load_fast_properties(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                *(*this).receiver,
                rt::EMPTY.as_ptr(),
            )),
            true,
        )
    }
}

impl Call<CodeAssemblerCheckedNode<Object, true>, 0> for AccessorAssemblerLoadICFieldClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        AccessorAssemblerLoadICFieldClosure_2::call(this)
    }
}

impl Call<TNode<HeapObject>, 0> for AccessorAssemblerLoadICFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> { AccessorAssemblerLoadICFieldClosure::call(this) }
}

impl AccessorAssembler {
    /// Can be used in the receiver != lookup_start_object case.
    pub unsafe fn load_ic_noninlined(
        this: *mut Self,
        p: *const LoadICParameters,
        lookup_start_object_map: TNode<Map>,
        feedback: TNode<HeapObject>,
        var_handler: *mut TypedCodeAssemblerVariable<UnionHeapObject>,
        if_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
        exit_point: *mut ExitPoint,
    ) {
        // Not monomorphic -- this cases is handled in the bytecode handler.
        {
            rt::object!(
                try_megamorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_homomorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_megadom = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(feedback),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_981_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_homomorphic_fixed_array_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        feedback,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_320_VALUE.p() }),
                )),
                try_homomorphic,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(feedback),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::mega_dom_symbol_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_995_VALUE.p() }),
                )),
                try_megadom,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, miss);
            bind!(this, try_megamorphic);
            Self::try_probe_stub_cache(
                this,
                Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler)),
                LoadICParameters::lookup_start_object(p),
                lookup_start_object_map,
                <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                if_handler,
                var_handler,
                miss,
            );
            bind!(this, try_homomorphic);
            Self::try_homomorphic_case(
                this,
                TNode::<Object>::from_t_node_js_any(LoadICParameters::lookup_start_object(p)),
                lookup_start_object_map,
                <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
                TNode::<Object>::from_t_node_heap_object(LoadICParameters::vector(p)),
                LoadICParameters::slot(p),
                miss,
                exit_point,
            );
            bind!(this, try_megadom);
            Self::try_mega_dom_case(
                this,
                LoadICParameters::context(p),
                TNode::<Object>::from_t_node_js_any(LoadICParameters::lookup_start_object(p)),
                lookup_start_object_map,
                var_handler,
                TNode::<Object>::from_t_node_heap_object(LoadICParameters::vector(p)),
                LoadICParameters::slot(p),
                miss,
                exit_point,
            );
        }
    }

    pub unsafe fn load_ic_no_feedback(this: *mut Self, p: *const LoadICParameters, ic_kind: TNode<Smi>) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let lookup_start_object =
            TNode::<Object>::from_t_node_js_any(LoadICParameters::receiver_and_lookup_start_object(p));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(lookup_start_object),
            )),
            miss,
            GotoHint::None,
        );
        let lookup_start_object_map =
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, lookup_start_object));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        {
            // Special case for Function.prototype load, because it's very common
            // for ICs that are only executed once (MyFunc.prototype.foo = ...).
            rt::object!(
                not_function_prototype = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_prototype_string(
                    this as *mut CodeStubAssembler,
                    LoadICParameters::name(p),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_538_VALUE.p() }),
                )),
                not_function_prototype,
                GotoHint::None,
            );
            CodeStubAssembler::goto_if_prototype_requires_runtime_lookup(
                this as *mut CodeStubAssembler,
                cast_2!(this, lookup_start_object),
                lookup_start_object_map,
                not_function_prototype,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_js_any(CodeStubAssembler::load_js_function_prototype(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        lookup_start_object,
                        rt::EMPTY.as_ptr(),
                    )),
                    miss,
                    std::ptr::null_mut::<CodeAssemblerLabel>(),
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<UnionHeapNumberBigInt>>(),
                )),
            );
            bind!(this, not_function_prototype);
        }
        let instance_type =
            CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, lookup_start_object_map);
        Self::generic_property_load(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            lookup_start_object_map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            p,
            miss,
            AccessorAssemblerUseStubCache::DontUseStubCache,
        );
        bind!(this, miss);
        CodeAssembler::tail_call_runtime_t_node_js_any::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::LoadNoFeedbackIC_Miss,
            TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
            LoadICParameters::receiver(p),
            LoadICParameters::name(p),
            ic_kind,
        );
    }

    pub unsafe fn load_super_ic_no_feedback(this: *mut Self, p: *const LoadICParameters) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let lookup_start_object = TNode::<Object>::from_t_node_js_any(LoadICParameters::lookup_start_object(p));
        // The lookup start object cannot be a SMI, since it's the home object's
        // prototype, and it's not possible to set SMIs as prototypes.
        let lookup_start_object_map =
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, lookup_start_object));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        let instance_type =
            CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, lookup_start_object_map);
        Self::generic_property_load(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            lookup_start_object_map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            p,
            miss,
            AccessorAssemblerUseStubCache::DontUseStubCache,
        );
        bind!(this, miss);
        CodeAssembler::tail_call_runtime_object_t_node::<UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::LoadWithReceiverNoFeedbackIC_Miss,
            TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
            LoadICParameters::receiver(p),
            LoadICParameters::lookup_start_object(p),
            LoadICParameters::name(p),
        );
    }

    pub unsafe fn load_global_ic(
        this: *mut Self,
        maybe_feedback_vector: TNode<HeapObject>,
        lazy_slot: *const function_2<TNode<TaggedIndex>>,
        lazy_context: *const function_2<TNode<Context>>,
        lazy_name: *const function_2<TNode<Name>>,
        typeof_mode: TypeofMode,
        exit_point: *mut ExitPoint,
    ) {
        rt::object!(
            try_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1942_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        let slot = function_2::<TNode<TaggedIndex>>::call(lazy_slot);
        let vector =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_feedback_vector,
                rt::EMPTY.as_ptr(),
            ));
        Self::load_global_ic_try_property_cell_case(this, vector, slot, lazy_context, exit_point, try_handler, miss);
        bind!(this, try_handler);
        Self::load_global_ic_try_handler_case(
            this,
            vector,
            slot,
            lazy_context,
            lazy_name,
            typeof_mode,
            exit_point,
            miss,
        );
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadGlobalIC_MissCase".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_465_VALUE.p() }),
            ),
        );
        let context = function_2::<TNode<Context>>::call(lazy_context);
        let name = function_2::<TNode<Name>>::call(lazy_name);
        ExitPoint::return_call_runtime_heap_object(
            exit_point,
            FunctionId::LoadGlobalIC_Miss,
            context,
            name,
            slot,
            maybe_feedback_vector,
            CodeAssembler::smi_constant_typeof_mode(&raw mut (*this).base.base_code_assembler, typeof_mode),
        );
        bind!(this, no_feedback);
        let ic_kind = if matches!(typeof_mode, TypeofMode::Inside) {
            FeedbackSlotKind::LoadGlobalInsideTypeof
        } else {
            FeedbackSlotKind::LoadGlobalNotInsideTypeof
        } as i32;
        ExitPoint::return_call_builtin_context::<Name, Smi>(
            exit_point,
            builtin::LoadGlobalIC_NoFeedback,
            function_2::<TNode<Context>>::call(lazy_context),
            function_2::<TNode<Name>>::call(lazy_name),
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, ic_kind),
        );
    }

    // LoadGlobalIC implementation.

    pub unsafe fn load_global_ic_try_property_cell_case(
        this: *mut Self,
        vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        lazy_context: *const function_2<TNode<Context>>,
        exit_point: *mut ExitPoint,
        try_handler: *mut CodeAssemblerLabel,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadGlobalIC_TryPropertyCellCase".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_780_VALUE.p() }),
            ),
        );
        rt::object!(
            if_lexical_var = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_property_cell = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let maybe_weak_ref = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            0,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                maybe_weak_ref,
            )),
            if_lexical_var,
            if_property_cell,
            BranchHint::None,
        );
        bind!(this, if_property_cell);
        // This branch also handles the "handler mode": the weak reference is
        // cleared, the feedback extra is the handler. In that case we jump to
        // try_handler. (See FeedbackNexus::configure_handler_mode.)
        let property_cell =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_cell_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    this as *mut CodeStubAssembler,
                    maybe_weak_ref,
                    try_handler,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let value = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_property_cell(property_cell),
            offset_of!(PropertyCell, value) as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(value),
                TNode::<UnionObject>::from_t_node_property_cell_hole(CodeStubAssembler::property_cell_hole_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1811_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        ExitPoint::return_(exit_point, value);
        bind!(this, if_lexical_var);
        // This branch handles the "lexical variable mode": the feedback is a SMI
        // encoding the variable location. (See
        // FeedbackNexus::configure_lexical_var_mode.)
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Load lexical variable".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1282_VALUE.p() }),
            ),
        );
        let lexical_handler = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_weak_ref,
                rt::EMPTY.as_ptr(),
            )),
        );
        let context_index = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word::<
                { BIT_FIELD_SHIFT_0 },
                { BitFieldU32_0_12::MASK_U32 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lexical_handler),
            )),
        );
        let slot_index = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word::<
                { BIT_FIELD_SHIFT_12 },
                { BitFieldU32_12::MASK_U32 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lexical_handler),
            )),
        );
        let context = function_2::<TNode<Context>>::call(lazy_context);
        let script_context =
            CodeStubAssembler::load_script_context(this as *mut CodeStubAssembler, context, context_index);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            script_context,
            slot_index,
        );
        ExitPoint::return_(exit_point, result);
    }

    pub unsafe fn load_global_ic_try_handler_case(
        this: *mut Self,
        vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        lazy_context: *const function_2<TNode<Context>>,
        lazy_name: *const function_2<TNode<Name>>,
        typeof_mode: TypeofMode,
        exit_point: *mut ExitPoint,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadGlobalIC_TryHandlerCase".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() }),
            ),
        );
        rt::object!(
            call_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            non_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let feedback_element = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            TAGGED_SIZE,
        );
        let handler =
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(handler),
                TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::uninitialized_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_414_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let on_nonexistent: OnNonExistent = if matches!(typeof_mode, TypeofMode::NotInside) {
            OnNonExistent::ThrowReferenceError
        } else {
            OnNonExistent::ReturnUndefined
        };
        let context = function_2::<TNode<Context>>::call(lazy_context);
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_global_proxy_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::GLOBAL_PROXY_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let global =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(lazy_p, LazyLoadICParameters);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_4, function_2<TNode<Name>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            rt::temp!(t_3, function_2<TNode<TaggedIndex>>);
            function_2::<TNode<Context>>::construct::<AccessorAssemblerLoadGlobalICTryHandlerCaseClosure>(
                t.p(),
                AccessorAssemblerLoadGlobalICTryHandlerCaseClosure { context },
            );
            Self::make_lazy_load_ic_parameters(
                lazy_p,
                this,
                t.live(),
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_global_proxy(receiver),
                {
                    function_2::<TNode<Object>>::construct_3::<*mut function_2<TNode<Name>>, function_2<TNode<Name>>>(
                        t_2.p(),
                        {
                            *t_4.p() = function_2::<TNode<Name>>::new_copy(lazy_name);
                            t_4.live()
                        },
                    );
                    t_2.live()
                },
                {
                    function_2::<TNode<TaggedIndex>>::construct::<AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2>(
                        t_3.p(),
                        AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2 { slot },
                    );
                    t_3.live()
                },
                TNode::<HeapObject>::from_t_node_feedback_vector(vector),
                optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(global),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        Self::handle_load_ic_handler_case(
            this,
            lazy_p,
            TNode::<UnionHeapObject>::from_t_node_object(handler),
            miss,
            exit_point,
            ICMode::GlobalIC,
            on_nonexistent,
            ElementSupport::OnlyProperties,
            LoadAccessMode::Load,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLoadGlobalICTryHandlerCaseClosure {
    pub context: TNode<Context>,
}

impl AccessorAssemblerLoadGlobalICTryHandlerCaseClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2 {
    pub slot: TNode<TaggedIndex>,
}

impl AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { (*this).slot }
}

impl Call<TNode<Context>, 0> for AccessorAssemblerLoadGlobalICTryHandlerCaseClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        AccessorAssemblerLoadGlobalICTryHandlerCaseClosure::call(this)
    }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerLoadGlobalICTryHandlerCaseClosure_2::call(this)
    }
}

impl AccessorAssembler {
    /// This is a copy of ScriptContextTable::lookup. They should be kept in sync.
    pub unsafe fn script_context_table_lookup(
        this: *mut Self,
        name: TNode<Name>,
        native_context: TNode<NativeContext>,
        found_hole: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let script_context_table = <CodeAssemblerCheckedNode<Object, true>>::to_script_context_table_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            context_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, -1),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                context_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let num_script_contexts = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_object_field_uint32_t(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_script_context_table(script_context_table),
                    offset_of!(ScriptContextTable, length) as i32,
                )),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        bind!(this, loop_);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            context_index,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(context_index),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(context_index)),
                TNode::<WordT>::from_t_node_int_ptr_t(num_script_contexts),
            )),
            not_found,
            GotoHint::None,
        );
        let script_context = CodeStubAssembler::load_array_element::<ScriptContextTable, IntPtrT, Context>(
            this as *mut CodeStubAssembler,
            script_context_table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(context_index),
            0,
        );
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    script_context,
                    ContextField::SCOPE_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let context_local_index =
            CodeStubAssembler::index_of_local_name(this as *mut CodeStubAssembler, scope_info, name, loop_);
        let var_index = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                ContextField::MIN_CONTEXT_SLOTS as isize,
            ),
            context_local_index,
        );
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            script_context,
            var_index,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_tdz_hole(
                this as *mut CodeStubAssembler,
                result,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1580_VALUE.p() }),
            )),
            found_hole,
            GotoHint::None,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    pub unsafe fn load_global_ic_no_feedback(
        this: *mut Self,
        context: TNode<Context>,
        name: TNode<Object>,
        smi_typeof_mode: TNode<Smi>,
    ) {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        rt::object!(
            regular_load = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            throw_reference_error = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                this as *mut CodeStubAssembler,
                cast_2!(this, name),
            )),
            regular_load,
            GotoHint::None,
        );
        Self::script_context_table_lookup(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            native_context,
            throw_reference_error,
            regular_load,
        );
        bind!(this, throw_reference_error);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowReferenceError,
                TNode::<Object>::from_t_node_context(context),
                name,
            ),
        );
        bind!(this, regular_load);
        let global_object =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_global_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::tail_call_builtin_t_node_t_node::<JSGlobalObject, Object, Smi>(
            &raw mut (*this).base.base_code_assembler,
            builtin::LoadIC_NoFeedback,
            TNode::<Object>::from_t_node_context(context),
            global_object,
            name,
            smi_typeof_mode,
        );
    }

    pub unsafe fn keyed_load_ic(this: *mut Self, p: *const LoadICParameters, access_mode: LoadAccessMode) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            try_polymorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_megamorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_uninitialized = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_polymorphic_name = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let lookup_start_object_map = LoadICParameters::receiver_and_lookup_start_object_map(p);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                lookup_start_object_map,
            )),
            miss,
            GotoHint::None,
        );
        Self::try_enumerated_keyed_load(this, p, lookup_start_object_map, &raw mut direct_exit);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(LoadICParameters::vector(p)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_614_VALUE.p() }),
            )),
            generic,
            GotoHint::None,
        );
        // Check monomorphic case.
        let weak_lookup_start_object_map =
            TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
            ));
        let feedback = Self::try_monomorphic_case(
            this,
            LoadICParameters::slot(p),
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_lookup_start_object_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        bind!(this, if_handler);
        {
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            Self::handle_load_ic_handler_case(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::SupportElements,
                access_mode,
            );
        }
        bind!(this, try_polymorphic);
        let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
        );
        // Check polymorphic case.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_polymorphic".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_347_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_727_VALUE.p() }),
            )),
            try_megamorphic,
            GotoHint::None,
        );
        Self::handle_polymorphic_case(
            this,
            weak_lookup_start_object_map,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, try_megamorphic);
        // Check megamorphic case.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_megamorphic".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_695_VALUE.p() }),
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_409_VALUE.p() }),
            )),
            generic,
            try_uninitialized,
            BranchHint::None,
        );
        bind!(this, generic);
        // TODO(jkummerow): Inline this? Or some of it?
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            if matches!(access_mode, LoadAccessMode::Load) {
                builtin::KeyedLoadIC_Megamorphic
            } else {
                builtin::KeyedHasIC_Megamorphic
            },
            TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
            LoadICParameters::receiver(p),
            LoadICParameters::name(p),
            LoadICParameters::slot(p),
            LoadICParameters::vector(p),
        );
        bind!(this, try_uninitialized);
        // Check uninitialized case.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedLoadIC_try_uninitialized".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1528_VALUE.p() }),
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::uninitialized_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_242_VALUE.p() }),
            )),
            miss,
            try_polymorphic_name,
            BranchHint::None,
        );
        bind!(this, try_polymorphic_name);
        {
            // We might have a name in feedback, and a weak fixed array in the next
            // slot.
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedLoadIC_try_polymorphic_name".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1687_VALUE.p() }),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_name = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                    &raw mut (*this).base.base_code_assembler
                )
            );
            rt::object!(
                if_polymorphic_name = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                feedback_matches = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_internalized = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_notinternalized = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            // Fast-case: The recorded {feedback} matches the {name}.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                    TNode::<UnionObject>::from_t_node_object(LoadICParameters::name(p)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_510_VALUE.p() }),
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
                    >(&raw mut (*this).base.base_code_assembler)
                );
                CodeStubAssembler::try_to_name(
                    this as *mut CodeStubAssembler,
                    LoadICParameters::name(p),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    if_notinternalized,
                );
            }
            bind!(this, if_internalized);
            // The {var_name} now contains a unique name.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                    TNode::<UnionObject>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_370_VALUE.p() }),
                )),
                if_polymorphic_name,
                miss,
                BranchHint::None,
            );
            bind!(this, if_notinternalized);
            {
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                CodeStubAssembler::try_internalize_string(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            LoadICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    miss,
                    var_index,
                    if_internalized,
                    var_name,
                    miss,
                    miss,
                );
            }
            bind!(this, feedback_matches);
            TypedCodeAssemblerVariable::<Name>::assign(
                var_name,
                <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    LoadICParameters::name(p),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_polymorphic_name);
            bind!(this, if_polymorphic_name);
            // If the name comparison succeeded, we know we have a weak fixed array
            // with at least one map/handler pair.
            CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Name, TaggedIndex, HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                if matches!(access_mode, LoadAccessMode::Load) {
                    builtin::KeyedLoadIC_PolymorphicName
                } else {
                    builtin::KeyedHasIC_PolymorphicName
                },
                TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
                LoadICParameters::receiver(p),
                TypedCodeAssemblerVariable::<Name>::value(var_name),
                LoadICParameters::slot(p),
                LoadICParameters::vector(p),
            );
        }
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedLoadIC_miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1348_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<UnionHeapNumberBigInt, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            if matches!(access_mode, LoadAccessMode::Load) {
                FunctionId::KeyedLoadIC_Miss
            } else {
                FunctionId::KeyedHasIC_Miss
            },
            TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
            LoadICParameters::receiver(p),
            LoadICParameters::name(p),
            LoadICParameters::slot(p),
            LoadICParameters::vector(p),
        );
    }

    pub unsafe fn keyed_load_ic_generic(this: *mut Self, p: *const LoadICParameters) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_name = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(LoadICParameters::name(p), &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let lookup_start_object = TNode::<Object>::from_t_node_js_any(LoadICParameters::lookup_start_object(p));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(lookup_start_object),
            )),
            if_runtime,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                this as *mut CodeStubAssembler,
                lookup_start_object,
            )),
            if_runtime,
            GotoHint::None,
        );
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_index = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_unique_name = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_name as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_notunique = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_other = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeStubAssembler::try_to_name(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_name),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                if_other,
                if_notunique,
            );
            bind!(this, if_unique_name);
            let pp = LoadICParameters::new(
                p,
                TNode::<Object>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
            );
            let lookup_start_object_map =
                CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, lookup_start_object));
            Self::generic_property_load(
                this,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_not_smi_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
                &raw const pp,
                if_runtime,
                AccessorAssemblerUseStubCache::UseStubCache,
            );
            bind!(this, if_other);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_name,
                CodeAssembler::call_builtin_object::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::ToName,
                    TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
                    TypedCodeAssemblerVariable::<Object>::value(var_name),
                ),
            );
            CodeStubAssembler::try_to_name(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_name),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                if_runtime,
                if_notunique,
            );
            bind!(this, if_notunique);
            if FlagValues::INTERNALIZE_ON_THE_FLY.to_bool() {
                // Ideally we could return undefined directly here if the name is not
                // found in the string table, i.e. it was never internalized, but that
                // invariant doesn't hold with named property interceptors (at this
                // point), so we take the {if_runtime} path instead.
                rt::object!(
                    if_in_string_table = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::try_internalize_string(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            TypedCodeAssemblerVariable::<Object>::value(var_name),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    if_index,
                    var_index,
                    if_in_string_table,
                    var_unique,
                    if_runtime,
                    if_runtime,
                );
                bind!(this, if_in_string_table);
                // TODO(bmeurer): We currently use a version of generic_property_load
                // here, where we don't try to probe the megamorphic stub cache
                // after successfully internalizing the incoming string. Past
                // experiments with this have shown that it causes too much traffic
                // on the stub cache. We may want to re-evaluate that in the future.
                let pp = LoadICParameters::new(
                    p,
                    TNode::<Object>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
                );
                let lookup_start_object_map =
                    CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, lookup_start_object));
                Self::generic_property_load(
                    this,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_not_smi_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            lookup_start_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    lookup_start_object_map,
                    TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
                        this as *mut CodeStubAssembler,
                        lookup_start_object_map,
                    )),
                    &raw const pp,
                    if_runtime,
                    AccessorAssemblerUseStubCache::DontUseStubCache,
                );
            } else {
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_runtime);
            }
            bind!(this, if_index);
            let lookup_start_object_map =
                CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, lookup_start_object));
            Self::generic_element_load(
                this,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_not_smi_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    lookup_start_object,
                    rt::EMPTY.as_ptr(),
                )),
                lookup_start_object_map,
                TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
                    this as *mut CodeStubAssembler,
                    lookup_start_object_map,
                )),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
                if_runtime,
            );
        }
        bind!(this, if_runtime);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedLoadGeneric_slow".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1358_VALUE.p() }),
            ),
        );
        // TODO(jkummerow): Should we use the GetProperty TF stub instead?
        CodeAssembler::tail_call_runtime_function_id_t_node::<UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GetProperty,
            TNode::<Object>::from_t_node_context(LoadICParameters::context(p)),
            LoadICParameters::receiver_and_lookup_start_object(p),
            TypedCodeAssemblerVariable::<Object>::value(var_name),
        );
    }

    pub unsafe fn keyed_load_ic_polymorphic_name(
        this: *mut Self,
        p: *const LoadICParameters,
        access_mode: LoadAccessMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let lookup_start_object_map = LoadICParameters::lookup_start_object_map(p);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            LoadICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        let vector =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                LoadICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            ));
        let slot = LoadICParameters::slot(p);
        let context = LoadICParameters::context(p);
        // When we get here, we know that the {name} matches the recorded
        // feedback name in the {vector} and can safely be used for the
        // LoadIC handler logic below.
        // Check if we have a matching handler for the {lookup_start_object_map}.
        let feedback_element = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            TAGGED_SIZE,
        );
        let array = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_weak_fixed_array_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ),
        );
        Self::handle_polymorphic_case(
            this,
            TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(lookup_start_object_map),
            )),
            array,
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, if_handler);
        {
            rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
            rt::object!(lazy_p = LazyLoadICParameters::construct(p));
            Self::handle_load_ic_handler_case(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                access_mode,
            );
        }
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedLoadIC_miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_349_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_t_node_t_node::<UnionHeapNumberBigInt, Name, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            if matches!(access_mode, LoadAccessMode::Load) {
                FunctionId::KeyedLoadIC_Miss
            } else {
                FunctionId::KeyedHasIC_Miss
            },
            TNode::<Object>::from_t_node_context(context),
            LoadICParameters::receiver_and_lookup_start_object(p),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn store_ic(this: *mut Self, p: *const StoreICParameters) {
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(
                CodeAssembler::reinterpret_cast::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0).to_node_ptr()
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_handler_from_stub_cache = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_polymorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_megamorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let receiver_map = StoreICParameters::receiver_map(p);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                receiver_map,
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(StoreICParameters::vector(p)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1302_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        // Check monomorphic case.
        let weak_receiver_map =
            TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(receiver_map),
            ));
        let feedback = Self::try_monomorphic_case(
            this,
            StoreICParameters::slot(p),
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                StoreICParameters::vector(p),
                rt::EMPTY.as_ptr(),
            )),
            weak_receiver_map,
            if_handler,
            var_handler,
            try_polymorphic,
        );
        bind!(this, if_handler);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StoreIC_if_handler".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
            ),
        );
        Self::handle_store_ic_handler_case(
            this,
            p,
            TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
            miss,
            ICMode::NonGlobalIC,
            ElementSupport::OnlyProperties,
        );
        bind!(this, try_polymorphic);
        let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
            this as *mut CodeStubAssembler,
            feedback,
            miss,
        );
        // Check polymorphic case.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StoreIC_try_polymorphic".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_715_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                    this as *mut CodeStubAssembler,
                    strong_feedback,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1034_VALUE.p() }),
            )),
            try_megamorphic,
            GotoHint::None,
        );
        Self::handle_polymorphic_case(
            this,
            weak_receiver_map,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    strong_feedback,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, try_megamorphic);
        // Check megamorphic case.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1305_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        Self::try_probe_stub_cache(
            this,
            StoreICParameters::stub_cache(p, CodeAssembler::isolate(&raw const (*this).base.base_code_assembler)),
            StoreICParameters::receiver(p),
            receiver_map,
            <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                StoreICParameters::name(p),
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, no_feedback);
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
        // be called here and below when !p->is_define_named_own().
        let builtin: Builtin = if StoreICParameters::is_any_define_named_own(p) {
            builtin::DefineNamedOwnIC_NoFeedback
        } else {
            builtin::StoreIC_NoFeedback
        };
        CodeAssembler::tail_call_builtin_t_node_t_node::<UnionHeapNumberBigInt, Object, Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
            StoreICParameters::value(p),
        );
        bind!(this, miss);
        let runtime: FunctionId = if StoreICParameters::is_any_define_named_own(p) {
            FunctionId::DefineNamedOwnIC_Miss
        } else {
            FunctionId::StoreIC_Miss
        };
        CodeAssembler::tail_call_runtime_t_node_object_2::<TaggedIndex, HeapObject, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            runtime,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::value(p),
            StoreICParameters::slot(p),
            StoreICParameters::vector(p),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
        );
    }

    pub unsafe fn store_global_ic(this: *mut Self, pp: *const StoreICParameters) {
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_lexical_var = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_heapobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(StoreICParameters::vector(pp)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1474_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        let maybe_weak_ref = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                StoreICParameters::vector(pp),
                rt::EMPTY.as_ptr(),
            )),
            StoreICParameters::slot(pp),
            0,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                maybe_weak_ref,
            )),
            if_lexical_var,
            if_heapobject,
            BranchHint::None,
        );
        bind!(this, if_heapobject);
        {
            rt::object!(
                try_handler = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                miss = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            // This branch also handles the "handler mode": the weak reference is
            // cleared, the feedback extra is the handler. In that case we jump to
            // try_handler. (See FeedbackNexus::configure_handler_mode.)
            let property_cell = <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_cell_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                        this as *mut CodeStubAssembler,
                        maybe_weak_ref,
                        try_handler,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
            Self::store_global_ic_property_cell_case(
                this,
                property_cell,
                StoreICParameters::value(pp),
                &raw mut direct_exit,
                miss,
            );
            bind!(this, try_handler);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"StoreGlobalIC_try_handler".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1447_VALUE.p() }),
                ),
            );
            let handler = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        StoreICParameters::vector(pp),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                StoreICParameters::slot(pp),
                TAGGED_SIZE,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_maybe_object(handler),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(
                        CodeStubAssembler::uninitialized_symbol_constant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1423_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            let native_context =
                CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, StoreICParameters::context(pp));
            let receiver =
                <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        TNode::<Context>::from_t_node_native_context(native_context),
                        ContextField::GLOBAL_PROXY_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            let p = Self::make_store_ic_parameters(
                this,
                StoreICParameters::context(pp),
                optional::<TNode<UnionHeapNumberBigInt>>::from_v_6::<TNode<JSReceiver>, JSReceiver>(receiver),
                StoreICParameters::name(pp),
                StoreICParameters::value(pp),
                optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
                StoreICParameters::slot(pp),
                StoreICParameters::vector(pp),
                StoreICMode::Default,
            );
            Self::handle_store_ic_handler_case(
                this,
                &raw const p,
                handler,
                miss,
                ICMode::GlobalIC,
                ElementSupport::OnlyProperties,
            );
            bind!(this, miss);
            CodeAssembler::tail_call_runtime_object_heap_object(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::StoreGlobalIC_Miss,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(pp)),
                StoreICParameters::value(pp),
                StoreICParameters::slot(pp),
                StoreICParameters::vector(pp),
                StoreICParameters::name(pp),
            );
        }
        bind!(this, if_lexical_var);
        // This branch handles the "lexical variable mode": the feedback is a SMI
        // encoding the variable location. (See
        // FeedbackNexus::configure_lexical_var_mode.)
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Store lexical variable".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1515_VALUE.p() }),
            ),
        );
        let lexical_handler = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_weak_ref,
                rt::EMPTY.as_ptr(),
            )),
        );
        let context_index = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word::<
                { BIT_FIELD_SHIFT_0 },
                { BitFieldU32_0_12::MASK_U32 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lexical_handler),
            )),
        );
        let slot_index = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word::<
                { BIT_FIELD_SHIFT_12 },
                { BitFieldU32_12::MASK_U32 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lexical_handler),
            )),
        );
        let script_context = CodeStubAssembler::load_script_context(
            this as *mut CodeStubAssembler,
            StoreICParameters::context(pp),
            context_index,
        );
        TorqueGeneratedExportedMacrosAssembler::StoreContextElement(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            script_context,
            slot_index,
            StoreICParameters::value(pp),
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, StoreICParameters::value(pp));
        bind!(this, no_feedback);
        CodeAssembler::tail_call_runtime_function_id_object(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::StoreGlobalICNoFeedback_Miss,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(pp)),
            StoreICParameters::value(pp),
            StoreICParameters::name(pp),
        );
    }

    pub unsafe fn store_global_ic_property_cell_case(
        this: *mut Self,
        property_cell: TNode<PropertyCell>,
        value: TNode<Object>,
        exit_point: *mut ExitPoint,
        miss: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StoreGlobalIC_TryPropertyCellCase".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_562_VALUE.p() }),
            ),
        );
        // Load the payload of the global parameter cell. A hole indicates that
        // the cell has been invalidated and that the store must be handled by the
        // runtime.
        let cell_contents = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_property_cell(property_cell),
            offset_of!(PropertyCell, value) as i32,
        );
        let details = CodeStubAssembler::load_and_untag_to_word32_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_property_cell(property_cell),
            offset_of!(PropertyCell, property_details_raw) as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_int32_t(details),
                PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
            )),
            miss,
            GotoHint::None,
        );
        let type_ = CodeStubAssembler::decode_word32::<
            { BIT_FIELD_SHIFT_5 },
            { BitFieldPropertyCellType::MASK_PROPERTY_CELL_TYPE },
        >(this as *mut CodeStubAssembler, TNode::<Word32T>::from_t_node_int32_t(details));
        rt::object!(
            constant = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            store = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(type_),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyCellType::Constant as i32,
                )),
            )),
            constant,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(type_),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyCellType::Mutable as i32,
                )),
            )),
            store,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(cell_contents),
            )),
            not_smi,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, store);
        bind!(this, not_smi);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            miss,
            GotoHint::None,
        );
        let expected_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, cell_contents));
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, value));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(expected_map),
                TNode::<UnionObject>::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_889_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, store);
        bind!(this, store);
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_property_cell(property_cell),
            offset_of!(PropertyCell, value) as i32,
            value,
        );
        ExitPoint::return_(exit_point, value);
        bind!(this, constant);
        // Since |value| is never the hole, the equality check below also handles an
        // invalidated property cell correctly.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(cell_contents),
                TNode::<UnionObject>::from_t_node_object(value),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1840_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        ExitPoint::return_(exit_point, value);
    }

    pub unsafe fn keyed_store_ic(this: *mut Self, p: *const StoreICParameters) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapObject>,
                var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_polymorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                try_megamorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                no_feedback = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                try_polymorphic_name = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let receiver_map = StoreICParameters::receiver_map(p);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                    this as *mut CodeStubAssembler,
                    receiver_map,
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(StoreICParameters::vector(p)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_406_VALUE.p() }),
                )),
                no_feedback,
                GotoHint::None,
            );
            // Check monomorphic case.
            let weak_receiver_map =
                TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(receiver_map),
                ));
            let feedback = Self::try_monomorphic_case(
                this,
                StoreICParameters::slot(p),
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        StoreICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_receiver_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            bind!(this, if_handler);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedStoreIC_if_handler".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1048_VALUE.p() }),
                ),
            );
            Self::handle_store_ic_handler_case(
                this,
                p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::SupportElements,
            );
            bind!(this, try_polymorphic);
            let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
            );
            // CheckPolymorphic case.
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedStoreIC_try_polymorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1205_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1572_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            Self::handle_polymorphic_case(
                this,
                weak_receiver_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                if_handler,
                var_handler,
                miss,
            );
            bind!(this, try_megamorphic);
            // Check megamorphic case.
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedStoreIC_try_megamorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1143_VALUE.p() }),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1087_VALUE.p() }),
                )),
                no_feedback,
                try_polymorphic_name,
                BranchHint::None,
            );
            bind!(this, no_feedback);
            CodeAssembler::tail_call_builtin_t_node_object::<
                UnionHeapNumberBigInt,
                Object,
                Object,
                TaggedIndex,
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                builtin::KeyedStoreIC_Megamorphic,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                StoreICParameters::receiver(p),
                StoreICParameters::name(p),
                StoreICParameters::value(p),
                StoreICParameters::slot(p),
                StoreICParameters::vector(p),
            );
            bind!(this, try_polymorphic_name);
            {
                // We might have a name in feedback, and a fixed array in the next slot.
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"KeyedStoreIC_try_polymorphic_name".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_728_VALUE.p() }),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Name>,
                    var_name = TypedCodeAssemblerVariable::<Name>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    if_polymorphic_name = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    feedback_matches = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_internalized = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_notinternalized = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                // Fast-case: The recorded {feedback} matches the {name}.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                        TNode::<UnionObject>::from_t_node_object(StoreICParameters::name(p)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_831_VALUE.p() }),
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
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    CodeStubAssembler::try_to_name(
                        this as *mut CodeStubAssembler,
                        StoreICParameters::name(p),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        if_notinternalized,
                    );
                }
                bind!(this, if_internalized);
                // The {var_name} now contains a unique name.
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                        TNode::<UnionObject>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_257_VALUE.p() }),
                    )),
                    if_polymorphic_name,
                    miss,
                    BranchHint::None,
                );
                bind!(this, if_notinternalized);
                {
                    rt::object!(
                        TypedCodeAssemblerVariable<IntPtrT>,
                        var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    CodeStubAssembler::try_internalize_string(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        )),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        miss,
                    );
                }
                bind!(this, feedback_matches);
                TypedCodeAssemblerVariable::<Name>::assign(
                    var_name,
                    <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_polymorphic_name);
                bind!(this, if_polymorphic_name);
                {
                    // If the name comparison succeeded, we know we have a feedback vector
                    // with at least one map/handler pair.
                    let feedback_element = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base_code_assembler,
                                StoreICParameters::vector(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        StoreICParameters::slot(p),
                        TAGGED_SIZE,
                    );
                    let array = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_weak_fixed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            feedback_element,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    rt::object!(
                        TypedCodeAssemblerVariable<UnionHeapObject>,
                        var_polymorphic_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    rt::object!(
                        if_polymorphic_handler = CodeAssemblerLabel::construct_with_merged_variable(
                            &raw mut (*this).base.base_code_assembler,
                            var_polymorphic_handler as *mut CodeAssemblerVariable,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    Self::handle_polymorphic_case(
                        this,
                        weak_receiver_map,
                        array,
                        if_polymorphic_handler,
                        var_polymorphic_handler,
                        miss,
                    );
                    bind!(this, if_polymorphic_handler);
                    let name_p = StoreICParameters::with_name(
                        p,
                        TNode::<Object>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                    );
                    Self::handle_store_ic_handler_case(
                        this,
                        &raw const name_p,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_polymorphic_handler),
                        miss,
                        ICMode::NonGlobalIC,
                        ElementSupport::SupportElements,
                    );
                }
            }
        }
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"KeyedStoreIC_miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_654_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_object_2::<TaggedIndex, HeapObject, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::KeyedStoreIC_Miss,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::value(p),
            StoreICParameters::slot(p),
            StoreICParameters::vector(p),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
        );
    }

    pub unsafe fn define_keyed_own_ic(this: *mut Self, p: *const StoreICParameters) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            {
                // TODO(v8:13451): Port set_function_name to an ic so that we can remove
                // the runtime call here. Potentially we may also remove the
                // StoreICParameters flags and have builtins:kDefineKeyedOwnIC reusing
                // StoreWithVectorDescriptor again.
                rt::object!(
                    did_set_function_name_if_needed = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let needs_set_function_name = CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, StoreICParameters::flags(p)),
                    CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        DefineKeyedOwnPropertyFlag::SetFunctionName as i32,
                    ),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node_int32_t(needs_set_function_name),
                    did_set_function_name_if_needed,
                    GotoHint::None,
                );
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"DefineKeyedOwnIC_set_function_name".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1938_VALUE.p() }),
                    ),
                );
                CodeAssembler::call_runtime_function_id_3::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::SetFunctionName,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::value(p),
                    StoreICParameters::name(p),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, did_set_function_name_if_needed);
                bind!(this, did_set_function_name_if_needed);
            }
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapObject>,
                var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_polymorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                try_megamorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                no_feedback = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                try_polymorphic_name = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let receiver_map = StoreICParameters::receiver_map(p);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                    this as *mut CodeStubAssembler,
                    receiver_map,
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(StoreICParameters::vector(p)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_162_VALUE.p() }),
                )),
                no_feedback,
                GotoHint::None,
            );
            // Check monomorphic case.
            let weak_receiver_map =
                TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(receiver_map),
                ));
            let feedback = Self::try_monomorphic_case(
                this,
                StoreICParameters::slot(p),
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        StoreICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_receiver_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            bind!(this, if_handler);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_if_handler".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1018_VALUE.p() }),
                ),
            );
            Self::handle_store_ic_handler_case(
                this,
                p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                ICMode::NonGlobalIC,
                ElementSupport::SupportElements,
            );
            bind!(this, try_polymorphic);
            let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
            );
            // CheckPolymorphic case.
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_try_polymorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_769_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_564_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            Self::handle_polymorphic_case(
                this,
                weak_receiver_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                if_handler,
                var_handler,
                miss,
            );
            bind!(this, try_megamorphic);
            // Check megamorphic case.
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"DefineKeyedOwnIC_try_megamorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1560_VALUE.p() }),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_777_VALUE.p() }),
                )),
                no_feedback,
                try_polymorphic_name,
                BranchHint::None,
            );
            bind!(this, no_feedback);
            CodeAssembler::tail_call_builtin_t_node_t_node::<UnionHeapNumberBigInt, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::DefineKeyedOwnIC_Megamorphic,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                StoreICParameters::receiver(p),
                StoreICParameters::name(p),
                StoreICParameters::value(p),
            );
            bind!(this, try_polymorphic_name);
            {
                // We might have a name in feedback, and a fixed array in the next slot.
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"DefineKeyedOwnIC_try_polymorphic_name".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1492_VALUE.p() }),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Name>,
                    var_name = TypedCodeAssemblerVariable::<Name>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    if_polymorphic_name = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    feedback_matches = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_internalized = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_notinternalized = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                // Fast-case: The recorded {feedback} matches the {name}.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                        TNode::<UnionObject>::from_t_node_object(StoreICParameters::name(p)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_22_VALUE.p() }),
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
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    CodeStubAssembler::try_to_name(
                        this as *mut CodeStubAssembler,
                        StoreICParameters::name(p),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        if_notinternalized,
                    );
                }
                bind!(this, if_internalized);
                // The {var_name} now contains a unique name.
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                        TNode::<UnionObject>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_463_VALUE.p() }),
                    )),
                    if_polymorphic_name,
                    miss,
                    BranchHint::None,
                );
                bind!(this, if_notinternalized);
                {
                    rt::object!(
                        TypedCodeAssemblerVariable<IntPtrT>,
                        var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    CodeStubAssembler::try_internalize_string(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        )),
                        miss,
                        var_index,
                        if_internalized,
                        var_name,
                        miss,
                        miss,
                    );
                }
                bind!(this, feedback_matches);
                TypedCodeAssemblerVariable::<Name>::assign(
                    var_name,
                    <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            StoreICParameters::name(p),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_polymorphic_name);
                bind!(this, if_polymorphic_name);
                {
                    // If the name comparison succeeded, we know we have a feedback vector
                    // with at least one map/handler pair.
                    let feedback_element = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base_code_assembler,
                                StoreICParameters::vector(p),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        StoreICParameters::slot(p),
                        TAGGED_SIZE,
                    );
                    let array = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_weak_fixed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            feedback_element,
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    rt::object!(
                        TypedCodeAssemblerVariable<UnionHeapObject>,
                        var_polymorphic_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    rt::object!(
                        if_polymorphic_handler = CodeAssemblerLabel::construct_with_merged_variable(
                            &raw mut (*this).base.base_code_assembler,
                            var_polymorphic_handler as *mut CodeAssemblerVariable,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    Self::handle_polymorphic_case(
                        this,
                        weak_receiver_map,
                        array,
                        if_polymorphic_handler,
                        var_polymorphic_handler,
                        miss,
                    );
                    bind!(this, if_polymorphic_handler);
                    let name_p = StoreICParameters::with_name(
                        p,
                        TNode::<Object>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_name)),
                    );
                    Self::handle_store_ic_handler_case(
                        this,
                        &raw const name_p,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_polymorphic_handler),
                        miss,
                        ICMode::NonGlobalIC,
                        ElementSupport::SupportElements,
                    );
                }
            }
        }
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"DefineKeyedOwnIC_miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1005_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_object_2::<TaggedIndex, HeapObject, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::DefineKeyedOwnIC_Miss,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::value(p),
            StoreICParameters::slot(p),
            StoreICParameters::vector(p),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
        );
    }

    pub unsafe fn store_in_array_literal_ic(this: *mut Self, p: *const StoreICParameters) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapObject>,
                var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                try_polymorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                try_megamorphic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let array_map = StoreICParameters::receiver_map(p);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                    this as *mut CodeStubAssembler,
                    array_map,
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(StoreICParameters::vector(p)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_666_VALUE.p() }),
                )),
                no_feedback,
                GotoHint::None,
            );
            let weak_array_map =
                TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_map(array_map),
                ));
            let feedback = Self::try_monomorphic_case(
                this,
                StoreICParameters::slot(p),
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        StoreICParameters::vector(p),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_array_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            bind!(this, if_handler);
            {
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"StoreInArrayLiteralIC_if_handler".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_14_VALUE.p() }),
                    ),
                );
                // This is a stripped-down version of handle_store_ic_handler_case.
                rt::object!(
                    if_transitioning_element_store = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_smi_handler = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                // Check used to identify the Slow case.
                // Currently only the Slow case uses a Smi handler.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                    )),
                    if_smi_handler,
                    GotoHint::None,
                );
                let handler = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_code(
                        this as *mut CodeStubAssembler,
                        handler,
                    )),
                    if_transitioning_element_store,
                    GotoHint::None,
                );
                let code_handler = Self::cast_to_code(this, TNode::<UnionHeapObject>::from_t_node_heap_object(handler));
                CodeAssembler::tail_call_stub::<UnionHeapNumberBigInt, Object, Object, TaggedIndex, HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    &StoreWithVectorDescriptor::new().base.base,
                    code_handler,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::receiver(p),
                    StoreICParameters::name(p),
                    StoreICParameters::value(p),
                    StoreICParameters::slot(p),
                    StoreICParameters::vector(p),
                );
                bind!(this, if_transitioning_element_store);
                let maybe_transition_map = Self::load_handler_data_field(
                    this,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_data_handler_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            handler,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    1,
                );
                let transition_map =
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                            this as *mut CodeStubAssembler,
                            maybe_transition_map,
                            miss,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                        this as *mut CodeStubAssembler,
                        transition_map,
                    )),
                    miss,
                    GotoHint::None,
                );
                let code = Self::cast_to_code(
                    this,
                    TNode::<UnionHeapObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                        this as *mut CodeStubAssembler,
                        handler,
                        offset_of!(StoreHandler, base.smi_handler) as i32,
                    )),
                );
                CodeAssembler::tail_call_stub_t_node_object::<
                    UnionHeapNumberBigInt,
                    Map,
                    Object,
                    TaggedIndex,
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    &StoreTransitionDescriptor::new().base.base,
                    code,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::receiver(p),
                    StoreICParameters::name(p),
                    transition_map,
                    StoreICParameters::value(p),
                    StoreICParameters::slot(p),
                    StoreICParameters::vector(p),
                );
                bind!(this, if_smi_handler);
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"StoreInArrayLiteralIC_Slow".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_48_VALUE.p() }),
                    ),
                );
                CodeAssembler::tail_call_runtime_object_js_any(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StoreInArrayLiteralIC_Slow,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    StoreICParameters::value(p),
                    StoreICParameters::receiver(p),
                    StoreICParameters::name(p),
                );
            }
            bind!(this, try_polymorphic);
            let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
            );
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_try_polymorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_405_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1270_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            Self::handle_polymorphic_case(
                this,
                weak_array_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                if_handler,
                var_handler,
                miss,
            );
            bind!(this, try_megamorphic);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"StoreInArrayLiteralIC_try_megamorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1673_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1755_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::tail_call_runtime_object_js_any(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::StoreInArrayLiteralIC_Slow,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                StoreICParameters::value(p),
                StoreICParameters::receiver(p),
                StoreICParameters::name(p),
            );
        }
        bind!(this, no_feedback);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_NoFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_570_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_builtin_t_node_t_node::<UnionHeapNumberBigInt, Object, Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::CreateDataProperty,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
            StoreICParameters::value(p),
        );
        bind!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StoreInArrayLiteralIC_miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_519_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_object_2::<TaggedIndex, HeapObject, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::StoreInArrayLiteralIC_Miss,
            TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
            StoreICParameters::value(p),
            StoreICParameters::slot(p),
            StoreICParameters::vector(p),
            StoreICParameters::receiver(p),
            StoreICParameters::name(p),
        );
    }

    // Public methods.

    pub unsafe fn generate_load_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2007_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_622_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1794_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_992_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_310_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::load_ic(this, &raw const p);
    }

    pub unsafe fn generate_load_ic_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_646_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_389_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1457_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1221_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1160_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::try_probe_stub_cache(
            this,
            Isolate::load_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler)),
            LoadICParameters::receiver_and_lookup_start_object(&raw const p),
            LoadICParameters::receiver_and_lookup_start_object_map(&raw const p),
            <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, if_handler);
        rt::object!(lazy_p = LazyLoadICParameters::construct(&raw const p));
        Self::handle_load_ic_handler_case(
            this,
            lazy_p,
            TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
            miss,
            &raw mut direct_exit,
            ICMode::NonGlobalIC,
            OnNonExistent::ReturnUndefined,
            ElementSupport::OnlyProperties,
            LoadAccessMode::Load,
        );
        bind!(this, miss);
        ExitPoint::return_call_runtime::<HeapObject>(
            &raw mut direct_exit,
            FunctionId::LoadIC_Miss,
            context,
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_noninlined(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1819_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_744_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2039_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_feedback_vector(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_708_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1723_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let feedback_element = CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
            this as *mut CodeStubAssembler,
            vector,
            slot,
            0,
        );
        let feedback = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                feedback_element,
                rt::EMPTY.as_ptr(),
            ),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode::<HeapObject>::from_t_node_feedback_vector(vector),
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        let lookup_start_object_map = LoadICParameters::lookup_start_object_map(&raw const p);
        Self::load_ic_noninlined(
            this,
            &raw const p,
            lookup_start_object_map,
            feedback,
            var_handler,
            if_handler,
            miss,
            &raw mut direct_exit,
        );
        bind!(this, if_handler);
        {
            rt::object!(lazy_p = LazyLoadICParameters::construct(&raw const p));
            Self::handle_load_ic_handler_case(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Load,
            );
        }
        bind!(this, miss);
        ExitPoint::return_call_runtime::<FeedbackVector>(
            &raw mut direct_exit,
            FunctionId::LoadIC_Miss,
            context,
            LoadICParameters::receiver(&raw const p),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_no_feedback(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadNoFeedbackDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_275_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2030_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadNoFeedbackDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_331_VALUE.p() }),
        );
        let ic_kind = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            LoadNoFeedbackDescriptorParameterIndices::ICKind as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1635_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            CodeAssembler::tagged_index_constant(
                &raw mut (*this).base.base_code_assembler,
                FeedbackSlot::invalid().to_int() as isize,
            ),
            TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::load_ic_no_feedback(this, &raw const p, ic_kind);
    }

    pub unsafe fn generate_load_ic_trampoline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1252_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_33_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_758_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1314_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::LoadIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_uninitialized_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1416_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1227_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_913_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        rt::object!(
            uninitialized = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Load feedback slot.
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET - HEAP_OBJECT_TAG;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::element_offset_from_index_tagged_index(
            this as *mut CodeStubAssembler,
            slot,
            ElementsKind::HOLEY_ELEMENTS,
            0,
        );
        let feedback = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_reference_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_with_offset::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    vector.to_node_ptr(),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        offset,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            header_size as isize,
                        ),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // We always patch LoadICUninitializedBaseline to another handler. If the
        // feedback slot is set but the stub is still LoadICUninitializedBaseline,
        // this means that either the feedback slot is set before the Baseline code is
        // compiled, or there exists multiple LoadICUninitializedBaseline calls that
        // share a same feedback slot. In either case, we will patch the stub
        // according to the existing feedback.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object_reference(feedback),
                TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::uninitialized_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2035_VALUE.p() }),
            )),
            uninitialized,
            GotoHint::None,
        );
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<UnionHeapNumberBigInt, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::PatchLoadICUninitializedBaseline,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
        bind!(this, uninitialized);
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<UnionHeapNumberBigInt, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::LoadIC_Miss_FromBaseline,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_generic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_471_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1586_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_918_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode::<HeapObject>::from_t_node_feedback_vector(vector),
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::load_ic(this, &raw const p);
    }

    pub unsafe fn generate_load_ic_field_baseline(
        this: *mut Self,
        field_location: FieldLocation,
        field_kind: FieldKind,
        field_index: i32,
    ) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1548_VALUE.p() }),
        );
        let mut name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_40_VALUE.p() }),
        );
        let mut slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_442_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        // lazy_context
        // lazy_name
        // lazy_slot
        rt::local!(lazy_p, LazyLoadICParameters);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            rt::temp!(t_3, function_2<TNode<TaggedIndex>>);
            function_2::<TNode<Context>>::construct::<AccessorAssemblerGenerateLoadICFieldBaselineClosure>(
                t.p(),
                AccessorAssemblerGenerateLoadICFieldBaselineClosure { this_: this },
            );
            LazyLoadICParameters::construct_with_context(
                lazy_p,
                t.live(),
                receiver,
                {
                    function_2::<TNode<Object>>::construct::<AccessorAssemblerGenerateLoadICFieldBaselineClosure_2>(
                        t_2.p(),
                        AccessorAssemblerGenerateLoadICFieldBaselineClosure_2 { name: &raw mut name },
                    );
                    t_2.live()
                },
                {
                    function_2::<TNode<TaggedIndex>>::construct::<AccessorAssemblerGenerateLoadICFieldBaselineClosure_3>(
                        t_3.p(),
                        AccessorAssemblerGenerateLoadICFieldBaselineClosure_3 { slot: &raw mut slot },
                    );
                    t_3.live()
                },
                TNode::<HeapObject>::from_t_node_feedback_vector(vector),
                optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
                optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        Self::load_ic_field(this, lazy_p, field_location, field_kind, field_index);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLoadICFieldBaselineClosure {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLoadICFieldBaselineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLoadICFieldBaselineClosure_2 {
    pub name: *mut TNode<Object>,
}

impl AccessorAssemblerGenerateLoadICFieldBaselineClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLoadICFieldBaselineClosure_3 {
    pub slot: *mut TNode<TaggedIndex>,
}

impl AccessorAssemblerGenerateLoadICFieldBaselineClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { *(*this).slot }
}

impl Call<TNode<Context>, 0> for AccessorAssemblerGenerateLoadICFieldBaselineClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        AccessorAssemblerGenerateLoadICFieldBaselineClosure::call(this)
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerGenerateLoadICFieldBaselineClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerGenerateLoadICFieldBaselineClosure_2::call(this)
    }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLoadICFieldBaselineClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerGenerateLoadICFieldBaselineClosure_3::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_load_ic_constant_from_prototype_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_637_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_659_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1359_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(receiver),
            )),
            miss,
            GotoHint::None,
        );
        let map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<UnionHeapNumberBigInt, HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
            ),
        );
        let weak_map = TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(
            CodeStubAssembler::make_weak(this as *mut CodeStubAssembler, TNode::<HeapObject>::from_t_node_map(map)),
        );
        Self::try_monomorphic_case(this, slot, vector, weak_map, if_handler, var_handler, miss);
        bind!(this, if_handler);
        {
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_strong(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_code(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                miss,
                GotoHint::None,
            );
            let handler = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_data_handler_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // Check prototype validity cell.
            let maybe_validity_cell = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                offset_of!(LoadHandler, base.validity_cell) as i32,
            );
            let validity_cell_value = Self::check_prototype_validity_cell(this, maybe_validity_cell, miss);
            // check_prototype_validity_cell guarantees that the returned value is not
            // a cleared weak reference value.
            // Check handler's kind.
            let smi_handler =
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_object_field(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_data_handler(handler),
                        offset_of!(LoadHandler, base.smi_handler) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    smi_handler,
                    CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base_code_assembler,
                        BitFieldLoadHandlerKind::encode_load_handler_kind(LoadHandlerKind::ConstantFromPrototype)
                            as i32,
                    ),
                )),
                miss,
                GotoHint::None,
            );
            // Load constant from the handler.
            rt::object!(
                is_smi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_not_smi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let constant = Self::load_handler_data_field(this, handler, 1);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    constant,
                )),
                is_smi,
                is_not_smi,
                BranchHint::None,
            );
            bind!(this, is_smi);
            let result =
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    constant,
                    rt::EMPTY.as_ptr(),
                ));
            ExitPoint::return_(&raw mut direct_exit, result);
            bind!(this, is_not_smi);
            let result = TNode::<Object>::from_t_node_heap_object(
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    this as *mut CodeStubAssembler,
                    constant,
                    miss,
                ),
            );
            ExitPoint::return_(&raw mut direct_exit, result);
        }
        bind!(this, miss);
        ExitPoint::return_call_runtime::<FeedbackVector>(
            &raw mut direct_exit,
            FunctionId::LoadIC_Miss_FromBaseline,
            context,
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_string_length_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1570_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2025_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            update_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(receiver),
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                this as *mut CodeStubAssembler,
                CodeAssembler::unchecked_cast_t_node::<UnionHeapNumberBigInt, HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    receiver,
                ),
            )),
            miss,
            GotoHint::None,
        );
        let result = CodeStubAssembler::load_string_length_as_smi(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<UnionHeapNumberBigInt, String>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
            ),
        );
        // Check if feedback slot is uninitialized.
        // TODO(chromium:429351411): Consider removing this check when we have a
        // bytecode hint.
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET - HEAP_OBJECT_TAG;
        // Adding |header_size| with a separate IntPtrAdd rather than passing it
        // into ElementOffsetFromIndex() allows it to be folded into a single
        // [base, index, offset] indirect memory access on x64.
        let offset = CodeStubAssembler::element_offset_from_index_tagged_index(
            this as *mut CodeStubAssembler,
            slot,
            ElementsKind::HOLEY_ELEMENTS,
            0,
        );
        let feedback = <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_heap_object_reference_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapObject>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_with_offset::<UnionHeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    vector.to_node_ptr(),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        offset,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            header_size as isize,
                        ),
                    )),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_heap_object_reference(feedback),
                TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::uninitialized_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_273_VALUE.p() }),
            )),
            update_feedback,
            GotoHint::None,
        );
        ExitPoint::return_(&raw mut direct_exit, TNode::<Object>::from_t_node_smi(result));
        bind!(this, update_feedback);
        CodeAssembler::tail_call_runtime_t_node_t_node::<UnionHeapNumberBigInt, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GetStringLengthAndUpdateFeedback,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            slot,
            vector,
        );
        bind!(this, miss);
        ExitPoint::return_call_runtime::<FeedbackVector>(
            &raw mut direct_exit,
            FunctionId::LoadIC_Miss_FromBaseline,
            context,
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_ic_trampoline_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1188_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1625_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_282_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1901_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::LoadIC_Megamorphic,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_super_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverAndVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_187_VALUE.p() }),
        );
        let lookup_start_object = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverAndVectorDescriptorParameterIndices::LookupStartObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_445_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverAndVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1968_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverAndVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_606_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverAndVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_691_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverAndVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1804_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(lookup_start_object),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::load_super_ic(this, &raw const p);
    }

    pub unsafe fn generate_load_super_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1003_VALUE.p() }),
        );
        let lookup_start_object = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverBaselineDescriptorParameterIndices::LookupStartObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_133_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_478_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithReceiverBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1937_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::LoadSuperIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            lookup_start_object,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_global_ic_no_feedback(this: *mut Self) {
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_304_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalNoFeedbackDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1201_VALUE.p() }),
        );
        let ic_kind = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalNoFeedbackDescriptorParameterIndices::ICKind as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1107_VALUE.p() }),
        );
        Self::load_global_ic_no_feedback(this, context, name, ic_kind);
    }

    pub unsafe fn generate_load_global_ic(this: *mut Self, typeof_mode: TypeofMode) {
        let name = CodeAssembler::parameter_name(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1142_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_774_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_523_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_615_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        // lazy_slot
        // lazy_context
        // lazy_name
        {
            rt::temp!(t, function_2<TNode<TaggedIndex>>);
            rt::temp!(t_2, function_2<TNode<Context>>);
            rt::temp!(t_3, function_2<TNode<Name>>);
            function_2::<TNode<TaggedIndex>>::construct::<AccessorAssemblerGenerateLoadGlobalICClosure>(
                t.p(),
                AccessorAssemblerGenerateLoadGlobalICClosure { slot },
            );
            Self::load_global_ic(
                this,
                vector,
                t.live(),
                {
                    function_2::<TNode<Context>>::construct::<AccessorAssemblerGenerateLoadGlobalICClosure_2>(
                        t_2.p(),
                        AccessorAssemblerGenerateLoadGlobalICClosure_2 { context },
                    );
                    t_2.live()
                },
                {
                    function_2::<TNode<Name>>::construct::<AccessorAssemblerGenerateLoadGlobalICClosure_3>(
                        t_3.p(),
                        AccessorAssemblerGenerateLoadGlobalICClosure_3 { name },
                    );
                    t_3.live()
                },
                typeof_mode,
                &raw mut direct_exit,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLoadGlobalICClosure {
    pub slot: TNode<TaggedIndex>,
}

impl AccessorAssemblerGenerateLoadGlobalICClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { (*this).slot }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLoadGlobalICClosure_2 {
    pub context: TNode<Context>,
}

impl AccessorAssemblerGenerateLoadGlobalICClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLoadGlobalICClosure_3 {
    pub name: TNode<Name>,
}

impl AccessorAssemblerGenerateLoadGlobalICClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Name> { (*this).name }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLoadGlobalICClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> { AccessorAssemblerGenerateLoadGlobalICClosure::call(this) }
}

impl Call<TNode<Context>, 0> for AccessorAssemblerGenerateLoadGlobalICClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { AccessorAssemblerGenerateLoadGlobalICClosure_2::call(this) }
}

impl Call<TNode<Name>, 0> for AccessorAssemblerGenerateLoadGlobalICClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Name> { AccessorAssemblerGenerateLoadGlobalICClosure_3::call(this) }
}

impl AccessorAssembler {
    pub unsafe fn generate_load_global_ic_trampoline(this: *mut Self, typeof_mode: TypeofMode) {
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_249_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_460_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1156_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::<Object>::from_t_node_context(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_load_global_ic_baseline(this: *mut Self, typeof_mode: TypeofMode) {
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_59_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadGlobalBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1015_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::<Object>::from_t_node_context(context),
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn lookup_context(
        this: *mut Self,
        lazy_name: *mut function_2<TNode<Object>>,
        depth: TNode<TaggedIndex>,
        lazy_slot: *mut function_2<TNode<TaggedIndex>>,
        context: TNode<Context>,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
    ) {
        rt::object!(
            slowpath = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Check for context extensions to allow the fast path.
        let slot_context = CodeStubAssembler::goto_if_has_context_extension_up_to_depth(
            this as *mut CodeStubAssembler,
            context,
            CodeAssembler::unsigned(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_word_to_int32(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::tagged_index_to_int_ptr(
                        this as *mut CodeStubAssembler,
                        depth,
                    )),
                )),
            ),
            slowpath,
        );
        // Fast path does a normal load context.
        let slot = function_2::<TNode<TaggedIndex>>::call(lazy_slot);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            if matches!(context_mode, ContextMode::HasContextCells) {
                TorqueGeneratedExportedMacrosAssembler::LoadContextElement(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    slot_context,
                    CodeStubAssembler::tagged_index_to_int_ptr(this as *mut CodeStubAssembler, slot),
                )
            } else {
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    slot_context,
                    CodeStubAssembler::tagged_index_to_int_ptr(this as *mut CodeStubAssembler, slot),
                )
            },
        );
        // Slow path when we have to call out to the runtime.
        bind!(this, slowpath);
        let name = function_2::<TNode<Object>>::call(lazy_name);
        let function_id: FunctionId = if matches!(typeof_mode, TypeofMode::Inside) {
            FunctionId::LoadLookupSlotInsideTypeof
        } else {
            FunctionId::LoadLookupSlot
        };
        CodeAssembler::tail_call_runtime_object_function_id_2(
            &raw mut (*this).base.base_code_assembler,
            function_id,
            TNode::<Object>::from_t_node_context(context),
            name,
        );
    }

    pub unsafe fn generate_lookup_context_trampoline(
        this: *mut Self,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
    ) {
        {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<TaggedIndex>>);
            function_2::<TNode<Object>>::construct::<AccessorAssemblerGenerateLookupContextTrampolineClosure>(
                t.p(),
                AccessorAssemblerGenerateLookupContextTrampolineClosure { this_: this },
            );
            Self::lookup_context(
                this,
                t.live(),
                CodeAssembler::parameter_tagged_index(
                    &raw mut (*this).base.base_code_assembler,
                    LookupTrampolineDescriptorParameterIndices::Depth as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1994_VALUE.p() }),
                ),
                {
                    function_2::<TNode<TaggedIndex>>::construct::<
                        AccessorAssemblerGenerateLookupContextTrampolineClosure_2,
                    >(
                        t_2.p(), AccessorAssemblerGenerateLookupContextTrampolineClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                CodeAssembler::parameter_context(
                    &raw mut (*this).base.base_code_assembler,
                    LookupTrampolineDescriptorParameterIndices::Context as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1421_VALUE.p() }),
                ),
                typeof_mode,
                context_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupContextTrampolineClosure {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupContextTrampolineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        CodeAssembler::parameter_object(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupTrampolineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_839_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupContextTrampolineClosure_2 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupContextTrampolineClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        CodeAssembler::parameter_tagged_index(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupTrampolineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1753_VALUE.p() }),
        )
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerGenerateLookupContextTrampolineClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerGenerateLookupContextTrampolineClosure::call(this)
    }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLookupContextTrampolineClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerGenerateLookupContextTrampolineClosure_2::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_lookup_context_baseline(
        this: *mut Self,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
    ) {
        {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<TaggedIndex>>);
            function_2::<TNode<Object>>::construct::<AccessorAssemblerGenerateLookupContextBaselineClosure>(
                t.p(),
                AccessorAssemblerGenerateLookupContextBaselineClosure { this_: this },
            );
            Self::lookup_context(
                this,
                t.live(),
                CodeAssembler::parameter_tagged_index(
                    &raw mut (*this).base.base_code_assembler,
                    LookupBaselineDescriptorParameterIndices::Depth as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_717_VALUE.p() }),
                ),
                {
                    function_2::<TNode<TaggedIndex>>::construct::<
                        AccessorAssemblerGenerateLookupContextBaselineClosure_2,
                    >(
                        t_2.p(), AccessorAssemblerGenerateLookupContextBaselineClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler),
                typeof_mode,
                context_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupContextBaselineClosure {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupContextBaselineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        CodeAssembler::parameter_object(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_623_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupContextBaselineClosure_2 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupContextBaselineClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        CodeAssembler::parameter_tagged_index(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1217_VALUE.p() }),
        )
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerGenerateLookupContextBaselineClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerGenerateLookupContextBaselineClosure::call(this)
    }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLookupContextBaselineClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerGenerateLookupContextBaselineClosure_2::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn lookup_global_ic(
        this: *mut Self,
        lazy_name: *mut function_2<TNode<Object>>,
        depth: TNode<TaggedIndex>,
        lazy_slot: *mut function_2<TNode<TaggedIndex>>,
        context: TNode<Context>,
        lazy_feedback_vector: *mut function_2<TNode<FeedbackVector>>,
        typeof_mode: TypeofMode,
    ) {
        rt::object!(
            slowpath = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Check for context extensions to allow the fast path
        CodeStubAssembler::goto_if_has_context_extension_up_to_depth(
            this as *mut CodeStubAssembler,
            context,
            CodeAssembler::unsigned(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_word_to_int32(
                    this as *mut CodeStubAssembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::tagged_index_to_int_ptr(
                        this as *mut CodeStubAssembler,
                        depth,
                    )),
                )),
            ),
            slowpath,
        );
        // Fast path does a normal load global
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            Builtins::LoadGlobalICInOptimizedCode(typeof_mode),
            TNode::<Object>::from_t_node_context(context),
            function_2::<TNode<Object>>::call(lazy_name),
            function_2::<TNode<TaggedIndex>>::call(lazy_slot),
            function_2::<TNode<FeedbackVector>>::call(lazy_feedback_vector),
        );
        // Slow path when we have to call out to the runtime
        bind!(this, slowpath);
        let function_id: FunctionId = if matches!(typeof_mode, TypeofMode::Inside) {
            FunctionId::LoadLookupSlotInsideTypeof
        } else {
            FunctionId::LoadLookupSlot
        };
        CodeAssembler::tail_call_runtime_object_function_id_2(
            &raw mut (*this).base.base_code_assembler,
            function_id,
            TNode::<Object>::from_t_node_context(context),
            function_2::<TNode<Object>>::call(lazy_name),
        );
    }

    pub unsafe fn generate_lookup_global_ic(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<TaggedIndex>>);
            rt::temp!(t_3, function_2<TNode<FeedbackVector>>);
            function_2::<TNode<Object>>::construct::<AccessorAssemblerGenerateLookupGlobalICClosure>(
                t.p(),
                AccessorAssemblerGenerateLookupGlobalICClosure { this_: this },
            );
            Self::lookup_global_ic(
                this,
                t.live(),
                CodeAssembler::parameter_tagged_index(
                    &raw mut (*this).base.base_code_assembler,
                    LookupWithVectorDescriptorParameterIndices::Depth as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_269_VALUE.p() }),
                ),
                {
                    function_2::<TNode<TaggedIndex>>::construct::<AccessorAssemblerGenerateLookupGlobalICClosure_2>(
                        t_2.p(),
                        AccessorAssemblerGenerateLookupGlobalICClosure_2 { this_: this },
                    );
                    t_2.live()
                },
                CodeAssembler::parameter_context(
                    &raw mut (*this).base.base_code_assembler,
                    LookupWithVectorDescriptorParameterIndices::Context as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_721_VALUE.p() }),
                ),
                {
                    function_2::<TNode<FeedbackVector>>::construct::<AccessorAssemblerGenerateLookupGlobalICClosure_3>(
                        t_3.p(),
                        AccessorAssemblerGenerateLookupGlobalICClosure_3 { this_: this },
                    );
                    t_3.live()
                },
                typeof_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICClosure {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        CodeAssembler::parameter_object(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1686_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICClosure_2 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        CodeAssembler::parameter_tagged_index(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1681_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICClosure_3 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeAssembler::parameter_feedback_vector(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1566_VALUE.p() }),
        )
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerGenerateLookupGlobalICClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { AccessorAssemblerGenerateLookupGlobalICClosure::call(this) }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLookupGlobalICClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerGenerateLookupGlobalICClosure_2::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for AccessorAssemblerGenerateLookupGlobalICClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        AccessorAssemblerGenerateLookupGlobalICClosure_3::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_lookup_global_ic_trampoline(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<TaggedIndex>>);
            rt::temp!(t_3, function_2<TNode<FeedbackVector>>);
            function_2::<TNode<Object>>::construct::<AccessorAssemblerGenerateLookupGlobalICTrampolineClosure>(
                t.p(),
                AccessorAssemblerGenerateLookupGlobalICTrampolineClosure { this_: this },
            );
            Self::lookup_global_ic(
                this,
                t.live(),
                CodeAssembler::parameter_tagged_index(
                    &raw mut (*this).base.base_code_assembler,
                    LookupTrampolineDescriptorParameterIndices::Depth as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_24_VALUE.p() }),
                ),
                {
                    function_2::<TNode<TaggedIndex>>::construct::<
                        AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2,
                    >(
                        t_2.p(), AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                CodeAssembler::parameter_context(
                    &raw mut (*this).base.base_code_assembler,
                    LookupTrampolineDescriptorParameterIndices::Context as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_308_VALUE.p() }),
                ),
                {
                    function_2::<TNode<FeedbackVector>>::construct::<
                        AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3,
                    >(
                        t_3.p(), AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3 { this_: this }
                    );
                    t_3.live()
                },
                typeof_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICTrampolineClosure {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICTrampolineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        CodeAssembler::parameter_object(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupTrampolineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_668_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        CodeAssembler::parameter_tagged_index(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupTrampolineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_542_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_for_stub((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerGenerateLookupGlobalICTrampolineClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerGenerateLookupGlobalICTrampolineClosure::call(this)
    }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_2::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        AccessorAssemblerGenerateLookupGlobalICTrampolineClosure_3::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_lookup_global_ic_baseline(this: *mut Self, typeof_mode: TypeofMode) {
        {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<TaggedIndex>>);
            rt::temp!(t_3, function_2<TNode<FeedbackVector>>);
            function_2::<TNode<Object>>::construct::<AccessorAssemblerGenerateLookupGlobalICBaselineClosure>(
                t.p(),
                AccessorAssemblerGenerateLookupGlobalICBaselineClosure { this_: this },
            );
            Self::lookup_global_ic(
                this,
                t.live(),
                CodeAssembler::parameter_tagged_index(
                    &raw mut (*this).base.base_code_assembler,
                    LookupBaselineDescriptorParameterIndices::Depth as i32,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_166_VALUE.p() }),
                ),
                {
                    function_2::<TNode<TaggedIndex>>::construct::<
                        AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2,
                    >(
                        t_2.p(), AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler),
                {
                    function_2::<TNode<FeedbackVector>>::construct::<
                        AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3,
                    >(
                        t_3.p(), AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3 { this_: this }
                    );
                    t_3.live()
                },
                typeof_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICBaselineClosure {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICBaselineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        CodeAssembler::parameter_object(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1722_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        CodeAssembler::parameter_tagged_index(
            &raw mut (*(*this).this_).base.base_code_assembler,
            LookupBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1038_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3 {
    pub this_: *mut AccessorAssembler,
}

impl AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Call<TNode<Object>, 0> for AccessorAssemblerGenerateLookupGlobalICBaselineClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        AccessorAssemblerGenerateLookupGlobalICBaselineClosure::call(this)
    }
}

impl Call<TNode<TaggedIndex>, 0> for AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        AccessorAssemblerGenerateLookupGlobalICBaselineClosure_2::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        AccessorAssemblerGenerateLookupGlobalICBaselineClosure_3::call(this)
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_keyed_load_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_667_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1229_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_224_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_671_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::keyed_load_ic(this, &raw const p, LoadAccessMode::Load);
    }

    pub unsafe fn generate_enumerated_keyed_load_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1411_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_167_VALUE.p() }),
        );
        let enum_index = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::EnumIndex as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1521_VALUE.p() }),
        );
        let cache_type = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::CacheType as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_938_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_998_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1712_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_569_VALUE.p() }),
        );
        let lookup_start_object = NULLOPT;
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(lookup_start_object),
            optional::<TNode<Smi>>::from_v_ref(enum_index),
            optional::<TNode<Object>>::from_v_ref(cache_type),
        );
        Self::keyed_load_ic(this, &raw const p, LoadAccessMode::Load);
    }

    pub unsafe fn generate_keyed_load_ic_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_111_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_407_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1523_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_920_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::keyed_load_ic_generic(this, &raw const p);
    }

    pub unsafe fn generate_keyed_load_ic_trampoline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1255_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_262_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_560_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_965_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedLoadIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_load_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_729_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1650_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedLoadIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_enumerated_keyed_load_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1361_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_105_VALUE.p() }),
        );
        let enum_index = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::EnumIndex as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_925_VALUE.p() }),
        );
        let cache_type = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::CacheType as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1505_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            EnumeratedKeyedLoadBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1386_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_builtin::<
            UnionHeapNumberBigInt,
            Smi,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::EnumeratedKeyedLoadIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            enum_index,
            cache_type,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_load_ic_trampoline_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_486_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1982_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_65_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            KeyedLoadDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1212_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedLoadIC_Megamorphic,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_load_ic_polymorphic_name(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_485_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1121_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_895_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_feedback_vector(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_605_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1375_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            TNode::<HeapObject>::from_t_node_feedback_vector(vector),
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::keyed_load_ic_polymorphic_name(this, &raw const p, LoadAccessMode::Load);
    }

    pub unsafe fn generate_store_global_ic(this: *mut Self) {
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_75_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1772_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() }),
        );
        let flags = NULLOPT;
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1527_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_497_VALUE.p() }),
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            name,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        Self::store_global_ic(this, &raw const p);
    }

    pub unsafe fn generate_store_global_ic_trampoline(this: *mut Self) {
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_580_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1645_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1848_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1729_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<Object, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::StoreGlobalIC,
            TNode::<Object>::from_t_node_context(context),
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_global_ic_baseline(this: *mut Self) {
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_143_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1540_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreGlobalBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_298_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<Object, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::StoreGlobalIC,
            TNode::<Object>::from_t_node_context(context),
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1615_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_916_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_453_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1127_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1943_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_617_VALUE.p() }),
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(receiver),
            name,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        Self::store_ic(this, &raw const p);
    }

    pub unsafe fn generate_store_ic_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_266_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_928_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1045_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1223_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_340_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1945_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(receiver),
            name,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        Self::try_probe_stub_cache(
            this,
            Isolate::store_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler)),
            StoreICParameters::receiver(&raw const p),
            StoreICParameters::receiver_map(&raw const p),
            <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                name,
                rt::EMPTY.as_ptr(),
            )),
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, if_handler);
        Self::handle_store_ic_handler_case(
            this,
            &raw const p,
            TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
            miss,
            ICMode::NonGlobalIC,
            ElementSupport::OnlyProperties,
        );
        bind!(this, miss);
        ExitPoint::return_call_runtime_t_node_t_node::<Object, TaggedIndex, HeapObject, UnionHeapNumberBigInt, Object>(
            &raw mut direct_exit,
            FunctionId::StoreIC_Miss,
            context,
            value,
            slot,
            vector,
            StoreICParameters::receiver(&raw const p),
            name,
        );
    }

    pub unsafe fn generate_store_ic_trampoline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1161_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_799_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_245_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_179_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_418_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::StoreIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_ic_trampoline_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1895_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1651_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1661_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_951_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1597_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::StoreIC_Megamorphic,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1861_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_650_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1239_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::StoreIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_named_own_ic(this: *mut Self, in_literal: bool) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1021_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1233_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_344_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1903_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1743_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1385_VALUE.p() }),
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(receiver),
            name,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(flags),
            slot,
            vector,
            if in_literal { StoreICMode::DefineNamedOwnInLiteral } else { StoreICMode::DefineNamedOwn },
        );
        // StoreIC is a generic helper than handle both set and define own
        // named stores.
        Self::store_ic(this, &raw const p);
    }

    pub unsafe fn generate_define_named_own_ic_trampoline(this: *mut Self, in_literal: bool) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_642_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_132_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_838_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1407_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1827_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        let builtin: Builtin = if in_literal { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC };
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_named_own_ic_baseline(this: *mut Self, in_literal: bool) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1873_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_131_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1179_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1534_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        let builtin: Builtin = if in_literal { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC };
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_store_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_656_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1248_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1294_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1599_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_494_VALUE.p() }),
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(receiver),
            name,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        Self::keyed_store_ic(this, &raw const p);
    }

    pub unsafe fn generate_keyed_store_ic_trampoline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_417_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1136_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1778_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1193_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_254_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_store_ic_trampoline_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_754_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_236_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1197_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1726_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_836_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedStoreIC_Megamorphic,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_store_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_748_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1303_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1430_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_493_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_keyed_own_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1980_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1571_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1076_VALUE.p() }),
        );
        let flags = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_628_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_396_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_355_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_665_VALUE.p() }),
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(receiver),
            name,
            value,
            optional::<TNode<Smi>>::from_v_ref(flags),
            slot,
            vector,
            StoreICMode::DefineKeyedOwn,
        );
        Self::define_keyed_own_ic(this, &raw const p);
    }

    pub unsafe fn generate_define_keyed_own_ic_trampoline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1262_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1010_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1930_VALUE.p() }),
        );
        let flags = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_456_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_for_stub(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_builtin::<
            UnionHeapNumberBigInt,
            Object,
            Smi,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::DefineKeyedOwnIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_define_keyed_own_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1491_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1433_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_184_VALUE.p() }),
        );
        let flags = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnBaselineDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1330_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            DefineKeyedOwnBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1208_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_builtin::<
            UnionHeapNumberBigInt,
            Object,
            Smi,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::DefineKeyedOwnIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            value,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_store_in_array_literal_ic(this: *mut Self) {
        let array = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1502_VALUE.p() }),
        );
        let index = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1866_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1988_VALUE.p() }),
        );
        let flags = NULLOPT;
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_942_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1875_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1562_VALUE.p() }),
        );
        let p = Self::make_store_ic_parameters(
            this,
            context,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_ref(array),
            index,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(flags),
            slot,
            vector,
            StoreICMode::Default,
        );
        Self::store_in_array_literal_ic(this, &raw const p);
    }

    pub unsafe fn generate_store_in_array_literal_ic_baseline(this: *mut Self) {
        let array = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_632_VALUE.p() }),
        );
        let index = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_867_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1935_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            StoreBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2024_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin_t_node_object::<
            UnionHeapNumberBigInt,
            Object,
            Object,
            TaggedIndex,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_code_assembler,
            builtin::StoreInArrayLiteralIC,
            TNode::<Object>::from_t_node_context(context),
            array,
            index,
            value,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_clone_object_ic_slow(this: *mut Self) {
        let source = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Source as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p() }),
        );
        let flags = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_234_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1049_VALUE.p() }),
        );
        // The CloneObjectIC_Slow implementation uses the same call interface as
        // CloneObjectIC, so that it can be tail called from it. However, the feedback
        // slot and vector are not used.

        // First try a fast case where we copy the properties with a CSA loop.
        rt::object!(
            try_fast_case = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // For SMIs and non JSObjects we use 0 in object properties.
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            number_of_properties = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(source),
            )),
            try_fast_case,
            GotoHint::None,
        );
        let source_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, source));
        // We still want to stay in the semi-fast case for oddballs, strings,
        // proxies and such. Therefore we continue here, but using 0 in object
        // properties.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_object_map(
                this as *mut CodeStubAssembler,
                source_map,
            )),
            try_fast_case,
            GotoHint::None,
        );
        // At this point we don't know yet if for_each_enumerable_own_property can
        // handle the source object. In case it is a dictionary mode object or has
        // non simple properties the latter will bail to `runtime_copy`. For code
        // compactness we don't check it here, assuming that the number of in-object
        // properties is set to 0 (or a reasonable value).
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            number_of_properties,
            CodeStubAssembler::map_used_in_object_properties(this as *mut CodeStubAssembler, source_map),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    number_of_properties,
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    JSObject::MAP_CACHE_SIZE as isize,
                )),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, try_fast_case);
        bind!(this, try_fast_case);
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let initial_map = CodeStubAssembler::load_cached_map(
            this as *mut CodeStubAssembler,
            native_context,
            TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_properties),
            call_runtime,
        );
        let result = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            initial_map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        // Handle the case where the object literal overrides the prototype.
        {
            rt::object!(
                did_set_proto_if_needed = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let is_null_proto = CodeStubAssembler::smi_not_equal(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::smi_and(
                    this as *mut CodeStubAssembler,
                    flags,
                    CodeAssembler::smi_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ObjectLiteral::HAS_NULL_PROTOTYPE,
                    ),
                ),
                CodeAssembler::smi_constant_smi(&raw mut (*this).base.base_code_assembler, Smi::zero()),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_null_proto),
                did_set_proto_if_needed,
                GotoHint::None,
            );
            CodeAssembler::call_runtime_function_id::<JSObject, ReadOnly<Null>, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::InternalSetPrototype,
                TNode::<Object>::from_t_node_context(context),
                result,
                CodeStubAssembler::null_constant(this as *mut CodeStubAssembler),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, did_set_proto_if_needed);
            bind!(this, did_set_proto_if_needed);
        }
        // Early return for when we know there are no properties.
        CodeAssembler::return_if(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(source),
            ),
            TNode::<Object>::from_t_node_js_object(result),
        );
        CodeAssembler::return_if(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::is_null_or_undefined(this as *mut CodeStubAssembler, source),
            TNode::<Object>::from_t_node_js_object(result),
        );
        rt::object!(
            runtime_copy = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let source_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, source));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_object_map(
                this as *mut CodeStubAssembler,
                source_map,
            )),
            runtime_copy,
            GotoHint::None,
        );
        // Takes care of objects with elements.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_fixed_array_base(CodeStubAssembler::load_elements(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1016_VALUE.p() }),
            )),
            runtime_copy,
            GotoHint::None,
        );
        // TODO(olivf, chrome:1204540) This can still be several times slower than the
        // Babel translation. TF uses fast_get_own_values_or_entries -- should we do sth
        // similar here?
        {
            rt::temp!(t, function_92);
            CodeStubAssembler::for_each_enumerable_own_property(
                this as *mut CodeStubAssembler,
                context,
                source_map,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                PropertiesEnumerationMode::PropertyAdditionOrder,
                {
                    function_92::construct::<GenerateCloneObjectICSlowClosure>(
                        t.p(),
                        GenerateCloneObjectICSlowClosure { this_: this, context, result },
                    );
                    t.live()
                },
                runtime_copy,
            );
        }
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        // This is the fall-back case for the above fastcase, where we allocated an
        // object, but failed to copy the properties in CSA.
        bind!(this, runtime_copy);
        CodeAssembler::call_runtime_function_id_2::<JSObject, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::CopyDataProperties,
            TNode::<Object>::from_t_node_context(context),
            result,
            source,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        // Final fallback is to call into the runtime version.
        bind!(this, call_runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_runtime_function_id_object::<Smi>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::CloneObjectIC_Slow,
                TNode::<Object>::from_t_node_context(context),
                source,
                flags,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCloneObjectICSlowClosure {
    pub this_: *mut AccessorAssembler,
    pub context: TNode<Context>,
    pub result: TNode<JSObject>,
}

impl GenerateCloneObjectICSlowClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>) {
        CodeStubAssembler::create_data_property(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).result,
            TNode::<Object>::from_t_node_name(key),
            function_2::<TNode<Object>>::call(value),
        );
    }
}

impl Call_2 for GenerateCloneObjectICSlowClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>) {
        GenerateCloneObjectICSlowClosure::call(this, key, value)
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_clone_object_ic_baseline(this: *mut Self) {
        let source = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectBaselineDescriptorParameterIndices::Source as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_297_VALUE.p() }),
        );
        let flags = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectBaselineDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_58_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2027_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<Object, Smi, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::CloneObjectIC,
            TNode::<Object>::from_t_node_context(context),
            source,
            flags,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_clone_object_ic(this: *mut Self) {
        let mut source = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Source as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_66_VALUE.p() }),
        );
        let flags = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Flags as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_188_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_825_VALUE.p() }),
        );
        let maybe_vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1260_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            CloneObjectWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_313_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            result_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            if_result_map = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                result_map as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_empty_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_polymorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            try_megamorphic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let mut source_map = TNode::<Map>::new();
        let mut t = CodeStubAssembler::sanitize_receiver_and_load_receiver_map(
            this as *mut CodeStubAssembler,
            TNode::<Object>::from_t_node_js_any(source),
        );
        TupleMapTNodeRef::assign_tuple::<TNode<Map>>(
            &mut tie::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<Map>>(&raw mut source, &raw mut source_map),
            &raw mut t,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                source_map,
            )),
            miss,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(maybe_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1606_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let weak_source_map =
            TNode::<UnionHeapObjectWeakHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_map(source_map),
            ));
        // Decide if monomorphic or polymorphic, then dispatch based on the handler.
        let feedback: TNode<UnionHeapObjectWeakHeapObject>;
        {
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapObject>,
                var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            feedback = Self::try_monomorphic_case(
                this,
                slot,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        maybe_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                weak_source_map,
                if_handler,
                var_handler,
                try_polymorphic,
            );
            bind!(this, try_polymorphic);
            let strong_feedback = CodeStubAssembler::get_heap_object_if_strong_heap_object_reference(
                this as *mut CodeStubAssembler,
                feedback,
                miss,
            );
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"CloneObjectIC_try_polymorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_958_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_weak_fixed_array_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        strong_feedback,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_474_VALUE.p() }),
                )),
                try_megamorphic,
                GotoHint::None,
            );
            Self::handle_polymorphic_case(
                this,
                weak_source_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        strong_feedback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                if_handler,
                var_handler,
                miss,
            );
            bind!(this, try_megamorphic);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"CloneObjectIC_try_megamorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1271_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(strong_feedback),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(CodeStubAssembler::megamorphic_symbol_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1882_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, slow);
            bind!(this, if_handler);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"CloneObjectIC_if_handler".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_353_VALUE.p() }),
                ),
            );
            // When the result of cloning the object is an empty object literal we store
            // a Smi into the feedback.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                )),
                if_empty_object,
                GotoHint::None,
            );
            // Handlers for the CloneObjectIC stub are weak references to the Map of
            // a result object.
            TypedCodeAssemblerVariable::<Map>::assign(
                result_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                        miss,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Map>::value(result_map),
                )),
                miss,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_result_map);
        }
        // Cloning with a concrete result_map.
        bind!(this, if_result_map);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"CloneObjectIC_if_result_map".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1569_VALUE.p() }),
            ),
        );
        // target_is_new
        let object = CodeStubAssembler::fast_clone_js_object_generate_clone_object_ic_closure(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    source,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            source_map,
            TypedCodeAssemblerVariable::<Map>::value(result_map),
            &GenerateCloneObjectICClosure { this_: this },
            true,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, object);
        // Case for when the result is the empty object literal. Can't be shared with
        // the above since we must initialize the in-object properties.
        bind!(this, if_empty_object);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"CloneObjectIC_if_empty_object".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1288_VALUE.p() }),
            ),
        );
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let initial_map =
            CodeStubAssembler::load_object_function_initial_map(this as *mut CodeStubAssembler, native_context);
        let object = CodeAssembler::unchecked_cast_t_node::<JSObject, JSObject>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::allocate_js_object_from_map(
                this as *mut CodeStubAssembler,
                initial_map,
                optional::<TNode<HeapObject>>::new(),
                optional::<TNode<FixedArray>>::new(),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            ),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(object),
        );
        bind!(this, slow);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Smi, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            builtin::CloneObjectIC_Slow,
            TNode::<Object>::from_t_node_context(context),
            source,
            flags,
            slot,
            maybe_vector,
        );
        bind!(this, miss);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"CloneObjectIC_miss".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1629_VALUE.p() }),
                ),
            );
            let map_or_result = cast_2!(
                this,
                CodeAssembler::call_runtime_t_node::<UnionHeapNumberBigInt, Smi, TaggedIndex, HeapObject, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::CloneObjectIC_Miss,
                    TNode::<Object>::from_t_node_context(context),
                    source,
                    flags,
                    slot,
                    maybe_vector
                )
            );
            rt::object!(
                restart = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_map(
                    this as *mut CodeStubAssembler,
                    map_or_result,
                )),
                restart,
                GotoHint::None,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_heap_object(map_or_result),
            );
            bind!(this, restart);
            TypedCodeAssemblerVariable::<Map>::assign(
                result_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    map_or_result,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_result_map);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCloneObjectICClosure {
    pub this_: *mut AccessorAssembler,
}

impl GenerateCloneObjectICClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        map: TNode<Map>,
        properties: TNode<HeapObject>,
        elements: TNode<FixedArray>,
    ) -> TNode<JSObject> {
        CodeAssembler::unchecked_cast_t_node::<JSObject, JSObject>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeStubAssembler::allocate_js_object_from_map(
                (*this).this_ as *mut CodeStubAssembler,
                map,
                optional::<TNode<HeapObject>>::from_v_ref(properties),
                optional::<TNode<FixedArray>>::from_v_ref(elements),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::DontInitializeInObjectProperties,
            ),
        )
    }
}

impl AccessorAssembler {
    pub unsafe fn generate_keyed_has_ic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_522_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1214_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1544_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1125_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1109_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::keyed_load_ic(this, &raw const p, LoadAccessMode::Has);
    }

    pub unsafe fn generate_keyed_has_ic_baseline(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICBaselineDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2005_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICBaselineDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_109_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICBaselineDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_44_VALUE.p() }),
        );
        let vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, TaggedIndex, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            builtin::KeyedHasIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    pub unsafe fn generate_keyed_has_ic_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1632_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_616_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1806_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_217_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            KeyedHasICWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_276_VALUE.p() }),
        );
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(this as *mut CodeStubAssembler));
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(receiver),
            )),
            generic,
            GotoHint::None,
        );
        let receiver_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_map(
                this as *mut CodeStubAssembler,
                receiver_map,
            )),
            generic,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(name),
            )),
            generic,
            GotoHint::None,
        );
        let key = cast_2!(this, name);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_unique_name_no_index(
                this as *mut CodeStubAssembler,
                key,
            )),
            generic,
            GotoHint::None,
        );
        // The stub cache is keyed by (JSReceiver map, unique non-index name).
        let unique_name = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                key,
                rt::EMPTY.as_ptr(),
            ),
        );
        Self::try_probe_stub_cache(
            this,
            Isolate::has_stub_cache(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler)),
            receiver,
            receiver_map,
            unique_name,
            if_handler,
            var_handler,
            miss,
        );
        bind!(this, if_handler);
        {
            let p = LoadICParameters::with_context(
                context,
                receiver,
                TNode::<Object>::from_t_node_name(unique_name),
                slot,
                vector,
                receiver,
                receiver_map,
                optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            );
            rt::object!(lazy_p = LazyLoadICParameters::construct(&raw const p));
            Self::handle_load_ic_handler_case(
                this,
                lazy_p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                miss,
                &raw mut direct_exit,
                ICMode::NonGlobalIC,
                OnNonExistent::ReturnUndefined,
                ElementSupport::OnlyProperties,
                LoadAccessMode::Has,
            );
        }
        bind!(this, miss);
        // Without a feedback vector the miss handler won't fill the cache, so
        // don't pay for the runtime call.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_776_VALUE.p() }),
            )),
            generic,
            GotoHint::None,
        );
        CodeAssembler::tail_call_runtime_t_node_t_node_t_node::<UnionHeapNumberBigInt, Name, TaggedIndex, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::KeyedHasIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            unique_name,
            slot,
            vector,
        );
        bind!(this, generic);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::has_property(
                this as *mut CodeStubAssembler,
                context,
                receiver,
                name,
                HasPropertyLookupMode::HasProperty,
            )),
        );
    }

    pub unsafe fn generate_keyed_has_ic_polymorphic_name(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1885_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_239_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_233_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1724_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            LoadWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_345_VALUE.p() }),
        );
        let p = Self::make_load_ic_parameters(
            this,
            context,
            receiver,
            name,
            slot,
            vector,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        Self::keyed_load_ic_polymorphic_name(this, &raw const p, LoadAccessMode::Has);
    }

    pub unsafe fn branch_if_prototypes_have_no_elements(
        this: *mut Self,
        receiver_map: TNode<Map>,
        definitely_no_elements: *mut CodeAssemblerLabel,
        possibly_elements: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_map = TypedCodeAssemblerVariable::<Map>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_MAP as u8 },
            >(receiver_map, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            loop_body = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_map as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let empty_fixed_array = TNode::<FixedArray>::from_t_node_read_only(
            CodeStubAssembler::empty_fixed_array_constant(this as *mut CodeStubAssembler),
        );
        let empty_slow_element_dictionary = TNode::<NumberDictionary>::from_t_node_read_only(
            CodeStubAssembler::empty_slow_element_dictionary_constant(this as *mut CodeStubAssembler),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_body);
        bind!(this, loop_body);
        {
            let map = TypedCodeAssemblerVariable::<Map>::value(var_map);
            let prototype = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                this as *mut CodeStubAssembler,
                map,
            ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(prototype),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1202_VALUE.p() }),
                )),
                definitely_no_elements,
                GotoHint::None,
            );
            let prototype_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, prototype);
            let prototype_instance_type =
                CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, prototype_map);
            // Pessimistically assume elements if a Proxy, Special API Object,
            // or JSPrimitiveWrapper wrapper is found on the prototype chain. After this
            // instance type check, it's not necessary to check for interceptors or
            // access checks.
            rt::object!(
                if_custom = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_notcustom = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(prototype_instance_type),
                )),
                if_custom,
                if_notcustom,
                BranchHint::None,
            );
            bind!(this, if_custom);
            // For string JSPrimitiveWrapper wrappers we still support the checks as
            // long as they wrap the empty string.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(prototype_instance_type),
                    instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
                )),
                possibly_elements,
                GotoHint::None,
            );
            let prototype_value = CodeStubAssembler::load_js_primitive_wrapper_value(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_primitive_wrapper_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        prototype,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_string(
                    this as *mut CodeStubAssembler,
                    prototype_value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1823_VALUE.p() }),
                )),
                if_notcustom,
                possibly_elements,
                BranchHint::None,
            );
            bind!(this, if_notcustom);
            let prototype_elements = CodeStubAssembler::load_elements(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    prototype,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable::<Map>::assign(var_map, prototype_map);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_fixed_array_base(prototype_elements),
                    TNode::<UnionObject>::from_t_node_fixed_array(empty_fixed_array),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1801_VALUE.p() }),
                )),
                loop_body,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_fixed_array_base(prototype_elements),
                    TNode::<UnionObject>::from_t_node_number_dictionary(empty_slow_element_dictionary),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1976_VALUE.p() }),
                )),
                loop_body,
                possibly_elements,
                BranchHint::None,
            );
        }
    }
}
