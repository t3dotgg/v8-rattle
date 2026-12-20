// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/fuzzing/random-module-generation.cc, src/wasm/fuzzing/random-module-generation.h

use crate::lib::__algorithm::copy_n::__Cr_copy_n_T_usize_T_85_fb7cf;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_31f13, reverse_iterator};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_GeneratorRecursionScope_0,
    optional_pair_ModuleTypeIndex_u32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_357b, __tree_const_iterator_u32_9018,
    __tree_node___value_type_u8_u8_void_ptr,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair,
};
use crate::lib::__vector::vector::{
    vector_ExportData, vector_JsType, vector_ModuleTypeIndex, vector_ValueType, vector_WasmFunctionBuilder_ptr,
    vector_WasmInitExpr, vector_i32, vector_string, vector_vector_ValueType,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_u8_u8};
use crate::lib::set::set_u32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_vector_ValueType_vector_u8;
use crate::opaque::SharedFlagTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::base_Reversed_T_104_58065;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::small_vector::{SmallVector_ValueType_32, base_kInlineSize_ac348};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    VectorOf_265, base_VectorOf_T_256_28c37, base_VectorOf_T_256_5c07f, base_VectorOf_T_256_83507,
    base_VectorOf_T_256_c0fd9, base_VectorOf_T_usize_249_128b5, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473,
    base_Vector_d161b,
};
use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType_1, FixedSizeSignature_ValueType_1_3, Signature,
    SignatureBuilder_FunctionSig_ValueType, internal_FixedSizeSignature_bf14f,
};
use crate::src::common::globals::{kMaxUInt32, kSimd128Size};
use crate::src::copies::base::logging::{CmpEQImpl_46fe, CmpEQImpl_usize_i32, CmpGEImpl_i32_i32};
use crate::src::copies::lib::__algorithm::all_of::{
    __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_86c37,
    __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_8a29c,
    __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_d7e9c,
};
use crate::src::copies::lib::tuple::{get_0_vector_ValueType_vector_u8, get_1_vector_ValueType_vector_u8};
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::struct_types::{
    ArrayType, StructType, StructTypeBase, StructTypeBase_BuilderImpl_StructType_ValueType_Zone, kComputeOffsets,
};
use crate::src::wasm::value_type::{
    GenericKind, HeapType, ModuleTypeIndex, Nullability, RefTypeKind, TypeIndex, ValueKind, ValueType, ValueTypeBase,
    generic_kind, kAnySubtype, kBottom, kExact, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kNoSuperType, kNoType,
    kNonNullable, kNullable, kRef, kRefNull, kS128, kTop, kVoid, kWasmAnyRef, kWasmArrayRef, kWasmEqRef, kWasmExnRef,
    kWasmExternRef, kWasmExternRef_, kWasmF32, kWasmF64, kWasmFuncRef, kWasmFuncRef_, kWasmI16, kWasmI31Ref, kWasmI32,
    kWasmI64, kWasmI8, kWasmNullExternRef, kWasmNullFuncRef, kWasmNullRef, kWasmS128, kWasmStructRef, kWasmTop,
    kWasmVoid, ref_type_kind,
};
use crate::src::wasm::wasm_constants::{
    CatchKind, kAnyRefCode, kArrayRefCode, kAtomicAcqRel, kAtomicSeqCst, kCatch, kCatchAllRef, kCatchRef, kEqRefCode,
    kI31RefCode, kLastCatchKind, kNoneCode, kStructRefCode,
};
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};
use crate::src::wasm::wasm_init_expr::{WasmInitExpr, WasmInitExpr_Operator};
use crate::src::wasm::wasm_limits::kV8MaxWasmMemory64Pages;
use crate::src::wasm::wasm_module::{AddressType, TypeDefinition, address_type};
use crate::src::wasm::wasm_module_builder::{
    WasmFunctionBuilder, WasmModuleBuilder, WasmModuleBuilder_ImportEncoding, WasmModuleBuilder_WasmElemSegment,
    WasmModuleBuilder_WasmElemSegment_Entry, ZoneBuffer, wasm_module_builder_import_encoding,
};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kAtomicPrefix, kExprAnyConvertExtern, kExprArrayAtomicCompareExchange,
    kExprArrayAtomicExchange, kExprArrayAtomicGet, kExprArrayAtomicGetS, kExprArrayAtomicGetU, kExprArrayAtomicSet,
    kExprArrayCopy, kExprArrayFill, kExprArrayGet, kExprArrayGetS, kExprArrayGetU, kExprArrayInitData,
    kExprArrayInitElem, kExprArrayLen, kExprArrayNew, kExprArrayNewData, kExprArrayNewDefault, kExprArrayNewElem,
    kExprArrayNewFixed, kExprArraySet, kExprBlock, kExprBr, kExprBrIf, kExprBrOnCast, kExprBrOnCastDescEq,
    kExprBrOnCastDescEqFail, kExprBrOnCastFail, kExprBrOnNonNull, kExprBrOnNull, kExprBrTable, kExprCallFunction,
    kExprCallIndirect, kExprCallRef, kExprCatch, kExprCatchAll, kExprDelegate, kExprDrop, kExprElse, kExprEnd,
    kExprExternConvertAny, kExprF32ConvertF64, kExprF32LoadMem, kExprF32SConvertI32, kExprF32SConvertI64,
    kExprF32StoreMem, kExprF64ConvertF32, kExprF64LoadMem, kExprF64SConvertI32, kExprF64SConvertI64, kExprF64StoreMem,
    kExprGlobalGet, kExprGlobalSet, kExprI31GetS, kExprI31GetU, kExprI32AtomicAdd, kExprI32AtomicAdd16U,
    kExprI32AtomicAdd8U, kExprI32AtomicAnd, kExprI32AtomicAnd16U, kExprI32AtomicAnd8U, kExprI32AtomicCompareExchange,
    kExprI32AtomicCompareExchange16U, kExprI32AtomicCompareExchange8U, kExprI32AtomicExchange,
    kExprI32AtomicExchange16U, kExprI32AtomicExchange8U, kExprI32AtomicLoad, kExprI32AtomicLoad16U,
    kExprI32AtomicLoad8U, kExprI32AtomicOr, kExprI32AtomicOr16U, kExprI32AtomicOr8U, kExprI32AtomicStore,
    kExprI32AtomicStore16U, kExprI32AtomicStore8U, kExprI32AtomicSub, kExprI32AtomicSub16U, kExprI32AtomicSub8U,
    kExprI32AtomicXor, kExprI32AtomicXor16U, kExprI32AtomicXor8U, kExprI32ConvertI64, kExprI32LoadMem,
    kExprI32LoadMem16S, kExprI32LoadMem16U, kExprI32LoadMem8S, kExprI32LoadMem8U, kExprI32RemS, kExprI32SConvertF32,
    kExprI32SConvertF64, kExprI32StoreMem, kExprI32StoreMem16, kExprI32StoreMem8, kExprI32Sub, kExprI32Xor,
    kExprI32x4ExtractLane, kExprI64AtomicAdd, kExprI64AtomicAdd16U, kExprI64AtomicAdd32U, kExprI64AtomicAdd8U,
    kExprI64AtomicAnd, kExprI64AtomicAnd16U, kExprI64AtomicAnd32U, kExprI64AtomicAnd8U, kExprI64AtomicCompareExchange,
    kExprI64AtomicCompareExchange16U, kExprI64AtomicCompareExchange32U, kExprI64AtomicCompareExchange8U,
    kExprI64AtomicExchange, kExprI64AtomicExchange16U, kExprI64AtomicExchange32U, kExprI64AtomicExchange8U,
    kExprI64AtomicLoad, kExprI64AtomicLoad16U, kExprI64AtomicLoad32U, kExprI64AtomicLoad8U, kExprI64AtomicOr,
    kExprI64AtomicOr16U, kExprI64AtomicOr32U, kExprI64AtomicOr8U, kExprI64AtomicStore, kExprI64AtomicStore16U,
    kExprI64AtomicStore32U, kExprI64AtomicStore8U, kExprI64AtomicSub, kExprI64AtomicSub16U, kExprI64AtomicSub32U,
    kExprI64AtomicSub8U, kExprI64AtomicXor, kExprI64AtomicXor16U, kExprI64AtomicXor32U, kExprI64AtomicXor8U,
    kExprI64LoadMem, kExprI64LoadMem16S, kExprI64LoadMem16U, kExprI64LoadMem32S, kExprI64LoadMem32U, kExprI64LoadMem8S,
    kExprI64LoadMem8U, kExprI64SConvertF32, kExprI64SConvertF64, kExprI64SConvertI32, kExprI64StoreMem,
    kExprI64StoreMem16, kExprI64StoreMem32, kExprI64StoreMem8, kExprI64UConvertI32, kExprI8x16Shuffle, kExprI8x16Splat,
    kExprIf, kExprLocalGet, kExprLocalSet, kExprLocalTee, kExprLoop, kExprMemoryGrow, kExprMemorySize, kExprNop,
    kExprRefAsNonNull, kExprRefCast, kExprRefCastDescEq, kExprRefCastDescEqNull, kExprRefCastNull, kExprRefEq,
    kExprRefFunc, kExprRefGetDesc, kExprRefI31, kExprRefIsNull, kExprRefNull, kExprRethrow, kExprReturn,
    kExprReturnCall, kExprReturnCallIndirect, kExprReturnCallRef, kExprS128Const, kExprS128Load16Splat,
    kExprS128Load16x4S, kExprS128Load16x4U, kExprS128Load32Splat, kExprS128Load32Zero, kExprS128Load32x2S,
    kExprS128Load32x2U, kExprS128Load64Splat, kExprS128Load64Zero, kExprS128Load8Splat, kExprS128Load8x8S,
    kExprS128Load8x8U, kExprS128LoadMem, kExprS128StoreMem, kExprS128Xor, kExprSelect, kExprSelectWithType,
    kExprStructAtomicCompareExchange, kExprStructAtomicExchange, kExprStructAtomicGet, kExprStructAtomicGetS,
    kExprStructAtomicGetU, kExprStructAtomicSet, kExprStructGet, kExprStructGetS, kExprStructGetU, kExprStructNew,
    kExprStructNewDefault, kExprStructNewDefaultDesc, kExprStructNewDesc, kExprStructSet, kExprTableCopy,
    kExprTableFill, kExprTableGet, kExprTableGrow, kExprTableSet, kExprTableSize, kExprThrow, kExprTry, kExprTryTable,
};
use crate::src::wasm::wasm_subtyping::ToTopType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_pair_ModuleTypeIndex_u32};
use crate::third_party::libc__::src::src::string::to_string_i32;

// This whole compilation unit should only be included in non-official builds to
// reduce binary size (it's a testing-only implementation which lives in src/ so
// that the GenerateRandomWasmModule runtime function can use it).  We normally
// disable V8_WASM_RANDOM_FUZZERS in official builds.

pub const kMaxArrays: i32 = 3;

pub const kMaxStructs: i32 = 4;

pub const kMaxStructFields: i32 = 4;

pub const kMaxGlobals: i32 = 64;

pub const kMaxLocals: u32 = 32;

pub const kMaxParameters: i32 = 15;

pub const kMaxReturns: i32 = 15;

pub const kMaxExceptions: i32 = 4;

pub const kMaxTables: i32 = 4;

pub const kMaxMemories: i32 = 4;

pub const kMaxArraySize: i32 = 20;

pub const kMaxPassiveDataSegments: i32 = 2;

pub const kMaxRecursionDepth: u32 = 64;

pub const kMaxCatchCases: i32 = 6;

pub unsafe fn MaxTableSize() -> i32 { ((*v8_flags.p()).wasm_max_table_size.value() as i32).min(32) }

pub unsafe fn MaxNumOfFunctions() -> i32 { (*v8_flags.p()).max_wasm_functions.value().min(4) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringImports {
    pub cast: u32,
    pub test: u32,
    pub fromCharCode: u32,
    pub fromCodePoint: u32,
    pub charCodeAt: u32,
    pub codePointAt: u32,
    pub length: u32,
    pub concat: u32,
    pub substring: u32,
    pub equals: u32,
    pub compare: u32,
    pub fromCharCodeArray: u32,
    pub intoCharCodeArray: u32,
    pub measureStringAsUTF8: u32,
    pub encodeStringIntoUTF8Array: u32,
    pub encodeStringToUTF8Array: u32,
    pub decodeStringFromUTF8Array: u32,
    /// These aren't imports, but closely related, so store them here as well:
    pub array_i16: ModuleTypeIndex,
    pub array_i8: ModuleTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataRange {
    /// data_ is used for general random values for fuzzing.
    pub data_: base_Vector_d161b<u8>,
    /// The RNG is used for generating random values (i32.consts etc.) for which
    /// the quality of the input is less important.
    pub rng_: RandomNumberGenerator,
}

impl DataRange {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: base_Vector_d161b<u8>, seed: isize) {
        (*this).data_ = data;
        RandomNumberGenerator::ctor_isize(&raw mut (*this).rng_, if seed == -1 { Self::get_isize(this) } else { seed });
    }

    /// To generate wasm simd opcodes that can be merged into 256-bit in revec
    /// phase.
    #[inline]
    pub unsafe fn clone(ret: *mut Self, this: *const Self) {
        Self::ctor(ret, (*this).data_, RandomNumberGenerator::initial_seed(&raw const (*this).rng_));
    }

    /// Don't accidentally pass DataRange by value. This will reuse bytes and might
    /// lead to OOM because the end might not be reached.
    /// Define move constructor and move assignment, disallow copy constructor and
    /// copy assignment (below).
    #[inline]
    pub unsafe fn new(other: *mut Self) -> Self {
        let this = Self { data_: (*other).data_, rng_: (*other).rng_ };
        (*other).data_ = base_Vector_d161b::<u8>::new();
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).data_.size() }

    #[inline]
    pub unsafe fn split(ret: *mut Self, this: *mut Self) {
        // As we might split many times, only use 2 bytes if the data size is large.
        let random_choice = if (*this).data_.size() > u8::MAX as usize {
            Self::get_u16(this) as i32
        } else {
            Self::get_u8(this) as i32
        } as u16;
        let num_bytes = rt::rem(random_choice as usize, (*this).data_.size().max(1)) as u16;
        let new_seed = RandomNumberGenerator::initial_seed(&raw const (*this).rng_)
            ^ RandomNumberGenerator::NextInt64(&raw mut (*this).rng_);
        Self::ctor(ret, (*this).data_.SubVector(0, num_bytes as usize), new_seed);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).data_, num_bytes as usize);
    }

    #[inline]
    pub unsafe fn getPseudoRandom_f64_8(this: *mut Self) -> f64 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: f64 = 0.0;
        RandomNumberGenerator::NextBytes(&raw mut (*this).rng_, &raw mut result as *mut rt::c_void, 8);
        result
    }

    #[inline]
    pub unsafe fn getPseudoRandom_f32_4(this: *mut Self) -> f32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: f32 = 0.0;
        RandomNumberGenerator::NextBytes(&raw mut (*this).rng_, &raw mut result as *mut rt::c_void, 4);
        result
    }

    #[inline]
    pub unsafe fn local_getPseudoRandom_154_2f9b3<const MAX_BYTES: usize>(this: *mut Self) -> i32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        match MAX_BYTES {
            1 => Self::getPseudoRandom_u8_1(this) as i8 as i32,
            2 => Self::getPseudoRandom_u16_2(this) as i16 as i32,
            4 => Self::local_getPseudoRandom_154_0eff5::<4>(this) as i32,
            _ => Self::local_getPseudoRandom_154_0eff5::<MAX_BYTES>(this) as i32,
        }
    }

    #[inline]
    pub unsafe fn local_getPseudoRandom_154_d7f21<const MAX_BYTES: usize>(this: *mut Self) -> isize {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        match MAX_BYTES {
            1 => Self::getPseudoRandom_u8_1(this) as i8 as isize,
            2 => Self::getPseudoRandom_u16_2(this) as i16 as isize,
            4 => Self::local_getPseudoRandom_154_0eff5::<4>(this) as i32 as isize,
            _ => Self::local_getPseudoRandom_154_e177d::<MAX_BYTES>(this) as isize,
        }
    }

    #[inline]
    pub unsafe fn local_getPseudoRandom_154_0eff5<const MAX_BYTES: usize>(this: *mut Self) -> u32 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u32 = 0;
        RandomNumberGenerator::NextBytes(&raw mut (*this).rng_, &raw mut result as *mut rt::c_void, MAX_BYTES);
        result
    }

    #[inline]
    pub unsafe fn local_getPseudoRandom_154_e177d<const MAX_BYTES: usize>(this: *mut Self) -> usize {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: usize = 0;
        RandomNumberGenerator::NextBytes(&raw mut (*this).rng_, &raw mut result as *mut rt::c_void, MAX_BYTES);
        result
    }

    #[inline]
    pub unsafe fn getPseudoRandom_u8_1(this: *mut Self) -> u8 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u8 = 0;
        RandomNumberGenerator::NextBytes(&raw mut (*this).rng_, &raw mut result as *mut rt::c_void, 1);
        result
    }

    #[inline]
    pub unsafe fn getPseudoRandom_u16_2(this: *mut Self) -> u16 {
        // Special handling for signed integers: Calling getPseudoRandom<int32_t, 1>
        // () should be equal to getPseudoRandom<int8_t>(). (The NextBytes() below
        // does not achieve that due to depending on endianness and either never
        // generating negative values or filling in the highest significant bits
        // which would be unexpected).
        let mut result: u16 = 0;
        RandomNumberGenerator::NextBytes(&raw mut (*this).rng_, &raw mut result as *mut rt::c_void, 2);
        result
    }

    #[inline]
    pub unsafe fn get_isize(this: *mut Self) -> isize {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<isize>().min((*this).data_.size());
        let mut result: isize = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data_.begin() as *const rt::c_void, num_bytes);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).data_, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u8(this: *mut Self) -> u8 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u8>().min((*this).data_.size());
        let mut result: u8 = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data_.begin() as *const rt::c_void, num_bytes);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).data_, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u32(this: *mut Self) -> u32 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u32>().min((*this).data_.size());
        let mut result: u32 = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data_.begin() as *const rt::c_void, num_bytes);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).data_, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_usize(this: *mut Self) -> usize {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<usize>().min((*this).data_.size());
        let mut result: usize = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data_.begin() as *const rt::c_void, num_bytes);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).data_, num_bytes);
        result
    }

    #[inline]
    pub unsafe fn get_u16(this: *mut Self) -> u16 {
        // Bool needs special handling (see template specialization below).
        // We want to support the case where we have less than sizeof(T) bytes
        // remaining in the slice. We'll just use what we have, so we get a bit of
        // randomness when there are still some bytes left. If size == 0, get<T>()
        // returns the type's value-initialized value.
        let num_bytes: usize = size_of::<u16>().min((*this).data_.size());
        let mut result: u16 = 0;
        rt::memcpy(&raw mut result as *mut rt::c_void, (*this).data_.begin() as *const rt::c_void, num_bytes);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).data_, num_bytes);
        result
    }

    /// Explicit specialization must be defined outside of class body.
    pub unsafe fn get_bool(this: *mut Self) -> bool {
        // The general implementation above is not instantiable for bool, as that
        // would cause undefinied behaviour when memcpy'ing random bytes to the
        // bool. This can result in different observable side effects when invoking
        // get<bool> between debug and release version, which eventually makes the
        // code output different as well as raising various unrecoverable errors on
        // runtime.
        // Hence we specialize get<bool> to consume a full byte and use the least
        // significant bit only (0 == false, 1 == true).
        Self::get_u8(this) as i32 % 2 != 0
    }
}

pub type IncludeNumericTypes = u32;
pub const kIncludeNumericTypes: IncludeNumericTypes = true as u32;
pub const kExcludeNumericTypes: IncludeNumericTypes = false as u32;

pub type IncludePackedTypes = u32;
pub const kIncludePackedTypes: IncludePackedTypes = true as u32;
pub const kExcludePackedTypes: IncludePackedTypes = false as u32;

pub type IncludeAllGenerics = u32;
pub const kIncludeAllGenerics: IncludeAllGenerics = true as u32;
pub const kExcludeSomeGenerics: IncludeAllGenerics = false as u32;

pub type IncludeS128 = u32;
pub const kIncludeS128: IncludeS128 = true as u32;
pub const kExcludeS128: IncludeS128 = false as u32;

/// Chooses one `ValueType` randomly based on `options` and the enums specified
/// above.
pub unsafe fn GetValueTypeHelper(
    options: WasmModuleGenerationOptions,
    data: *mut DataRange,
    num_nullable_types: u32,
    num_non_nullable_types: u32,
    include_numeric_types: IncludeNumericTypes,
    include_packed_types: IncludePackedTypes,
    include_all_generics: IncludeAllGenerics,
    include_s128: IncludeS128,
) -> ValueType {
    // Create and fill a vector of potential types to choose from.
    rt::local!(types, SmallVector_ValueType_32);
    SmallVector_ValueType_32::ctor::<{ base_kInlineSize_ac348 }>(types);
    let _types = rt::guard(types);
    // Numeric non-wasmGC types.
    if include_numeric_types != 0 {
        // Many "general-purpose" instructions return i32, so give that a higher
        // probability (such as 3x).
        SmallVector_ValueType_32::insert_ValueType_ptr(
            types,
            SmallVector_ValueType_32::end(types),
            initializer_list::<ValueType> {
                __begin_: &[
                    kWasmI32.to_ValueType(),
                    kWasmI32.to_ValueType(),
                    kWasmI32.to_ValueType(),
                    kWasmI64.to_ValueType(),
                    kWasmF32.to_ValueType(),
                    kWasmF64.to_ValueType(),
                ] as *const [ValueType; 6] as *const ValueType,
                __size_: 6,
            },
        );
        // SIMD type.
        if options.generate_simd() && include_s128 != 0 {
            SmallVector_ValueType_32::push_back(types, kWasmS128.to_ValueType());
        }
    }
    // The MVP types: apart from numeric types, contains only the non-nullable
    // funcRef. We don't add externRef, because for externRef globals we generate
    // initialiser expressions where we need wasmGC types. Also, externRef is not
    // really useful for the MVP fuzzer, as there is nothing that we could
    // generate.
    SmallVector_ValueType_32::push_back(types, kWasmFuncRef.base.to_ValueType());
    // WasmGC types (including user-defined types).
    // Decide if the return type will be nullable or not.
    let nullable: bool = if options.generate_wasm_gc() { DataRange::get_bool(data) } else { false };
    if options.generate_wasm_gc() {
        SmallVector_ValueType_32::push_back(types, kWasmI31Ref.base.to_ValueType());
        if include_numeric_types != 0 && include_packed_types != 0 {
            SmallVector_ValueType_32::insert_ValueType_ptr(
                types,
                SmallVector_ValueType_32::end(types),
                initializer_list::<ValueType> {
                    __begin_: &[kWasmI8.to_ValueType(), kWasmI16.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
            );
        }
        if nullable {
            SmallVector_ValueType_32::insert_ValueType_ptr(
                types,
                SmallVector_ValueType_32::end(types),
                initializer_list::<ValueType> {
                    __begin_: &[
                        kWasmNullRef.base.to_ValueType(),
                        kWasmNullExternRef.base.to_ValueType(),
                        kWasmNullFuncRef.base.to_ValueType(),
                    ] as *const [ValueType; 3] as *const ValueType,
                    __size_: 3,
                },
            );
        }
        if nullable || include_all_generics != 0 {
            SmallVector_ValueType_32::insert_ValueType_ptr(
                types,
                SmallVector_ValueType_32::end(types),
                initializer_list::<ValueType> {
                    __begin_: &[
                        kWasmStructRef.base.to_ValueType(),
                        kWasmArrayRef.base.to_ValueType(),
                        kWasmAnyRef.base.to_ValueType(),
                        kWasmEqRef.base.to_ValueType(),
                        kWasmExternRef.base.to_ValueType(),
                    ] as *const [ValueType; 5] as *const ValueType,
                    __size_: 5,
                },
            );
        }
    }
    // The last index of user-defined types allowed is different based on the
    // nullability of the output. User-defined types are function signatures or
    // structs and arrays (in case of wasmGC).
    let num_user_defined_types: u32 = if nullable { num_nullable_types } else { num_non_nullable_types };
    // Conceptually, user-defined types are added to the end of the list. Pick a
    // random one among them.
    let chosen_id = rt::rem(
        DataRange::get_u8(data) as usize,
        SmallVector_ValueType_32::size(types).wrapping_add(num_user_defined_types as usize),
    ) as u32;
    let nullability: Nullability = if nullable { kNullable } else { kNonNullable };
    if chosen_id as usize >= SmallVector_ValueType_32::size(types) {
        // Return user-defined type.
        // unknown
        return ValueType::RefMaybeNull_ModuleTypeIndex(
            ModuleTypeIndex {
                base: TypeIndex { index: chosen_id.wrapping_sub(SmallVector_ValueType_32::size(types) as u32) },
            },
            nullability,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kOther,
        );
    }
    // If returning a reference type, fix its nullability according to {nullable}.
    if (*SmallVector_ValueType_32::op_index(types, chosen_id as usize)).base.is_ref() {
        return ValueType::RefMaybeNull(
            (*SmallVector_ValueType_32::op_index(types, chosen_id as usize)).heap_type(),
            nullability,
        );
    }
    // Otherwise, just return the picked type.
    *SmallVector_ValueType_32::op_index(types, chosen_id as usize)
}

pub unsafe fn GetValueType(options: WasmModuleGenerationOptions, data: *mut DataRange, num_types: u32) -> ValueType {
    GetValueTypeHelper(
        options,
        data,
        num_types,
        num_types,
        kIncludeNumericTypes,
        kExcludePackedTypes,
        kIncludeAllGenerics,
        kIncludeS128,
    )
}

pub unsafe fn GeneratePassiveDataSegment(range: *mut DataRange, builder: *mut WasmModuleBuilder) {
    let length = DataRange::get_u8(range) as i32 % 65;
    let mut data =
        ZoneVector::<u8>::internal_new_usize_Zone_ptr_4a40c(length as usize, WasmModuleBuilder::zone(builder));
    for i in 0..length {
        *ZoneVector::<u8>::op_index(&raw mut data, i as usize) = DataRange::getPseudoRandom_u8_1(range);
    }
    WasmModuleBuilder::AddPassiveDataSegment(
        builder,
        ZoneVector::<u8>::data(&raw mut data),
        ZoneVector::<u8>::size(&raw const data) as u32,
    );
}

pub unsafe fn GenerateRefTypeElementSegment(
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    element_type: ValueType,
) -> u32 {
    rt::local!(segment, WasmModuleBuilder_WasmElemSegment);
    WasmModuleBuilder_WasmElemSegment::ctor_Zone_ptr_ValueType_bool_WasmInitExpr(
        segment,
        WasmModuleBuilder::zone(builder),
        element_type,
        false,
        WasmInitExpr::RefNullConst(element_type.heap_type()),
    );
    let element_count = (DataRange::get_u8(range) as i32 % 11) as usize;
    for _ in 0..element_count {
        ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::emplace_back_Kind_ref(
            &raw mut (*segment).entries,
            &mut WasmModuleBuilder_WasmElemSegment_Entry::kRefNullEntry,
            &mut element_type.ref_index().base.index,
        );
    }
    {
        rt::local!(t_1, WasmModuleBuilder_WasmElemSegment);
        WasmModuleBuilder_WasmElemSegment::ctor(t_1, segment);
        WasmModuleBuilder::AddElementSegment(builder, t_1)
    }
}

pub unsafe fn GenerateTypes(
    ret: *mut vector_ValueType,
    options: WasmModuleGenerationOptions,
    data: *mut DataRange,
    num_ref_types: u32,
) {
    *ret = vector_ValueType::new();
    let _types = rt::guard(ret);
    let num_params = DataRange::get_u8(data) as i32 % (kMaxParameters + 1);
    vector_ValueType::__Cr_reserve_usize_4df19(ret, num_params as usize);
    for _ in 0..num_params {
        vector_ValueType::__Cr_push_back_T_780bf(ret, GetValueType(options, data, num_ref_types));
    }
    core::mem::forget(_types);
}

pub unsafe fn CreateSignature(
    zone: *mut Zone,
    param_types: base_Vector_d161b<ValueType>,
    return_types: base_Vector_d161b<ValueType>,
) -> *mut Signature<ValueType> {
    let mut builder = SignatureBuilder_FunctionSig_ValueType::new(zone, return_types.size(), param_types.size());
    for type_ in rt::each(param_types.begin(), param_types.end()) {
        SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, *type_);
    }
    for type_ in rt::each(return_types.begin(), return_types.end()) {
        SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, *type_);
    }
    SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder)
}

/// Updates generated ValueTypes to have the right RefTypeKind (which isn't
/// known when the types are generated).
/// See ModuleDecoderImpl::FinalizeRecgroup for the production code equivalent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesFixer {
    pub kinds_: vector_JsType,
}

impl rt::Destroy for TypesFixer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypesFixer) { TypesFixer::dtor(this) }
}

impl TypesFixer {
    #[inline]
    pub unsafe fn new() -> Self { Self { kinds_: vector_JsType::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_JsType::__Cr_dtor_6810b(&raw mut (*this).kinds_); }

    #[inline]
    pub unsafe fn Init(this: *mut Self, builder: *mut WasmModuleBuilder) {
        let num_types = WasmModuleBuilder::NumTypes(builder) as u32;
        vector_JsType::__Cr_resize_usize_cfbe3(&raw mut (*this).kinds_, num_types as usize);
        const { assert!(ref_type_kind::kArray == TypeDefinition::kArray as RefTypeKind) };
        const { assert!(ref_type_kind::kStruct == TypeDefinition::kStruct as RefTypeKind) };
        const { assert!(ref_type_kind::kFunction == TypeDefinition::kFunction as RefTypeKind) };
        const { assert!(ref_type_kind::kCont == TypeDefinition::kCont as RefTypeKind) };
        for i in 0..num_types {
            *vector_JsType::op_index(&raw mut (*this).kinds_, i as usize) =
                (*WasmModuleBuilder::GetType_Unsafe(builder, ModuleTypeIndex { base: TypeIndex { index: i } })).kind
                    as RefTypeKind;
        }
    }

    #[inline]
    pub unsafe fn FixupValueType(this: *const Self, type_: *mut ValueType) {
        if !(*type_).base.has_index() {
            return;
        }
        if (*type_).base.ref_type_kind() != ref_type_kind::kOther {
            return;
        }
        ValueTypeBase::Populate(
            type_ as *mut ValueTypeBase,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            *vector_JsType::op_index_const(&raw const (*this).kinds_, (*type_).ref_index().base.index as usize),
        );
    }

    #[inline]
    pub unsafe fn FixupTypedef(this: *const Self, type_: *mut TypeDefinition) {
        match (*type_).kind {
            TypeDefinition::kFunction => {
                let all = Signature::<ValueType>::all((*type_).function_sig);
                let storage = all.begin() as *mut ValueType;
                let count = all.size();
                for i in 0..count {
                    Self::FixupValueType(this, storage.add(i));
                }
            }
            TypeDefinition::kStruct => {
                let count = StructTypeBase::field_count(*(*type_).struct_type() as *const StructTypeBase) as usize;
                let storage = StructType::fields(*(*type_).struct_type()).base_begin_const_9c209() as *mut ValueType;
                for i in 0..count {
                    Self::FixupValueType(this, storage.add(i));
                }
            }
            TypeDefinition::kArray => {
                Self::FixupValueType(
                    this,
                    ArrayType::element_type_writable_ptr(*(*type_).array_type() as *mut ArrayType),
                );
            }
            TypeDefinition::kCont => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            _ => {}
        }
    }
}

/// GeneratorAlternativesPerOption allows to statically precompute the generator
/// arrays for different {WasmModuleGenerationOptions}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorAlternativesPerOption<
    const kNumMVP: usize,
    const kAdditionalSimd: usize,
    const kAdditionalWasmGC: usize,
    const N: usize = 122,
    const M: usize = 111,
    const K: usize = 112,
> {
    pub mvp_: __Cr_array_b7f31<rt::MemberFn, kNumMVP>,
    pub simd_: __Cr_array_b7f31<rt::MemberFn, N>,
    pub wasmgc_: __Cr_array_b7f31<rt::MemberFn, M>,
    pub all_: __Cr_array_b7f31<rt::MemberFn, K>,
}

pub type GeneratorAlternativesPerOption_108_14_32 = GeneratorAlternativesPerOption<108, 14, 32, 122, 140, 154>;

pub type GeneratorAlternativesPerOption_42_1_2 = GeneratorAlternativesPerOption<42, 1, 2, 43, 44, 45>;

pub type GeneratorAlternativesPerOption_43_5_8 = GeneratorAlternativesPerOption<43, 5, 8, 48, 51, 56>;

pub type GeneratorAlternativesPerOption_94_1_17 = GeneratorAlternativesPerOption<94, 1, 17, 95>;

impl<
    const kNumMVP: usize,
    const kAdditionalSimd: usize,
    const kAdditionalWasmGC: usize,
    const N: usize,
    const M: usize,
    const K: usize,
> GeneratorAlternativesPerOption<kNumMVP, kAdditionalSimd, kAdditionalWasmGC, N, M, K>
{
    #[inline]
    pub unsafe fn GetAlternatives(
        this: *const Self,
        options: WasmModuleGenerationOptions,
    ) -> base_Vector_d161b<rt::MemberFn> {
        match options.base.ToIntegral() {
            // 0
            0 => return base_VectorOf_T_256_83507::<kNumMVP>(&raw const (*this).mvp_),
            // 1
            1 => return base_VectorOf_T_256_83507::<N>(&raw const (*this).simd_),
            // 2
            2 => return base_VectorOf_T_256_83507::<M>(&raw const (*this).wasmgc_),
            // 3
            3 => return base_VectorOf_T_256_83507::<K>(&raw const (*this).all_),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen {
    pub options_: WasmModuleGenerationOptions,
    pub builder_: *mut WasmFunctionBuilder,
    pub blocks_: vector_vector_ValueType,
    pub functions_: *const vector_ModuleTypeIndex,
    pub function_types_: vector_ModuleTypeIndex,
    pub locals_: vector_ValueType,
    pub globals_: vector_ValueType,
    /// indexes into {globals_}.
    pub mutable_globals_: vector_JsType,
    pub recursion_depth: u32,
    pub catch_blocks_: vector_i32,
    pub structs_: *const vector_ModuleTypeIndex,
    pub arrays_: *const vector_ModuleTypeIndex,
    pub string_imports_: *const StringImports,
    pub module_imports_: *mut vector_ExportData,
    pub types_fixer_: *const TypesFixer,
    pub locals_initialized_: bool,
}

impl rt::Destroy for BodyGen {
    #[inline(always)]
    unsafe fn destroy(this: *mut BodyGen) { BodyGen::dtor(this) }
}

impl BodyGen {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).options_ = (*p1).options_;
        (*this).builder_ = (*p1).builder_;
        vector_vector_ValueType::__Cr_ctor_T_1e377(&raw mut (*this).blocks_, &raw const (*p1).blocks_);
        (*this).functions_ = (*p1).functions_;
        vector_ModuleTypeIndex::__Cr_ctor_T_b7b0f(&raw mut (*this).function_types_, &raw const (*p1).function_types_);
        vector_ValueType::__Cr_ctor_T_b7b0f(&raw mut (*this).locals_, &raw const (*p1).locals_);
        vector_ValueType::__Cr_ctor_T_b7b0f(&raw mut (*this).globals_, &raw const (*p1).globals_);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).mutable_globals_, &raw const (*p1).mutable_globals_);
        (*this).recursion_depth = (*p1).recursion_depth;
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).catch_blocks_, &raw const (*p1).catch_blocks_);
        (*this).structs_ = (*p1).structs_;
        (*this).arrays_ = (*p1).arrays_;
        (*this).string_imports_ = (*p1).string_imports_;
        (*this).module_imports_ = (*p1).module_imports_;
        (*this).types_fixer_ = (*p1).types_fixer_;
        (*this).locals_initialized_ = (*p1).locals_initialized_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).catch_blocks_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).mutable_globals_);
        vector_ValueType::__Cr_dtor_6810b(&raw mut (*this).globals_);
        vector_ValueType::__Cr_dtor_6810b(&raw mut (*this).locals_);
        vector_ModuleTypeIndex::__Cr_dtor_6810b(&raw mut (*this).function_types_);
        vector_vector_ValueType::__Cr_dtor_ac359(&raw mut (*this).blocks_);
    }

    #[inline]
    pub unsafe fn op_139_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 139);
    }

    #[inline]
    pub unsafe fn op_146_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 146);
    }

    #[inline]
    pub unsafe fn op_141_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 141);
    }

    #[inline]
    pub unsafe fn op_182_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 182);
    }

    #[inline]
    pub unsafe fn op_152_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 152);
    }

    #[inline]
    pub unsafe fn op_149_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 149);
    }

    #[inline]
    pub unsafe fn op_91_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 91);
    }

    #[inline]
    pub unsafe fn op_142_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 142);
    }

    #[inline]
    pub unsafe fn op_96_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 96);
    }

    #[inline]
    pub unsafe fn op_93_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 93);
    }

    #[inline]
    pub unsafe fn op_151_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 151);
    }

    #[inline]
    pub unsafe fn op_150_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 150);
    }

    #[inline]
    pub unsafe fn op_148_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 148);
    }

    #[inline]
    pub unsafe fn op_92_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 92);
    }

    #[inline]
    pub unsafe fn op_144_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 144);
    }

    #[inline]
    pub unsafe fn op_140_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 140);
    }

    #[inline]
    pub unsafe fn op_190_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 190);
    }

    #[inline]
    pub unsafe fn op_178_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 178);
    }

    #[inline]
    pub unsafe fn op_180_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 180);
    }

    #[inline]
    pub unsafe fn op_145_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 145);
    }

    #[inline]
    pub unsafe fn op_147_3_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 147);
    }

    #[inline]
    pub unsafe fn op_143_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 143);
    }

    #[inline]
    pub unsafe fn op_179_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 179);
    }

    #[inline]
    pub unsafe fn op_181_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 181);
    }

    #[inline]
    pub unsafe fn op_153_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 153);
    }

    #[inline]
    pub unsafe fn op_160_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 160);
    }

    #[inline]
    pub unsafe fn op_155_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 155);
    }

    #[inline]
    pub unsafe fn op_187_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 187);
    }

    #[inline]
    pub unsafe fn op_166_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 166);
    }

    #[inline]
    pub unsafe fn op_163_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 163);
    }

    #[inline]
    pub unsafe fn op_97_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 97);
    }

    #[inline]
    pub unsafe fn op_156_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 156);
    }

    #[inline]
    pub unsafe fn op_102_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 102);
    }

    #[inline]
    pub unsafe fn op_99_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 99);
    }

    #[inline]
    pub unsafe fn op_165_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 165);
    }

    #[inline]
    pub unsafe fn op_164_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 164);
    }

    #[inline]
    pub unsafe fn op_162_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 162);
    }

    #[inline]
    pub unsafe fn op_98_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 98);
    }

    #[inline]
    pub unsafe fn op_158_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 158);
    }

    #[inline]
    pub unsafe fn op_154_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 154);
    }

    #[inline]
    pub unsafe fn op_191_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 191);
    }

    #[inline]
    pub unsafe fn op_183_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 183);
    }

    #[inline]
    pub unsafe fn op_185_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 185);
    }

    #[inline]
    pub unsafe fn op_159_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 159);
    }

    #[inline]
    pub unsafe fn op_161_4_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 161);
    }

    #[inline]
    pub unsafe fn op_157_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 157);
    }

    #[inline]
    pub unsafe fn op_184_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 184);
    }

    #[inline]
    pub unsafe fn op_186_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 186);
    }

    #[inline]
    pub unsafe fn op_106_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 106);
    }

    #[inline]
    pub unsafe fn op_113_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 113);
    }

    #[inline]
    pub unsafe fn op_103_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 103);
    }

    #[inline]
    pub unsafe fn op_167_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 167);
    }

    #[inline]
    pub unsafe fn op_104_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 104);
    }

    #[inline]
    pub unsafe fn op_109_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 109);
    }

    #[inline]
    pub unsafe fn op_110_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 110);
    }

    #[inline]
    pub unsafe fn op_70_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 70);
    }

    #[inline]
    pub unsafe fn op_69_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 69);
    }

    #[inline]
    pub unsafe fn op_78_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 78);
    }

    #[inline]
    pub unsafe fn op_79_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 79);
    }

    #[inline]
    pub unsafe fn op_114_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 114);
    }

    #[inline]
    pub unsafe fn op_72_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 72);
    }

    #[inline]
    pub unsafe fn op_73_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 73);
    }

    #[inline]
    pub unsafe fn op_108_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 108);
    }

    #[inline]
    pub unsafe fn op_71_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 71);
    }

    #[inline]
    pub unsafe fn op_105_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 105);
    }

    #[inline]
    pub unsafe fn op_188_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 188);
    }

    #[inline]
    pub unsafe fn op_111_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 111);
    }

    #[inline]
    pub unsafe fn op_112_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 112);
    }

    #[inline]
    pub unsafe fn op_119_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 119);
    }

    #[inline]
    pub unsafe fn op_120_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 120);
    }

    #[inline]
    pub unsafe fn op_168_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 168);
    }

    #[inline]
    pub unsafe fn op_170_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 170);
    }

    #[inline]
    pub unsafe fn op_116_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 116);
    }

    #[inline]
    pub unsafe fn op_117_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 117);
    }

    #[inline]
    pub unsafe fn op_118_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 118);
    }

    #[inline]
    pub unsafe fn op_107_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 107);
    }

    #[inline]
    pub unsafe fn op_169_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 169);
    }

    #[inline]
    pub unsafe fn op_171_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 171);
    }

    #[inline]
    pub unsafe fn op_115_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 115);
    }

    #[inline]
    pub unsafe fn op_124_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 124);
    }

    #[inline]
    pub unsafe fn op_131_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 131);
    }

    #[inline]
    pub unsafe fn op_121_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 121);
    }

    #[inline]
    pub unsafe fn op_122_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 122);
    }

    #[inline]
    pub unsafe fn op_127_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 127);
    }

    #[inline]
    pub unsafe fn op_128_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 128);
    }

    #[inline]
    pub unsafe fn op_81_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 81);
    }

    #[inline]
    pub unsafe fn op_80_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 80);
    }

    #[inline]
    pub unsafe fn op_89_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 89);
    }

    #[inline]
    pub unsafe fn op_90_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 90);
    }

    #[inline]
    pub unsafe fn op_132_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 132);
    }

    #[inline]
    pub unsafe fn op_83_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 83);
    }

    #[inline]
    pub unsafe fn op_84_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 84);
    }

    #[inline]
    pub unsafe fn op_126_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 126);
    }

    #[inline]
    pub unsafe fn op_82_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 82);
    }

    #[inline]
    pub unsafe fn op_123_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 123);
    }

    #[inline]
    pub unsafe fn op_129_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 129);
    }

    #[inline]
    pub unsafe fn op_130_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 130);
    }

    #[inline]
    pub unsafe fn op_137_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 137);
    }

    #[inline]
    pub unsafe fn op_138_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 138);
    }

    #[inline]
    pub unsafe fn op_134_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 134);
    }

    #[inline]
    pub unsafe fn op_135_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 135);
    }

    #[inline]
    pub unsafe fn op_136_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 136);
    }

    #[inline]
    pub unsafe fn op_125_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 125);
    }

    #[inline]
    pub unsafe fn op_133_2_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 133);
    }

    #[inline]
    pub unsafe fn op_27_3_3_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<3, 3, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 27);
    }

    #[inline]
    pub unsafe fn op_27_4_4_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<4, 4, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 27);
    }

    #[inline]
    pub unsafe fn op_27_1_1_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<1, 1, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 27);
    }

    #[inline]
    pub unsafe fn op_27_2_2_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<2, 2, 1>(this, data);
        WasmFunctionBuilder::Emit((*this).builder_, 27);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_BlockScope {
    pub gen_: *mut BodyGen,
    pub emit_end_: bool,
}

impl rt::Destroy for BodyGen_BlockScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BodyGen_BlockScope) { BodyGen_BlockScope::dtor(this) }
}

impl BodyGen_BlockScope {
    #[inline]
    pub unsafe fn new(
        gen_: *mut BodyGen,
        block_type: WasmOpcode,
        param_types: base_Vector_d161b<ValueType>,
        result_types: base_Vector_d161b<ValueType>,
        br_types: base_Vector_d161b<ValueType>,
        emit_end: bool,
    ) -> Self {
        let this = Self { gen_, emit_end_: emit_end };
        vector_vector_ValueType::__Cr_emplace_back_T_T_1091_f2dd7(
            &raw mut (*gen_).blocks_,
            &mut br_types.begin(),
            &mut br_types.end(),
        );
        WasmFunctionBuilder::EmitByte((*gen_).builder_, block_type as u8);
        if param_types.size() == 0 && result_types.size() == 0 {
            WasmFunctionBuilder::EmitValueType((*gen_).builder_, kWasmVoid.base.to_ValueType());
            return this;
        }
        if param_types.size() == 0 && result_types.size() == 1 {
            WasmFunctionBuilder::EmitValueType((*gen_).builder_, *result_types.op_index(0));
            return this;
        }
        // Multi-value block.
        let zone = WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*gen_).builder_));
        let mut builder = SignatureBuilder_FunctionSig_ValueType::new(zone, result_types.size(), param_types.size());
        for type_ in rt::each(param_types.begin(), param_types.end()) {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, *type_);
        }
        for type_ in rt::each(result_types.begin(), result_types.end()) {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, *type_);
        }
        let sig = SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder);
        let is_final = true;
        let sig_id = WasmModuleBuilder::AddSignature(
            WasmFunctionBuilder::builder((*gen_).builder_),
            sig,
            is_final,
            kNoSuperType,
        );
        WasmFunctionBuilder::EmitI32V_ModuleTypeIndex((*gen_).builder_, sig_id);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).emit_end_ {
            WasmFunctionBuilder::Emit((*(*this).gen_).builder_, kExprEnd);
        }
        vector_vector_ValueType::__Cr_pop_back_afd3c(&raw mut (*(*this).gen_).blocks_);
    }
}

impl BodyGen {
    #[inline]
    pub unsafe fn block(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        let _block_scope =
            rt::scoped(BodyGen_BlockScope::new(this, kExprBlock, param_types, return_types, return_types, true));
        Self::ConsumeAndGenerate(this, param_types, return_types, data);
    }

    #[inline]
    pub unsafe fn block_3(this: *mut Self, data: *mut DataRange) {
        Self::block(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(3)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_4(this: *mut Self, data: *mut DataRange) {
        Self::block(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(4)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_1(this: *mut Self, data: *mut DataRange) {
        Self::block(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(1)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_2(this: *mut Self, data: *mut DataRange) {
        Self::block(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(2)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn block_0(this: *mut Self, data: *mut DataRange) {
        Self::block(this, base_Vector_d161b::<ValueType>::new(), base_Vector_d161b::<ValueType>::new(), data);
    }

    #[inline]
    pub unsafe fn loop_(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        let _block_scope =
            rt::scoped(BodyGen_BlockScope::new(this, kExprLoop, param_types, return_types, param_types, true));
        Self::ConsumeAndGenerate(this, param_types, return_types, data);
    }

    #[inline]
    pub unsafe fn loop__3(this: *mut Self, data: *mut DataRange) {
        Self::loop_(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(3)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop__4(this: *mut Self, data: *mut DataRange) {
        Self::loop_(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(4)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop__1(this: *mut Self, data: *mut DataRange) {
        Self::loop_(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(1)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop__2(this: *mut Self, data: *mut DataRange) {
        Self::loop_(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(2)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn loop__0(this: *mut Self, data: *mut DataRange) {
        Self::loop_(this, base_Vector_d161b::<ValueType>::new(), base_Vector_d161b::<ValueType>::new(), data);
    }

    #[inline]
    pub unsafe fn finite_loop(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        // int counter = `kLoopConstant`;
        let kLoopConstant = (DataRange::get_u8(data) as i32 % 8).wrapping_add(1);
        let counter = WasmFunctionBuilder::AddLocal((*this).builder_, kWasmI32.to_ValueType());
        WasmFunctionBuilder::EmitI32Const((*this).builder_, kLoopConstant);
        WasmFunctionBuilder::EmitSetLocal((*this).builder_, counter);
        // begin loop {
        let _loop_scope =
            rt::scoped(BodyGen_BlockScope::new(this, kExprLoop, param_types, return_types, param_types, true));
        //   Consume the parameters:
        //   Resetting locals in each iteration can create interesting loop-phis.
        // TODO(evih): Iterate through existing locals and try to reuse them instead
        // of creating new locals.
        let range_1 = base_Reversed_T_104_58065::<ValueType>(param_types);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_31f13::<ValueType>(begin_1, end_1) {
            let type_ = *begin_1.__Cr_op_deref_const_6831b();
            let local = WasmFunctionBuilder::AddLocal((*this).builder_, type_);
            WasmFunctionBuilder::EmitSetLocal((*this).builder_, local);
            reverse_iterator::<*const ValueType>::__Cr_op_inc_f7f1b(&raw mut begin_1);
        }
        //   Loop body.
        Self::Generate_ValueType(this, kWasmVoid.base.to_ValueType(), data);
        //   Decrement the counter.
        WasmFunctionBuilder::EmitGetLocal((*this).builder_, counter);
        WasmFunctionBuilder::EmitI32Const((*this).builder_, 1);
        WasmFunctionBuilder::Emit((*this).builder_, kExprI32Sub);
        WasmFunctionBuilder::EmitTeeLocal((*this).builder_, counter);
        //   If there is another iteration, generate new parameters for the loop and
        //   go to the beginning of the loop.
        {
            let _if_scope = rt::scoped(BodyGen_BlockScope::new(
                this,
                kExprIf,
                base_Vector_d161b::<ValueType>::new(),
                base_Vector_d161b::<ValueType>::new(),
                base_Vector_d161b::<ValueType>::new(),
                true,
            ));
            Self::Generate_Vector_const_ValueType(this, param_types, data);
            WasmFunctionBuilder::EmitWithI32V((*this).builder_, kExprBr, 1);
        }
        //   Otherwise, generate the return types.
        Self::Generate_Vector_const_ValueType(this, return_types, data);
        // } end loop
    }

    #[inline]
    pub unsafe fn finite_loop_3(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(3)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_4(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(4)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_1(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(1)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_2(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop(
            this,
            base_Vector_d161b::<ValueType>::new(),
            VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                __begin_: &[ValueType::Primitive(2)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }),
            data,
        );
    }

    #[inline]
    pub unsafe fn finite_loop_0(this: *mut Self, data: *mut DataRange) {
        Self::finite_loop(this, base_Vector_d161b::<ValueType>::new(), base_Vector_d161b::<ValueType>::new(), data);
    }
}

pub type BodyGen_IfType = u32;
impl BodyGen {
    pub const kIf: BodyGen_IfType = 0;
    pub const kIfElse: BodyGen_IfType = 1;

    #[inline]
    pub unsafe fn if_(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        type_: BodyGen_IfType,
        data: *mut DataRange,
    ) {
        // One-armed "if" are only valid if the input and output types are the same.
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        let _block_scope =
            rt::scoped(BodyGen_BlockScope::new(this, kExprIf, param_types, return_types, return_types, true));
        Self::ConsumeAndGenerate(this, param_types, return_types, data);
        if type_ == Self::kIfElse {
            WasmFunctionBuilder::Emit((*this).builder_, kExprElse);
            Self::ConsumeAndGenerate(this, param_types, return_types, data);
        }
    }

    #[inline]
    pub unsafe fn if__3_1(this: *mut Self, data: *mut DataRange) {
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::if_(
                this,
                base_Vector_d161b::<ValueType>::new(),
                if 3 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(3)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                1,
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn if__4_1(this: *mut Self, data: *mut DataRange) {
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::if_(
                this,
                base_Vector_d161b::<ValueType>::new(),
                if 4 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(4)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                1,
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn if__1_1(this: *mut Self, data: *mut DataRange) {
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::if_(
                this,
                base_Vector_d161b::<ValueType>::new(),
                if 1 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(1)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                1,
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn if__2_1(this: *mut Self, data: *mut DataRange) {
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::if_(
                this,
                base_Vector_d161b::<ValueType>::new(),
                if 2 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(2)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                1,
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn if__0_0(this: *mut Self, data: *mut DataRange) {
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::if_(
                this,
                base_Vector_d161b::<ValueType>::new(),
                if 0 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(0)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                0,
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn if__0_1(this: *mut Self, data: *mut DataRange) {
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::if_(
                this,
                base_Vector_d161b::<ValueType>::new(),
                if 0 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(0)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                1,
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn try_block_helper(this: *mut Self, mut return_type: ValueType, data: *mut DataRange) {
        let has_catch_all = DataRange::get_bool(data);
        let num_catch = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumTags(WasmFunctionBuilder::builder((*this).builder_)).wrapping_add(1),
        ) as u8;
        let is_delegate = num_catch == 0 && !has_catch_all && DataRange::get_bool(data);
        // Allow one more target than there are enclosing try blocks, for delegating
        // to the caller.

        let return_type_vec = (if return_type.base.kind() == kVoid {
            base_Vector_02473::<ValueType>::new()
        } else {
            base_VectorOf_T_usize_249_a1b3f::<ValueType>(&raw mut return_type, 1)
        })
        .to_Vector_const_ValueType_ValueType();
        let _block_scope = rt::scoped(BodyGen_BlockScope::new(
            this,
            kExprTry,
            base_Vector_d161b::<ValueType>::new(),
            return_type_vec,
            return_type_vec,
            !is_delegate,
        ));
        let control_depth = (vector_vector_ValueType::size(&raw const (*this).blocks_) as i32).wrapping_sub(1);
        Self::Generate_ValueType(this, return_type, data);
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).catch_blocks_, control_depth);
        for i in 0..num_catch as i32 {
            let exception_type = WasmModuleBuilder::GetTagType(WasmFunctionBuilder::builder((*this).builder_), i);
            WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprCatch, i as u32);
            Self::ConsumeAndGenerate(this, Signature::<ValueType>::parameters(exception_type), return_type_vec, data);
        }
        if has_catch_all {
            WasmFunctionBuilder::Emit((*this).builder_, kExprCatchAll);
            Self::Generate_ValueType(this, return_type, data);
        }
        if is_delegate {
            // The delegate target depth does not include the current try block,
            // because 'delegate' closes this scope. However it is still in the
            // {blocks_} list, so remove one to get the correct size.
            let delegate_depth = rt::rem(
                DataRange::get_u8(data) as usize,
                vector_vector_ValueType::size(&raw const (*this).blocks_).wrapping_sub(1),
            ) as i32;
            WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprDelegate, delegate_depth as u32);
        }
        vector_i32::__Cr_pop_back_a6347(&raw mut (*this).catch_blocks_);
    }

    #[inline]
    pub unsafe fn try_block_3(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_legacy_eh.to_bool() {
            Self::Generate_ValueType(this, ValueType::Primitive(3), data);
            return;
        }
        Self::try_block_helper(this, ValueType::Primitive(3), data);
    }

    #[inline]
    pub unsafe fn try_block_4(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_legacy_eh.to_bool() {
            Self::Generate_ValueType(this, ValueType::Primitive(4), data);
            return;
        }
        Self::try_block_helper(this, ValueType::Primitive(4), data);
    }

    #[inline]
    pub unsafe fn try_block_1(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_legacy_eh.to_bool() {
            Self::Generate_ValueType(this, ValueType::Primitive(1), data);
            return;
        }
        Self::try_block_helper(this, ValueType::Primitive(1), data);
    }

    #[inline]
    pub unsafe fn try_block_2(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_legacy_eh.to_bool() {
            Self::Generate_ValueType(this, ValueType::Primitive(2), data);
            return;
        }
        Self::try_block_helper(this, ValueType::Primitive(2), data);
    }

    #[inline]
    pub unsafe fn try_block_0(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_legacy_eh.to_bool() {
            Self::Generate_ValueType(this, ValueType::Primitive(0), data);
            return;
        }
        Self::try_block_helper(this, ValueType::Primitive(0), data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_CatchCase {
    pub tag_index: i32,
    pub kind: CatchKind,
}

impl BodyGen {
    /// Generates the i-th nested block for the try-table, and recursively generate
    /// the blocks inside it.
    #[inline]
    pub unsafe fn try_table_rec(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        catch_cases: base_Vector_02473<BodyGen_CatchCase>,
        i: usize,
        data: *mut DataRange,
    ) {
        if i == catch_cases.size() {
            // Base case: emit the try-table itself.
            WasmFunctionBuilder::Emit((*this).builder_, kExprTryTable);
            vector_vector_ValueType::__Cr_emplace_back_T_T_1091_f2dd7(
                &raw mut (*this).blocks_,
                &mut return_types.begin(),
                &mut return_types.end(),
            );
            let is_final = true;
            let try_sig_index = WasmModuleBuilder::AddSignature(
                WasmFunctionBuilder::builder((*this).builder_),
                CreateSignature(
                    WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder_)),
                    param_types,
                    return_types,
                ),
                is_final,
                kNoSuperType,
            );
            WasmFunctionBuilder::EmitI32V_ModuleTypeIndex((*this).builder_, try_sig_index);
            WasmFunctionBuilder::EmitU32V((*this).builder_, catch_cases.size() as u32);
            for j in 0..catch_cases.size() {
                WasmFunctionBuilder::EmitByte((*this).builder_, (*catch_cases.op_index(j)).kind);
                if (*catch_cases.op_index(j)).kind == kCatch || (*catch_cases.op_index(j)).kind == kCatchRef {
                    WasmFunctionBuilder::EmitByte((*this).builder_, (*catch_cases.op_index(j)).tag_index as u8);
                }
                WasmFunctionBuilder::EmitByte(
                    (*this).builder_,
                    catch_cases.size().wrapping_sub(j).wrapping_sub(1) as u8,
                );
            }
            Self::ConsumeAndGenerate(this, param_types, return_types, data);
            WasmFunctionBuilder::Emit((*this).builder_, kExprEnd);
            vector_vector_ValueType::__Cr_pop_back_afd3c(&raw mut (*this).blocks_);
            WasmFunctionBuilder::EmitWithI32V((*this).builder_, kExprBr, catch_cases.size() as i32);
            return;
        }
        // Enter the i-th nested block. The signature of the block is built as
        // follows:
        // - The input types are the same for each block, the operands are forwarded
        // as-is to the inner try-table.
        // - The output types can be empty, or contain the tag types and/or an
        // exnref depending on the catch kind
        let type_ = WasmModuleBuilder::GetTagType(
            WasmFunctionBuilder::builder((*this).builder_),
            (*catch_cases.op_index(i)).tag_index,
        );
        let has_tag =
            ((*catch_cases.op_index(i)).kind == kCatchRef || (*catch_cases.op_index(i)).kind == kCatch) as i32;
        let has_ref =
            ((*catch_cases.op_index(i)).kind == kCatchAllRef || (*catch_cases.op_index(i)).kind == kCatchRef) as i32;
        let return_count: usize = (if has_tag != 0 { Signature::<ValueType>::parameter_count(type_) } else { 0usize })
            .wrapping_add(if has_ref != 0 { 1i32 } else { 0i32 } as usize);
        let block_returns = Zone::AllocateVector::<ValueType>(
            WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder_)),
            return_count,
        );
        if has_tag != 0 {
            __Cr_copy_n_T_usize_T_85_fb7cf::<ValueType>(
                Signature::<ValueType>::parameters(type_).begin(),
                Signature::<ValueType>::parameter_count(type_),
                block_returns.begin(),
            );
        }
        if has_ref != 0 {
            *block_returns.back() = kWasmExnRef.base.to_ValueType();
        }
        {
            let _block = rt::scoped(BodyGen_BlockScope::new(
                this,
                kExprBlock,
                param_types,
                block_returns.to_Vector_const_ValueType_ValueType(),
                block_returns.to_Vector_const_ValueType_ValueType(),
                true,
            ));
            Self::try_table_rec(this, param_types, return_types, catch_cases, i.wrapping_add(1), data);
        }
        // Catch label. Consume the unpacked values and exnref (if any), produce
        // values that match the outer scope, and branch to it.
        Self::ConsumeAndGenerate(this, block_returns.to_Vector_const_ValueType_ValueType(), return_types, data);
        WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprBr, i as u32);
    }

    #[inline]
    pub unsafe fn try_table_block_helper(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        let num_catch = (DataRange::get_u8(data) as i32 % kMaxCatchCases) as u8;
        let catch_cases = Zone::AllocateVector::<BodyGen_CatchCase>(
            WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder_)),
            num_catch as usize,
        );
        for i in 0..num_catch as i32 {
            (*catch_cases.op_index(i as usize)).tag_index = rt::rem(
                DataRange::get_u8(data) as i32,
                WasmModuleBuilder::NumTags(WasmFunctionBuilder::builder((*this).builder_)),
            );
            (*catch_cases.op_index(i as usize)).kind =
                (DataRange::get_u8(data) as i32 % (kLastCatchKind as i32 + 1)) as CatchKind;
        }
        let _block_scope =
            rt::scoped(BodyGen_BlockScope::new(this, kExprBlock, param_types, return_types, return_types, true));
        Self::try_table_rec(this, param_types, return_types, catch_cases, 0, data);
    }

    #[inline]
    pub unsafe fn try_table_block_3(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::Primitive(3)];
        let return_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(
            &raw mut return_types_arr as *mut ValueType,
            if 3 == kVoid { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(
            this,
            base_Vector_d161b::<ValueType>::new(),
            return_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }

    #[inline]
    pub unsafe fn try_table_block_4(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::Primitive(4)];
        let return_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(
            &raw mut return_types_arr as *mut ValueType,
            if 4 == kVoid { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(
            this,
            base_Vector_d161b::<ValueType>::new(),
            return_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }

    #[inline]
    pub unsafe fn try_table_block_1(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::Primitive(1)];
        let return_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(
            &raw mut return_types_arr as *mut ValueType,
            if 1 == kVoid { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(
            this,
            base_Vector_d161b::<ValueType>::new(),
            return_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }

    #[inline]
    pub unsafe fn try_table_block_2(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::Primitive(2)];
        let return_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(
            &raw mut return_types_arr as *mut ValueType,
            if 2 == kVoid { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(
            this,
            base_Vector_d161b::<ValueType>::new(),
            return_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }

    #[inline]
    pub unsafe fn try_table_block_0(this: *mut Self, data: *mut DataRange) {
        let mut return_types_arr: [ValueType; 1] = [ValueType::Primitive(0)];
        let return_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(
            &raw mut return_types_arr as *mut ValueType,
            if 0 == kVoid { 0i32 } else { 1i32 } as usize,
        );
        Self::try_table_block_helper(
            this,
            base_Vector_d161b::<ValueType>::new(),
            return_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }

    #[inline]
    pub unsafe fn any_block(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        let available_cases: u8 = 6;
        let block_type = rt::rem(DataRange::get_u8(data) as i32, available_cases as i32) as u8;
        match block_type {
            0 => {
                Self::block(this, param_types, return_types, data);
            }
            1 => {
                Self::loop_(this, param_types, return_types, data);
            }
            2 => {
                Self::finite_loop(this, param_types, return_types, data);
            }
            3 | 4 => {
                if block_type == 3 {
                    if param_types.op_eq_Vector_const_ValueType_ref(return_types) {
                        Self::if_(
                            this,
                            base_Vector_d161b::<ValueType>::new(),
                            base_Vector_d161b::<ValueType>::new(),
                            Self::kIf,
                            data,
                        );
                        return;
                    }
                }
                Self::if_(this, param_types, return_types, Self::kIfElse, data);
            }
            5 => {
                Self::try_table_block_helper(this, param_types, return_types, data);
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn br(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBr,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
    }

    #[inline]
    pub unsafe fn br_if_3(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrIf,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 3 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(3)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_if_4(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrIf,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 4 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(4)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_if_1(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrIf,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 1 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(1)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_if_2(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrIf,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 2 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(2)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_if_0(this: *mut Self, data: *mut DataRange) {
        // There is always at least the block representing the function body.
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrIf,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 0 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(0)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_null_3(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::GenerateRef(this, data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 3 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(3)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_null_4(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::GenerateRef(this, data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 4 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(4)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_null_1(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::GenerateRef(this, data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 1 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(1)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_null_2(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::GenerateRef(this, data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 2 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(2)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_null_0(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        Self::GenerateRef(this, data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.to_Vector_const_ValueType_ValueType(),
                if 0 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(0)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null_3(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        if break_types.empty() || !(*break_types.op_index(break_types.size().wrapping_sub(1))).base.is_ref() {
            // Invalid break_types for br_on_non_null.
            Self::Generate::<3>(this, data);
            return;
        }
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNonNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.SubVector(0, break_types.size().wrapping_sub(1)).to_Vector_const_ValueType_ValueType(),
                if 3 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(3)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null_4(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        if break_types.empty() || !(*break_types.op_index(break_types.size().wrapping_sub(1))).base.is_ref() {
            // Invalid break_types for br_on_non_null.
            Self::Generate::<4>(this, data);
            return;
        }
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNonNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.SubVector(0, break_types.size().wrapping_sub(1)).to_Vector_const_ValueType_ValueType(),
                if 4 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(4)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null_1(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        if break_types.empty() || !(*break_types.op_index(break_types.size().wrapping_sub(1))).base.is_ref() {
            // Invalid break_types for br_on_non_null.
            Self::Generate::<1>(this, data);
            return;
        }
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNonNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.SubVector(0, break_types.size().wrapping_sub(1)).to_Vector_const_ValueType_ValueType(),
                if 1 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(1)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null_2(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        if break_types.empty() || !(*break_types.op_index(break_types.size().wrapping_sub(1))).base.is_ref() {
            // Invalid break_types for br_on_non_null.
            Self::Generate::<2>(this, data);
            return;
        }
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNonNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.SubVector(0, break_types.size().wrapping_sub(1)).to_Vector_const_ValueType_ValueType(),
                if 2 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(2)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null_0(this: *mut Self, data: *mut DataRange) {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        if break_types.empty() || !(*break_types.op_index(break_types.size().wrapping_sub(1))).base.is_ref() {
            // Invalid break_types for br_on_non_null.
            Self::Generate::<0>(this, data);
            return;
        }
        Self::Generate_Vector_const_ValueType(this, break_types.to_Vector_const_ValueType_ValueType(), data);
        WasmFunctionBuilder::EmitWithI32V(
            (*this).builder_,
            kExprBrOnNonNull,
            (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
                .wrapping_sub(1)
                .wrapping_sub(target_block) as i32,
        );
        {
            let mut t_1 = rt::room!([ValueType; 1]);
            Self::ConsumeAndGenerate(
                this,
                break_types.SubVector(0, break_types.size().wrapping_sub(1)).to_Vector_const_ValueType_ValueType(),
                if 0 == kVoid {
                    base_Vector_02473::<ValueType>::new().to_Vector_const_ValueType_ValueType()
                } else {
                    t_1 = [ValueType::Primitive(0)];
                    VectorOf_265::<ValueType>(initializer_list::<ValueType> {
                        __begin_: &raw const t_1 as *const ValueType,
                        __size_: 1,
                    })
                },
                data,
            );
        }
    }

    #[inline]
    pub unsafe fn br_table(this: *mut Self, result_type: ValueType, data: *mut DataRange) {
        let block_count = 1i32.wrapping_add(DataRange::get_u8(data) as i32 % 8) as u8;
        // Generate the block entries.
        let mut entry_bits =
            if block_count > 4 { DataRange::get_u16(data) as i32 } else { DataRange::get_u8(data) as i32 } as u16;
        for _ in 0..block_count as usize {
            WasmFunctionBuilder::Emit((*this).builder_, kExprBlock);
            WasmFunctionBuilder::EmitValueType((*this).builder_, result_type);
            vector_vector_ValueType::__Cr_emplace_back_1091_22537(&raw mut (*this).blocks_);
            if !kWasmVoid.base.op_eq(result_type) {
                vector_ValueType::__Cr_push_back_T_7444b(
                    vector_vector_ValueType::back(&raw mut (*this).blocks_),
                    result_type,
                );
            }
            // There can be additional instructions in each block.
            // Only generate it with a 25% chance as it's otherwise quite unlikely to
            // have enough random bytes left for the br_table instruction.
            if (entry_bits & 3) == 3 {
                Self::Generate_ValueType(this, kWasmVoid.base.to_ValueType(), data);
            }
            entry_bits >>= 2;
        }
        // Generate the br_table.
        Self::Generate_ValueType(this, result_type, data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        WasmFunctionBuilder::Emit((*this).builder_, kExprBrTable);
        let entry_count = 1i32.wrapping_add(DataRange::get_u8(data) as i32 % 8) as u32;
        WasmFunctionBuilder::EmitU32V((*this).builder_, entry_count);
        for _ in 0..entry_count.wrapping_add(1) as usize {
            WasmFunctionBuilder::EmitU32V(
                (*this).builder_,
                rt::rem(DataRange::get_u8(data) as i32, block_count as i32) as u32,
            );
        }
        // Generate the block ends.
        let mut exit_bits = if kWasmVoid.base.op_eq(result_type) { 0i32 } else { DataRange::get_u8(data) as i32 } as u8;
        for _ in 0..block_count as usize {
            if (exit_bits & 1) != 0 {
                // Drop and generate new value.
                WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
                Self::Generate_ValueType(this, result_type, data);
            }
            exit_bits >>= 1;
            WasmFunctionBuilder::Emit((*this).builder_, kExprEnd);
            vector_vector_ValueType::__Cr_pop_back_afd3c(&raw mut (*this).blocks_);
        }
    }

    #[inline]
    pub unsafe fn br_table_3(this: *mut Self, data: *mut DataRange) {
        Self::br_table(this, if 3 == kVoid { kWasmVoid.base.to_ValueType() } else { ValueType::Primitive(3) }, data);
    }

    #[inline]
    pub unsafe fn br_table_4(this: *mut Self, data: *mut DataRange) {
        Self::br_table(this, if 4 == kVoid { kWasmVoid.base.to_ValueType() } else { ValueType::Primitive(4) }, data);
    }

    #[inline]
    pub unsafe fn br_table_1(this: *mut Self, data: *mut DataRange) {
        Self::br_table(this, if 1 == kVoid { kWasmVoid.base.to_ValueType() } else { ValueType::Primitive(1) }, data);
    }

    #[inline]
    pub unsafe fn br_table_2(this: *mut Self, data: *mut DataRange) {
        Self::br_table(this, if 2 == kVoid { kWasmVoid.base.to_ValueType() } else { ValueType::Primitive(2) }, data);
    }

    #[inline]
    pub unsafe fn br_table_0(this: *mut Self, data: *mut DataRange) {
        Self::br_table(this, if 0 == kVoid { kWasmVoid.base.to_ValueType() } else { ValueType::Primitive(0) }, data);
    }

    #[inline]
    pub unsafe fn return_op(this: *mut Self, data: *mut DataRange) {
        let returns = Signature::<ValueType>::returns(WasmFunctionBuilder::signature((*this).builder_));
        Self::Generate_Vector_const_ValueType(this, returns, data);
        WasmFunctionBuilder::Emit((*this).builder_, kExprReturn);
    }

    #[inline]
    pub unsafe fn max_alignment(memop: WasmOpcode) -> u8 {
        match memop {
            kExprS128LoadMem | kExprS128StoreMem => 4,
            kExprI64LoadMem
            | kExprF64LoadMem
            | kExprI64StoreMem
            | kExprF64StoreMem
            | kExprI64AtomicStore
            | kExprI64AtomicLoad
            | kExprI64AtomicAdd
            | kExprI64AtomicSub
            | kExprI64AtomicAnd
            | kExprI64AtomicOr
            | kExprI64AtomicXor
            | kExprI64AtomicExchange
            | kExprI64AtomicCompareExchange
            | kExprS128Load8x8S
            | kExprS128Load8x8U
            | kExprS128Load16x4S
            | kExprS128Load16x4U
            | kExprS128Load32x2S
            | kExprS128Load32x2U
            | kExprS128Load64Splat
            | kExprS128Load64Zero => 3,
            kExprI32LoadMem
            | kExprI64LoadMem32S
            | kExprI64LoadMem32U
            | kExprF32LoadMem
            | kExprI32StoreMem
            | kExprI64StoreMem32
            | kExprF32StoreMem
            | kExprI32AtomicStore
            | kExprI64AtomicStore32U
            | kExprI32AtomicLoad
            | kExprI64AtomicLoad32U
            | kExprI32AtomicAdd
            | kExprI32AtomicSub
            | kExprI32AtomicAnd
            | kExprI32AtomicOr
            | kExprI32AtomicXor
            | kExprI32AtomicExchange
            | kExprI32AtomicCompareExchange
            | kExprI64AtomicAdd32U
            | kExprI64AtomicSub32U
            | kExprI64AtomicAnd32U
            | kExprI64AtomicOr32U
            | kExprI64AtomicXor32U
            | kExprI64AtomicExchange32U
            | kExprI64AtomicCompareExchange32U
            | kExprS128Load32Splat
            | kExprS128Load32Zero => 2,
            kExprI32LoadMem16S
            | kExprI32LoadMem16U
            | kExprI64LoadMem16S
            | kExprI64LoadMem16U
            | kExprI32StoreMem16
            | kExprI64StoreMem16
            | kExprI32AtomicStore16U
            | kExprI64AtomicStore16U
            | kExprI32AtomicLoad16U
            | kExprI64AtomicLoad16U
            | kExprI32AtomicAdd16U
            | kExprI32AtomicSub16U
            | kExprI32AtomicAnd16U
            | kExprI32AtomicOr16U
            | kExprI32AtomicXor16U
            | kExprI32AtomicExchange16U
            | kExprI32AtomicCompareExchange16U
            | kExprI64AtomicAdd16U
            | kExprI64AtomicSub16U
            | kExprI64AtomicAnd16U
            | kExprI64AtomicOr16U
            | kExprI64AtomicXor16U
            | kExprI64AtomicExchange16U
            | kExprI64AtomicCompareExchange16U
            | kExprS128Load16Splat => 1,
            kExprI32LoadMem8S
            | kExprI32LoadMem8U
            | kExprI64LoadMem8S
            | kExprI64LoadMem8U
            | kExprI32StoreMem8
            | kExprI64StoreMem8
            | kExprI32AtomicStore8U
            | kExprI64AtomicStore8U
            | kExprI32AtomicLoad8U
            | kExprI64AtomicLoad8U
            | kExprI32AtomicAdd8U
            | kExprI32AtomicSub8U
            | kExprI32AtomicAnd8U
            | kExprI32AtomicOr8U
            | kExprI32AtomicXor8U
            | kExprI32AtomicExchange8U
            | kExprI32AtomicCompareExchange8U
            | kExprI64AtomicAdd8U
            | kExprI64AtomicSub8U
            | kExprI64AtomicAnd8U
            | kExprI64AtomicOr8U
            | kExprI64AtomicXor8U
            | kExprI64AtomicExchange8U
            | kExprI64AtomicCompareExchange8U
            | kExprS128Load8Splat => 0,
            _ => 0,
        }
    }

    #[inline]
    pub unsafe fn memop_42(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 42 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(42) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(42) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(42) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((42i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 42);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 42);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_56_3(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 56 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(56) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(56) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 3>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 3>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(56) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((56i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 56);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 56);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_43(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 43 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(43) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(43) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(43) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((43i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 43);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 43);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_57_4(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 57 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(57) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(57) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 4>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 4>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(57) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((57i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 57);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 57);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65054_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65054 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65054) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65054i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65054);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65054);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65057_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65057 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65057) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65057i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65057);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65057);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65056_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65056 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65056) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65056i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65056);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65056);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65068_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65068 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65068) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65068i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65068);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65068);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65071_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65071 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65071) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65071i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65071);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65071);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65070_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65070 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65070) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65070i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65070);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65070);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65096_1_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65096 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 1, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65096) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65096i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65096);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65096);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65099_1_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65099 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 1, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65099) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65099i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65099);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65099);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65098_1_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65098 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 1, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65098) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65098i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65098);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65098);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65089_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65089 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65089) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65089i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65089);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65089);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65092_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65092 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65092) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65092i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65092);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65092);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65091_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65091 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65091) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65091i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65091);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65091);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65043(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65043 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65043) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65043i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65043);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65043);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65042(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65042 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65042) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65042i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65042);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65042);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65040(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65040 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65040) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65040i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65040);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65040);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65075_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65075 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65075) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65075i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65075);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65075);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65078_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65078 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65078) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65078i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65078);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65078);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65077_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65077 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65077) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65077i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65077);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65077);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65047_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65047 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65047) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65047i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65047);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65047);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65050_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65050 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65050) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65050i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65050);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65050);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65049_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65049 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65049) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65049i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65049);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65049);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65061_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65061 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65061) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65061i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65061);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65061);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65064_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65064 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65064) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65064i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65064);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65064);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65063_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65063 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65063) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65063i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65063);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65063);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65082_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65082 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65082) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65082i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65082);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65082);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65085_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65085 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65085) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65085i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65085);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65085);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65084_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65084 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65084) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65084i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65084);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65084);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_46(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 46 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(46) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(46) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(46) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((46i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 46);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 46);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_47(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 47 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(47) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(47) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(47) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((47i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 47);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 47);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_44(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 44 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(44) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(44) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(44) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((44i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 44);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 44);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_45(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 45 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(45) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(45) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(45) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((45i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 45);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 45);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_40(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 40 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(40) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(40) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(40) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((40i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 40);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 40);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_54_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 54 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(54) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(54) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(54) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((54i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 54);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 54);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_59_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 59 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(59) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(59) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(59) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((59i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 59);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 59);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_58_1(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 58 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(58) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(58) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 1>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(58) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((58i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 58);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 58);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65055_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65055 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65055) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65055i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65055);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65055);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65059_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65059 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65059) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65059i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65059);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65059);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65060_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65060 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65060) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65060i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65060);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65060);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65058_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65058 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65058) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65058i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65058);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65058);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65069_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65069 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65069) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65069i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65069);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65069);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65073_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65073 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65073) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65073i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65073);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65073);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65074_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65074 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65074) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65074i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65074);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65074);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65072_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65072 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65072) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65072i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65072);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65072);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65097_2_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65097 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 2, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65097) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65097i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65097);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65097);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65101_2_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65101 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 2, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65101) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65101i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65101);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65101);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65102_2_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65102 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 2, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65102) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65102i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65102);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65102);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65100_2_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65100 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_bca63::<2, 2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_bca63::<1, 2, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65100) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65100i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65100);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65100);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65090_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65090 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65090) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65090i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65090);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65090);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65094_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65094 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65094) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65094i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65094);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65094);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65095_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65095 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65095) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65095i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65095);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65095);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65093_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65093 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65093) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65093i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65093);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65093);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65045(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65045 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65045) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65045i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65045);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65045);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65046(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65046 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65046) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65046i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65046);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65046);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65044(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65044 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65044) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65044i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65044);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65044);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65041(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65041 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65041) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65041i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65041);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65041);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65076_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65076 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65076) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65076i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65076);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65076);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65080_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65080 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65080) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65080i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65080);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65080);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65081_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65081 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65081) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65081i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65081);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65081);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65079_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65079 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65079) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65079i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65079);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65079);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65048_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65048 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65048) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65048i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65048);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65048);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65052_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65052 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65052) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65052i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65052);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65052);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65053_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65053 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65053) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65053i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65053);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65053);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65051_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65051 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65051) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65051i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65051);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65051);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65062_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65062 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65062) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65062i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65062);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65062);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65066_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65066 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65066) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65066i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65066);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65066);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65067_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65067 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65067) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65067i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65067);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65067);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65065_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65065 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65065) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65065i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65065);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65065);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65083_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65083 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 3;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65083) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65083i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65083);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65083);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65087_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65087 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 1;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65087) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65087i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65087);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65087);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65088_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65088 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 2;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65088) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65088i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65088);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65088);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_65086_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 65086 >> 8 == kAtomicPrefix as i32;
        let align: u8 = 0;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(65086) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((65086i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65086);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 65086);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_50(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 50 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(50) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(50) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(50) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((50i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 50);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 50);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_51(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 51 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(51) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(51) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(51) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((51i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 51);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 51);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_52(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 52 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(52) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(52) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(52) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((52i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 52);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 52);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_53(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 53 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(53) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(53) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(53) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((53i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 53);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 53);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_48(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 48 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(48) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(48) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(48) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((48i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 48);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 48);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_49(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 49 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(49) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(49) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(49) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((49i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 49);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 49);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_41(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 41 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(41) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(41) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(41) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((41i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 41);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 41);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_55_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 55 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(55) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(55) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(55) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((55i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 55);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 55);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_61_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 61 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(61) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(61) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(61) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((61i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 61);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 61);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_62_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 62 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(62) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(62) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(62) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((62i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 62);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 62);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_60_2(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 60 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(60) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(60) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 2>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(60) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((60i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 60);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 60);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop<const N: i32, const MEMORY_OP: u32>(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = N >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(MEMORY_OP) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(MEMORY_OP) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 5>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 5>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(MEMORY_OP) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((N >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, MEMORY_OP);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, MEMORY_OP);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn local_op<const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange, opcode: WasmOpcode) {
        let local = Self::GetRandomLocal(this, data, kWasmTop.base.to_ValueType());
        // If there are no locals and no parameters, just generate any value (if a
        // value is needed), or do nothing.
        if !local.is_valid() || !Self::is_convertible_kind(local.type_.base.kind()) {
            if WANTED_KIND == kVoid {
                return;
            }
            Self::Generate::<WANTED_KIND>(this, data);
            return;
        }
        if opcode != kExprLocalGet {
            Self::Generate_ValueType(this, local.type_, data);
        }
        WasmFunctionBuilder::EmitWithU32V((*this).builder_, opcode, local.index);
        if WANTED_KIND != kVoid && local.type_.base.kind() != WANTED_KIND {
            Self::Convert(this, local.type_, ValueType::Primitive(WANTED_KIND));
        }
    }

    #[inline]
    pub unsafe fn global_op<const N: i32, const WANTED_KIND: u8>(this: *mut Self, data: *mut DataRange) {
        let is_set = N == kVoid as i32;
        let global = Self::GetRandomGlobal(this, data, is_set);
        // If there are no globals, just generate any value (if a value is needed),
        // or do nothing.
        if !global.is_valid() || !Self::is_convertible_kind(global.type_.base.kind()) {
            if WANTED_KIND == kVoid {
                return;
            }
            Self::Generate::<WANTED_KIND>(this, data);
            return;
        }
        if is_set {
            Self::Generate_ValueType(this, global.type_, data);
        }
        WasmFunctionBuilder::EmitWithU32V(
            (*this).builder_,
            if is_set { kExprGlobalSet } else { kExprGlobalGet },
            global.index,
        );
        if !is_set && global.type_.base.kind() != WANTED_KIND {
            Self::Convert(this, global.type_, ValueType::Primitive(WANTED_KIND));
        }
    }

    #[inline]
    pub unsafe fn GenerateOneOf<
        const kAlternativesSizes0: usize,
        const kAlternativesSizes1: usize,
        const kAlternativesSizes2: usize,
        const N: usize,
        const M: usize,
        const K: usize,
    >(
        this: *mut Self,
        alternatives_per_option: *const GeneratorAlternativesPerOption<
            kAlternativesSizes0,
            kAlternativesSizes1,
            kAlternativesSizes2,
            N,
            M,
            K,
        >,
        data: *mut DataRange,
    ) {
        Self::GenerateOneOf_Vector_const_member(this, &GeneratorAlternativesPerOption::<kAlternativesSizes0, kAlternativesSizes1, kAlternativesSizes2, N, M, K>::GetAlternatives(alternatives_per_option, (*this).options_), data);
    }

    /// Returns true if it had successfully generated a randomly chosen expression
    /// from the `alternatives`.
    #[inline]
    pub unsafe fn GenerateOneOf_HeapType<const N: usize>(
        this: *mut Self,
        alternatives: *const __Cr_array_b7f31<rt::MemberFn, N>,
        type_: HeapType,
        data: *mut DataRange,
        nullability: Nullability,
    ) -> bool {
        let index: usize = rt::rem(
            DataRange::get_u8(data) as usize,
            __Cr_array_b7f31::<rt::MemberFn, N>::__Cr_size_const_4e757(alternatives).wrapping_add(1),
        );
        if nullability && index == __Cr_array_b7f31::<rt::MemberFn, N>::__Cr_size_const_4e757(alternatives) {
            Self::ref_null(this, type_, data);
            return true;
        }
        let mut i = index;
        while i < __Cr_array_b7f31::<rt::MemberFn, N>::__Cr_size_const_4e757(alternatives) {
            if {
                let f_1 = *__Cr_array_b7f31::<rt::MemberFn, N>::op_index_const(alternatives, i);
                f_1.get::<unsafe fn(*mut Self, u32, *mut DataRange, Nullability) -> bool, _>(this)(
                    f_1.adjust(this),
                    rt::same_bytes(type_),
                    data,
                    nullability,
                )
            } {
                return true;
            }
            i = i.wrapping_add(1);
        }
        for i in 0..index {
            if {
                let f_2 = *__Cr_array_b7f31::<rt::MemberFn, N>::op_index_const(alternatives, i);
                f_2.get::<unsafe fn(*mut Self, u32, *mut DataRange, Nullability) -> bool, _>(this)(
                    f_2.adjust(this),
                    rt::same_bytes(type_),
                    data,
                    nullability,
                )
            } {
                return true;
            }
        }
        if nullability == kNullable {
            Self::ref_null(this, type_, data);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn Generate<const KIND: u8>(this: *mut Self, data: *mut DataRange) {
        match KIND as ValueKind {
            kVoid => {
                Self::GenerateVoid(this, data);
            }
            kI32 => {
                Self::GenerateI32(this, data);
            }
            kI64 => {
                Self::GenerateI64(this, data);
            }
            kF32 => {
                Self::GenerateF32(this, data);
            }
            kF64 => {
                Self::GenerateF64(this, data);
            }
            kS128 => {
                Self::GenerateS128(this, data);
            }
            _ => {
                // For kRefNull and kRef we need the HeapType which we can get from the
                // ValueType.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn local_Generate_DataRange_ptr_3858_bca63<const T1: u8, const T2: u8, const Ts0: u8>(
        this: *mut Self,
        data: *mut DataRange,
    ) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<T1>(this, &raw mut first_data);
        Self::local_Generate_DataRange_ptr_3858_54e9d::<T2, Ts0>(this, data);
    }

    #[inline]
    pub unsafe fn local_Generate_DataRange_ptr_3858_54e9d<const T1: u8, const T2: u8>(
        this: *mut Self,
        data: *mut DataRange,
    ) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<T1>(this, &raw mut first_data);
        Self::Generate::<T2>(this, data);
    }

    #[inline]
    pub unsafe fn local_Generate_DataRange_ptr_3858_87919<const T1: u8>(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<T1>(this, &raw mut first_data);
        Self::local_Generate_DataRange_ptr_3858_bca63::<T1, T1, T1>(this, data);
    }

    #[inline]
    pub unsafe fn memop_64776(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64776 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64776) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64776) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64776) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64776i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64776);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64776);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64771(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64771 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64771) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64771) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64771) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64771i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64771);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64771);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64772(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64772 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64772) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64772) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64772) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64772i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64772);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64772);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64777(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64777 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64777) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64777) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64777) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64777i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64777);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64777);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64860(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64860 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64860) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64860) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64860) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64860i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64860);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64860);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64773(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64773 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64773) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64773) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64773) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64773i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64773);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64773);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64774(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64774 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64774) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64774) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64774) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64774i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64774);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64774);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64778(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64778 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64778) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64778) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64778) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64778i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64778);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64778);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64861(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64861 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64861) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64861) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64861) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64861i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64861);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64861);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64775(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64775 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64775) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64775) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64775) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64775i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64775);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64775);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64769(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64769 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64769) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64769) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64769) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64769i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64769);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64769);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64770(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64770 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64770) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64770) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64770) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64770i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64770);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64770);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64768(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64768 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64768) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64768) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64768) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64768i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64768);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64768);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn memop_64779_5(this: *mut Self, data: *mut DataRange) {
        // Atomic operations need to be aligned exactly to their max alignment.
        let is_atomic = 64779 >> 8 == kAtomicPrefix as i32;
        let align = if is_atomic {
            Self::max_alignment(64779) as i32
        } else {
            DataRange::getPseudoRandom_u8_1(data) as i32 % (Self::max_alignment(64779) as i32).wrapping_add(1)
        } as u8;
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        let mut offset = DataRange::get_u16(data) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset =
                if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
                    DataRange::local_getPseudoRandom_154_e177d::<8>(data) & 0x1ffffffff
                } else {
                    DataRange::local_getPseudoRandom_154_0eff5::<4>(data) as usize
                };
        }
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 5>(this, data);
        } else {
            Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 5>(this, data);
        }
        let mut emit_acq_rel = false;
        let mut order_imm: u8 = 0;
        if is_atomic && (*v8_flags.p()).wasm_acquire_release.to_bool() {
            let acq_rel_randomness = DataRange::get_u8(data);
            emit_acq_rel = (acq_rel_randomness & 1) != 0;
            if emit_acq_rel {
                let order: u8 = if (acq_rel_randomness & 2) != 0 { kAtomicSeqCst } else { kAtomicAcqRel };
                order_imm = if WasmOpcodes::IsAtomicRmwOpcode(64779) {
                    order as i32 | ((order as i32) << 4)
                } else {
                    order as i32
                } as u8;
            }
        }
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40 [ | 0x10 ]) memory_index [order_imm] offset
        if WasmOpcodes::IsPrefixOpcode((64779i32 >> 8) as WasmOpcode) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64779);
        } else {
            WasmFunctionBuilder::Emit((*this).builder_, 64779);
        }
        let mut align_byte = (align | 0x40) as u32;
        if emit_acq_rel {
            align_byte |= 0x10;
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, align_byte);
        WasmFunctionBuilder::EmitU32V((*this).builder_, memory_index as u32);
        if emit_acq_rel {
            WasmFunctionBuilder::EmitByte((*this).builder_, order_imm);
        }
        WasmFunctionBuilder::EmitU64V((*this).builder_, offset);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64992_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64992);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64996_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64996);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64871_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64871);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64862_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64862);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64999_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64999);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64833_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64833);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64872_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64872);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64838_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64838);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64836_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64836);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64837_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64837);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64835_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64835);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65001_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65001);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65000_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65000);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64998_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64998);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64834_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64834);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64874_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64874);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64993_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64993);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65003_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65003);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65002_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65002);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036549_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036549);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036550_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036550);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036558_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036558);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036557_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036557);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65018_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65018);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64787_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64787);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64995_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64995);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64997_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64997);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64873_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64873);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65019_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65019);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65004_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65004);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65008_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65008);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64884_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64884);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65022_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65022);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65023_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65023);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65011_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65011);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64839_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64839);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64885_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64885);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64844_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64844);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64842_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64842);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64843_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64843);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64841_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64841);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65013_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65013);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65012_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65012);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65010_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65010);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64840_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64840);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64916_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64916);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65005_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65005);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65015_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65015);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65014_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65014);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64863_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64863);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036551_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036551);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036552_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036552);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036560_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036560);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036559_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036559);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64788_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64788);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65007_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65007);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65009_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65009);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64890_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64890);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64896_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64896);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64910_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64910);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64911_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64911);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64912_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64912);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64899_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64899);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64900_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64900);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036562_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036562);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64813_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64813);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64892_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64892);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64893_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64893);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64925_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64925);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64927_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64927);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64924_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64924);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64926_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64926);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64821_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64821);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64822_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64822);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64817_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64817);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64818_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64818);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64819_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64819);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64820_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64820);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64815_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64815);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64816_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64816);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64920_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64920);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64921_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64921);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64918_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64918);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64919_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64919);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64917_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64917);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64814_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64814);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64897_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64897);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64898_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64898);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036554_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036554);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64923_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64923);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64901_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64901);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64904_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64904);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64903_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64903);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64907_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64907);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64908_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64908);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64909_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64909);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64784_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64784);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64913_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64913);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64914_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64914);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64915_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64915);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64902_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64902);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64906_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64906);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64905_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64905);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64512_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64512);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64514_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64514);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64513_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64513);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64515_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64515);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64928_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64928);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64942_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64942);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64931_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64931);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64932_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64932);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64954_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64954);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036563_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036563);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64823_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64823);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64894_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64894);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64895_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64895);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64957_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64957);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64959_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64959);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64956_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64956);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64958_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64958);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64831_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64831);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64832_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64832);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64827_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64827);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64828_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64828);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64829_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64829);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64830_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64830);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64825_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64825);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64826_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64826);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64952_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64952);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64953_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64953);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64950_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64950);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64951_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64951);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64949_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64949);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64824_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64824);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64929_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64929);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036555_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036555);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036545_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036545);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036546_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036546);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036547_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036547);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036548_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036548);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65016_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65016);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64936_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64936);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64935_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64935);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64939_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64939);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64940_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64940);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64941_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64941);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64785_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64785);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64945_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64945);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65020_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65020);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65021_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65021);
    }

    #[inline]
    pub unsafe fn op_with_prefix_65017_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 65017);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64938_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64938);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64937_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64937);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64516_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64516);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64518_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64518);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64517_3(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<3>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64517);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64519_4(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<4>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64519);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64960_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64960);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64974_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64974);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64963_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64963);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64964_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64964);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64982_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64982);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64989_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64989);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64991_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64991);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64988_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64988);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64990_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64990);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64987_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64987);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64985_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64985);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64986_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64986);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64984_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64984);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64981_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64981);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64983_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64983);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64961_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64961);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036556_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036556);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64968_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64968);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64967_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64967);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64971_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64971);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64972_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64972);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64973_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64973);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64786_2(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<2>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64786);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64977_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64977);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64970_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64970);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64969_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64969);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64864_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64864);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64878_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64878);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64879_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64879);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64880_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64880);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64867_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64867);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64868_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64868);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64803_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64803);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64811_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64811);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64812_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64812);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64807_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64807);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64808_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64808);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64809_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64809);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64810_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64810);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64805_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64805);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64806_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64806);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64888_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64888);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64889_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64889);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64886_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64886);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64887_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64887);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64804_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64804);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64865_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64865);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64866_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64866);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036553_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036553);
    }

    #[inline]
    pub unsafe fn op_with_prefix_1036544_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 1036544);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64891_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64891);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64869_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64869);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64875_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64875);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64876_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64876);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64877_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64877);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64783_1(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64783);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64881_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64881);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64882_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64882);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64883_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64883);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64782_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64782);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64870_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64870);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64846_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64846);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64847_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64847);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64845_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64845);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64848_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64848);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64850_5_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<5, 5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64850);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64849_5_5(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64849);
    }

    #[inline]
    pub unsafe fn op_with_prefix_64851_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64851);
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_64531_2_2_2_2(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_wide_arithmetic.to_bool() {
            Self::GenerateI64(this, data);
            return;
        }
        Self::local_Generate_DataRange_ptr_3858_87919::<2>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64531);
        Self::ConsumeAndGenerate(
            this,
            base_VectorOf_T_256_28c37::<ValueType, 2>(BodyGen_wide_arithmetic_op_kReturns.p()),
            base_VectorOf_T_256_28c37::<ValueType, 1>(BodyGen_wide_arithmetic_op_64531_2_2_2_2_kWanted.p()),
            data,
        );
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_64533_2_2(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_wide_arithmetic.to_bool() {
            Self::GenerateI64(this, data);
            return;
        }
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64533);
        Self::ConsumeAndGenerate(
            this,
            base_VectorOf_T_256_28c37::<ValueType, 2>(BodyGen_wide_arithmetic_op_kReturns.p()),
            base_VectorOf_T_256_28c37::<ValueType, 1>(BodyGen_wide_arithmetic_op_64533_2_2_kWanted.p()),
            data,
        );
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_64534_2_2(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_wide_arithmetic.to_bool() {
            Self::GenerateI64(this, data);
            return;
        }
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 2>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64534);
        Self::ConsumeAndGenerate(
            this,
            base_VectorOf_T_256_28c37::<ValueType, 2>(BodyGen_wide_arithmetic_op_kReturns.p()),
            base_VectorOf_T_256_28c37::<ValueType, 1>(BodyGen_wide_arithmetic_op_64534_2_2_kWanted.p()),
            data,
        );
    }

    #[inline]
    pub unsafe fn wide_arithmetic_op_64532_2_2_2_2(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_wide_arithmetic.to_bool() {
            Self::GenerateI64(this, data);
            return;
        }
        Self::local_Generate_DataRange_ptr_3858_87919::<2>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64532);
        Self::ConsumeAndGenerate(
            this,
            base_VectorOf_T_256_28c37::<ValueType, 2>(BodyGen_wide_arithmetic_op_kReturns.p()),
            base_VectorOf_T_256_28c37::<ValueType, 1>(BodyGen_wide_arithmetic_op_64532_2_2_2_2_kWanted.p()),
            data,
        );
    }
}

pub static BodyGen_wide_arithmetic_op_kReturns: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static BodyGen_wide_arithmetic_op_64533_2_2_kWanted: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 12320 } }]);

pub static BodyGen_wide_arithmetic_op_64531_2_2_2_2_kWanted: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 12320 } }]);

pub static BodyGen_wide_arithmetic_op_64534_2_2_kWanted: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 12320 } }]);

pub static BodyGen_wide_arithmetic_op_64532_2_2_2_2_kWanted: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 12320 } }]);

impl BodyGen {
    #[inline]
    pub unsafe fn simd_const(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprS128Const);
        for _ in 0..kSimd128Size {
            WasmFunctionBuilder::EmitByte((*this).builder_, DataRange::getPseudoRandom_u8_1(data));
        }
    }

    #[inline]
    pub unsafe fn simd_lane_op_64799_4_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64799);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64800_4_5_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 3>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64800);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64801_2_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64801);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64802_2_5_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 4>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64802);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64792_8_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64792);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64793_8_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64793);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64794_8_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64794);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64795_4_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64795);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64796_4_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64796);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64797_2_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64797);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64798_2_5_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 2>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64798);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64789_16_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64789);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64790_16_5(this: *mut Self, data: *mut DataRange) {
        Self::Generate::<5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64790);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_op_64791_16_5_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 1>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64791);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64853_8_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64853, 64853>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64854_4_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64854, 64854>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64855_2_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64855, 64855>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64852_16_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64852, 64852>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64857_8_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64857, 64857>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 8) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64858_4_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64858, 64858>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 4) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64859_2_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64859, 64859>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 2) as u8);
    }

    #[inline]
    pub unsafe fn simd_lane_memop_64856_16_5(this: *mut Self, data: *mut DataRange) {
        // Simd load/store instructions that have a lane immediate.
        Self::memop::<64856, 64856>(this, data);
        WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 16) as u8);
    }

    #[inline]
    pub unsafe fn simd_shuffle(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<5, 5>(this, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprI8x16Shuffle);
        for _ in 0..kSimd128Size {
            WasmFunctionBuilder::EmitByte((*this).builder_, (DataRange::get_u8(data) as i32 % 32) as u8);
        }
    }

    #[inline]
    pub unsafe fn drop_(this: *mut Self, data: *mut DataRange) {
        let mut type_ = GetValueType(
            (*this).options_,
            data,
            vector_ModuleTypeIndex::size(&raw const (*this).function_types_)
                .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_))
                .wrapping_add(vector_ModuleTypeIndex::size((*this).arrays_)) as u32,
        );
        TypesFixer::FixupValueType((*this).types_fixer_, &raw mut type_);
        Self::Generate_ValueType(this, type_, data);
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
    }
}

pub type BodyGen_CallKind = u32;
impl BodyGen {
    pub const kCallDirect: BodyGen_CallKind = 0;
    pub const kCallIndirect: BodyGen_CallKind = 1;
    pub const kCallRef: BodyGen_CallKind = 2;

    #[inline]
    pub unsafe fn call_3(this: *mut Self, data: *mut DataRange) {
        let use_imported_call = !(*this).module_imports_.is_null()
            && !vector_ExportData::empty((*this).module_imports_)
            && DataRange::get_bool(data);
        if use_imported_call {
            Self::call_import(this, data, ValueType::Primitive(3));
        } else {
            Self::call(this, data, ValueType::Primitive(3), Self::kCallDirect);
        }
    }

    #[inline]
    pub unsafe fn call_4(this: *mut Self, data: *mut DataRange) {
        let use_imported_call = !(*this).module_imports_.is_null()
            && !vector_ExportData::empty((*this).module_imports_)
            && DataRange::get_bool(data);
        if use_imported_call {
            Self::call_import(this, data, ValueType::Primitive(4));
        } else {
            Self::call(this, data, ValueType::Primitive(4), Self::kCallDirect);
        }
    }

    #[inline]
    pub unsafe fn call_1(this: *mut Self, data: *mut DataRange) {
        let use_imported_call = !(*this).module_imports_.is_null()
            && !vector_ExportData::empty((*this).module_imports_)
            && DataRange::get_bool(data);
        if use_imported_call {
            Self::call_import(this, data, ValueType::Primitive(1));
        } else {
            Self::call(this, data, ValueType::Primitive(1), Self::kCallDirect);
        }
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self, data: *mut DataRange) {
        let use_imported_call = !(*this).module_imports_.is_null()
            && !vector_ExportData::empty((*this).module_imports_)
            && DataRange::get_bool(data);
        if use_imported_call {
            Self::call_import(this, data, ValueType::Primitive(2));
        } else {
            Self::call(this, data, ValueType::Primitive(2), Self::kCallDirect);
        }
    }

    #[inline]
    pub unsafe fn call_0(this: *mut Self, data: *mut DataRange) {
        let use_imported_call = !(*this).module_imports_.is_null()
            && !vector_ExportData::empty((*this).module_imports_)
            && DataRange::get_bool(data);
        if use_imported_call {
            Self::call_import(this, data, ValueType::Primitive(0));
        } else {
            Self::call(this, data, ValueType::Primitive(0), Self::kCallDirect);
        }
    }

    #[inline]
    pub unsafe fn call_indirect_3(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(3), Self::kCallIndirect);
    }

    #[inline]
    pub unsafe fn call_indirect_4(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(4), Self::kCallIndirect);
    }

    #[inline]
    pub unsafe fn call_indirect_1(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(1), Self::kCallIndirect);
    }

    #[inline]
    pub unsafe fn call_indirect_2(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(2), Self::kCallIndirect);
    }

    #[inline]
    pub unsafe fn call_indirect_0(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(0), Self::kCallIndirect);
    }

    #[inline]
    pub unsafe fn call_ref_3(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(3), Self::kCallRef);
    }

    #[inline]
    pub unsafe fn call_ref_4(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(4), Self::kCallRef);
    }

    #[inline]
    pub unsafe fn call_ref_1(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(1), Self::kCallRef);
    }

    #[inline]
    pub unsafe fn call_ref_2(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(2), Self::kCallRef);
    }

    #[inline]
    pub unsafe fn call_ref_0(this: *mut Self, data: *mut DataRange) {
        Self::call(this, data, ValueType::Primitive(0), Self::kCallRef);
    }

    #[inline]
    pub unsafe fn Convert(this: *mut Self, src: ValueType, dst: ValueType) {
        let idx = BodyGen_Convert_Lambda { _empty: 0 };
        let arr_idx = (BodyGen_Convert_Lambda::call(&raw const idx, dst) << 2)
            | BodyGen_Convert_Lambda::call(&raw const idx, src);
        WasmFunctionBuilder::Emit(
            (*this).builder_,
            *(BodyGen_Convert_kConvertOpcodes.p() as *const WasmOpcode).offset(arr_idx as isize),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_Convert_Lambda {
    pub _empty: u8,
}

impl BodyGen_Convert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, t: ValueType) -> i32 {
        match t.base.kind() {
            kI32 => 0,
            kI64 => 1,
            kF32 => 2,
            kF64 => 3,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub static BodyGen_Convert_kConvertOpcodes: rt::Const<[WasmOpcode; 16]> = rt::Const::new([
    kExprNop,
    kExprI32ConvertI64,
    kExprI32SConvertF32,
    kExprI32SConvertF64,
    kExprI64SConvertI32,
    kExprNop,
    kExprI64SConvertF32,
    kExprI64SConvertF64,
    kExprF32SConvertI32,
    kExprF32SConvertI64,
    kExprNop,
    kExprF32ConvertF64,
    kExprF64SConvertI32,
    kExprF64SConvertI64,
    kExprF64ConvertF32,
    kExprNop,
]);

impl BodyGen {
    #[inline]
    pub unsafe fn choose_function_table_index(this: *mut Self, data: *mut DataRange) -> i32 {
        let table_count = WasmModuleBuilder::NumTables(WasmFunctionBuilder::builder((*this).builder_));
        let start: i32 = rt::rem(DataRange::get_u8(data) as i32, table_count);
        for i in 0..table_count {
            let index: i32 = rt::rem(start.wrapping_add(i), table_count);
            if WasmModuleBuilder::GetTableType(WasmFunctionBuilder::builder((*this).builder_), index as u32)
                .base
                .is_reference_to(generic_kind::kFunc)
            {
                return index;
            }
        }
        rt::fatal!(V8_Fatal, c"No funcref table found; table index 0 is expected to be funcref")
    }

    #[inline]
    pub unsafe fn call_import(this: *mut Self, data: *mut DataRange, mut wanted_kind: ValueType) {
        if (*this).module_imports_.is_null() || vector_ExportData::empty((*this).module_imports_) {
            rt::fatal!(V8_Fatal, c"Cannot call random imported function without module imports.");
        }
        let random_byte = DataRange::get_u8(data);
        let func_index = rt::rem(random_byte as usize, vector_ExportData::size((*this).module_imports_)) as i32;
        let export_data =
            vector_ExportData::op_index((*this).module_imports_, func_index as usize) as *const ExportData;
        let sig = (*export_data).sig;
        // Generate arguments.
        let mut i: usize = 0;
        while i < Signature::<ValueType>::parameter_count(sig) {
            Self::Generate_ValueType(this, Signature::<ValueType>::GetParam(sig, i), data);
            i = i.wrapping_add(1);
        }
        // Emit call.
        // If the return types of the callee happen to match the return types of the
        // caller, generate a tail call.
        let use_return_call = random_byte > 127;
        if use_return_call
            && Signature::<ValueType>::returns(sig).op_eq_Vector_const_ValueType_ref(Signature::<ValueType>::returns(
                WasmFunctionBuilder::signature((*this).builder_),
            ))
        {
            WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprReturnCall, (*export_data).index);
        } else {
            WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprCallFunction, (*export_data).index);
        }
        if Signature::<ValueType>::return_count(sig) == 0 && !kWasmVoid.base.op_eq(wanted_kind) {
            // The call did not generate a value. Thus just generate it here.
            Self::Generate_ValueType(this, wanted_kind, data);
            return;
        }
        if kWasmVoid.base.op_eq(wanted_kind) {
            // The call did generate values, but we did not want one.
            let mut i: usize = 0;
            while i < Signature::<ValueType>::return_count(sig) {
                WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
                i = i.wrapping_add(1);
            }
            return;
        }
        let wanted_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(&raw mut wanted_kind, 1);
        Self::ConsumeAndGenerate(
            this,
            Signature::<ValueType>::returns(sig),
            wanted_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, data: *mut DataRange, mut wanted_kind: ValueType, call_kind: BodyGen_CallKind) {
        let random_byte = DataRange::get_u8(data);
        let func_index = rt::rem(random_byte as usize, vector_ModuleTypeIndex::size((*this).functions_)) as i32;
        let sig_index = *vector_ModuleTypeIndex::op_index_const((*this).functions_, func_index as usize);
        let sig =
            WasmModuleBuilder::GetSignature_ModuleTypeIndex(WasmFunctionBuilder::builder((*this).builder_), sig_index);
        // Generate arguments.
        let mut i: usize = 0;
        while i < Signature::<ValueType>::parameter_count(sig) {
            Self::Generate_ValueType(this, Signature::<ValueType>::GetParam(sig, i), data);
            i = i.wrapping_add(1);
        }
        // Emit call.
        // If the return types of the callee happen to match the return types of the
        // caller, generate a tail call.
        let use_return_call = random_byte > 127;
        if use_return_call
            && Signature::<ValueType>::returns(sig).op_eq_Vector_const_ValueType_ref(Signature::<ValueType>::returns(
                WasmFunctionBuilder::signature((*this).builder_),
            ))
        {
            if call_kind == Self::kCallDirect {
                WasmFunctionBuilder::EmitWithU32V(
                    (*this).builder_,
                    kExprReturnCall,
                    Self::NumImportedFunctions(this).wrapping_add(func_index) as u32,
                );
            } else if call_kind == Self::kCallIndirect {
                // This will not trap because table[func_index] always contains function
                // func_index.
                let table_index = Self::choose_function_table_index(this, data) as u32;
                if WasmModuleBuilder::IsTable64(WasmFunctionBuilder::builder((*this).builder_), table_index) {
                    WasmFunctionBuilder::EmitI64Const((*this).builder_, func_index as isize);
                } else {
                    WasmFunctionBuilder::EmitI32Const((*this).builder_, func_index);
                }
                WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex((*this).builder_, kExprReturnCallIndirect, sig_index);
                WasmFunctionBuilder::EmitByte((*this).builder_, table_index as u8);
            } else {
                Self::GenerateRef_HeapType(
                    this,
                    HeapType::Index(
                        sig_index,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kFunction,
                        kAnySubtype,
                    ),
                    data,
                    kNullable,
                );
                WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex((*this).builder_, kExprReturnCallRef, sig_index);
            }
            return;
        } else if call_kind == Self::kCallDirect {
            WasmFunctionBuilder::EmitWithU32V(
                (*this).builder_,
                kExprCallFunction,
                Self::NumImportedFunctions(this).wrapping_add(func_index) as u32,
            );
        } else if call_kind == Self::kCallIndirect {
            // This will not trap because table[func_index] always contains function
            // func_index.
            let table_index = Self::choose_function_table_index(this, data) as u32;
            if WasmModuleBuilder::IsTable64(WasmFunctionBuilder::builder((*this).builder_), table_index) {
                WasmFunctionBuilder::EmitI64Const((*this).builder_, func_index as isize);
            } else {
                WasmFunctionBuilder::EmitI32Const((*this).builder_, func_index);
            }
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex((*this).builder_, kExprCallIndirect, sig_index);
            WasmFunctionBuilder::EmitByte((*this).builder_, table_index as u8);
        } else {
            Self::GenerateRef_HeapType(
                this,
                HeapType::Index(
                    sig_index,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ref_type_kind::kFunction,
                    kAnySubtype,
                ),
                data,
                kNullable,
            );
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex((*this).builder_, kExprCallRef, sig_index);
        }
        if Signature::<ValueType>::return_count(sig) == 0 && !kWasmVoid.base.op_eq(wanted_kind) {
            // The call did not generate a value. Thus just generate it here.
            Self::Generate_ValueType(this, wanted_kind, data);
            return;
        }
        if kWasmVoid.base.op_eq(wanted_kind) {
            // The call did generate values, but we did not want one.
            let mut i: usize = 0;
            while i < Signature::<ValueType>::return_count(sig) {
                WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
                i = i.wrapping_add(1);
            }
            return;
        }
        let wanted_types = base_VectorOf_T_usize_249_a1b3f::<ValueType>(&raw mut wanted_kind, 1);
        Self::ConsumeAndGenerate(
            this,
            Signature::<ValueType>::returns(sig),
            wanted_types.to_Vector_const_ValueType_ValueType(),
            data,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_Var {
    pub index: u32,
    pub type_: ValueType,
}

impl BodyGen_Var {
    #[inline]
    pub unsafe fn new() -> Self { Self { index: 0, type_: kWasmVoid.base.to_ValueType() } }

    #[inline]
    pub unsafe fn new_u32(index: u32, type_: ValueType) -> Self { Self { index, type_ } }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { !kWasmVoid.base.op_eq(self.type_) }
}

impl BodyGen {
    #[inline]
    pub unsafe fn AsNullable(this: *mut Self, original: ValueType) -> ValueType {
        if !original.base.is_ref() {
            return original;
        }
        original.AsNullable(kNullable)
    }

    #[inline]
    pub unsafe fn GetRandomLocal(this: *mut Self, data: *mut DataRange, type_: ValueType) -> BodyGen_Var {
        let locals_count = Self::all_locals_count(this);
        if locals_count == 0 {
            return BodyGen_Var::new();
        }
        let start_index = rt::rem(DataRange::get_u8(data) as usize, locals_count) as u32;
        let mut index = start_index;
        // TODO(14034): Ideally we would check for subtyping here over type
        // equality, but we don't have a module.
        while !kWasmTop.base.op_eq(type_)
            && !Self::local_type(this, index).op_eq(type_)
            && !Self::AsNullable(this, Self::local_type(this, index)).op_eq(type_)
        {
            index = rt::rem(index.wrapping_add(1) as usize, locals_count) as u32;
            if index == start_index {
                return BodyGen_Var::new();
            }
        }
        BodyGen_Var::new_u32(index, Self::local_type(this, index))
    }

    #[inline]
    pub unsafe fn is_convertible_kind(kind: ValueKind) -> bool {
        kind == kI32 || kind == kI64 || kind == kF32 || kind == kF64
    }

    #[inline]
    pub unsafe fn get_local_3(this: *mut Self, data: *mut DataRange) { Self::local_op::<3>(this, data, kExprLocalGet); }

    #[inline]
    pub unsafe fn get_local_4(this: *mut Self, data: *mut DataRange) { Self::local_op::<4>(this, data, kExprLocalGet); }

    #[inline]
    pub unsafe fn get_local_1(this: *mut Self, data: *mut DataRange) { Self::local_op::<1>(this, data, kExprLocalGet); }

    #[inline]
    pub unsafe fn get_local_2(this: *mut Self, data: *mut DataRange) { Self::local_op::<2>(this, data, kExprLocalGet); }

    #[inline]
    pub unsafe fn set_local(this: *mut Self, data: *mut DataRange) { Self::local_op::<0>(this, data, kExprLocalSet); }

    #[inline]
    pub unsafe fn tee_local_3(this: *mut Self, data: *mut DataRange) { Self::local_op::<3>(this, data, kExprLocalTee); }

    #[inline]
    pub unsafe fn tee_local_4(this: *mut Self, data: *mut DataRange) { Self::local_op::<4>(this, data, kExprLocalTee); }

    #[inline]
    pub unsafe fn tee_local_1(this: *mut Self, data: *mut DataRange) { Self::local_op::<1>(this, data, kExprLocalTee); }

    #[inline]
    pub unsafe fn tee_local_2(this: *mut Self, data: *mut DataRange) { Self::local_op::<2>(this, data, kExprLocalTee); }

    /// Shifts the assigned values of some locals towards the start_local.
    /// Assuming 4 locals with index 0-3 of the same type and start_local with
    /// index 0, this emits e.g.:
    ///   local.set 0 (local.get 1)
    ///   local.set 1 (local.get 2)
    ///   local.set 2 (local.get 3)
    /// If this is executed in a loop, the value in local 3 will eventually end up
    /// in local 0, but only after multiple iterations of the loop.
    #[inline]
    pub unsafe fn shift_locals_to(this: *mut Self, data: *mut DataRange, start_local: BodyGen_Var) {
        let max_shift = (DataRange::get_u8(data) as i32 % 8).wrapping_add(2) as u32;
        let parts = start_local;
        let locals_count = Self::all_locals_count(this);
        let mut previous_index = parts.index;
        let mut index = parts.index;
        for _ in 0..max_shift {
            loop {
                index = rt::rem(index.wrapping_add(1) as usize, locals_count) as u32;
                if Self::local_type(this, index).op_eq(parts.type_) {
                    break;
                }
            }
            // Never emit more than one shift over all same-typed locals.
            // (In many cases we might end up with only one local with the same type.)
            if index == parts.index {
                break;
            }
            WasmFunctionBuilder::EmitGetLocal((*this).builder_, index);
            WasmFunctionBuilder::EmitSetLocal((*this).builder_, previous_index);
            previous_index = index;
        }
    }

    #[inline]
    pub unsafe fn shift_locals(this: *mut Self, data: *mut DataRange) {
        let local = Self::GetRandomLocal(this, data, kWasmTop.base.to_ValueType());
        if kWasmVoid.base.op_eq(local.type_) || (local.type_.base.is_non_nullable() && !(*this).locals_initialized_) {
            return;
        }
        Self::shift_locals_to(this, data, local);
    }

    #[inline]
    pub unsafe fn i32_const_1(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI32Const((*this).builder_, DataRange::local_getPseudoRandom_154_2f9b3::<1>(data));
    }

    #[inline]
    pub unsafe fn i32_const_2(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI32Const((*this).builder_, DataRange::local_getPseudoRandom_154_2f9b3::<2>(data));
    }

    #[inline]
    pub unsafe fn i32_const_3(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI32Const((*this).builder_, DataRange::local_getPseudoRandom_154_2f9b3::<3>(data));
    }

    #[inline]
    pub unsafe fn i32_const_4(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI32Const((*this).builder_, DataRange::local_getPseudoRandom_154_2f9b3::<4>(data));
    }

    #[inline]
    pub unsafe fn i64_const_1(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<1>(data));
    }

    #[inline]
    pub unsafe fn i64_const_2(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<2>(data));
    }

    #[inline]
    pub unsafe fn i64_const_3(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<3>(data));
    }

    #[inline]
    pub unsafe fn i64_const_4(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<4>(data));
    }

    #[inline]
    pub unsafe fn i64_const_5(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<5>(data));
    }

    #[inline]
    pub unsafe fn i64_const_6(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<6>(data));
    }

    #[inline]
    pub unsafe fn i64_const_7(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<7>(data));
    }

    #[inline]
    pub unsafe fn i64_const_8(this: *mut Self, data: *mut DataRange) {
        WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<8>(data));
    }

    #[inline]
    pub unsafe fn GetRandomGlobal(this: *mut Self, data: *mut DataRange, ensure_mutable: bool) -> BodyGen_Var {
        let index: u32 = if ensure_mutable {
            if vector_JsType::empty(&raw const (*this).mutable_globals_) {
                return BodyGen_Var::new();
            }
            *vector_JsType::op_index(
                &raw mut (*this).mutable_globals_,
                rt::rem(DataRange::get_u8(data) as usize, vector_JsType::size(&raw const (*this).mutable_globals_)),
            ) as u32
        } else {
            if vector_ValueType::empty(&raw const (*this).globals_) {
                return BodyGen_Var::new();
            }
            rt::rem(DataRange::get_u8(data) as usize, vector_ValueType::size(&raw const (*this).globals_)) as u32
        };
        let type_ = *vector_ValueType::op_index(&raw mut (*this).globals_, index as usize);
        BodyGen_Var::new_u32(index, type_)
    }

    #[inline]
    pub unsafe fn get_global_3(this: *mut Self, data: *mut DataRange) { Self::global_op::<3, 3>(this, data); }

    #[inline]
    pub unsafe fn get_global_4(this: *mut Self, data: *mut DataRange) { Self::global_op::<4, 4>(this, data); }

    #[inline]
    pub unsafe fn get_global_1(this: *mut Self, data: *mut DataRange) { Self::global_op::<1, 1>(this, data); }

    #[inline]
    pub unsafe fn get_global_2(this: *mut Self, data: *mut DataRange) { Self::global_op::<2, 2>(this, data); }

    #[inline]
    pub unsafe fn select_with_type_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<3, 3, 1>(this, data);
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::EmitWithU8U8(
            (*this).builder_,
            kExprSelectWithType,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::Primitive(3).base),
        );
    }

    #[inline]
    pub unsafe fn select_with_type_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<4, 4, 1>(this, data);
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::EmitWithU8U8(
            (*this).builder_,
            kExprSelectWithType,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::Primitive(4).base),
        );
    }

    #[inline]
    pub unsafe fn select_with_type_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<1, 1, 1>(this, data);
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::EmitWithU8U8(
            (*this).builder_,
            kExprSelectWithType,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::Primitive(1).base),
        );
    }

    #[inline]
    pub unsafe fn select_with_type_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<2, 2, 1>(this, data);
        // num_types is always 1.
        let num_types: u8 = 1;
        WasmFunctionBuilder::EmitWithU8U8(
            (*this).builder_,
            kExprSelectWithType,
            num_types,
            ValueTypeBase::value_type_code(&ValueType::Primitive(2).base),
        );
    }

    #[inline]
    pub unsafe fn set_global(this: *mut Self, data: *mut DataRange) { Self::global_op::<0, 0>(this, data); }

    #[inline]
    pub unsafe fn throw_or_rethrow(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_legacy_eh.to_bool() {
            return;
        }
        let rethrow = DataRange::get_bool(data);
        if rethrow && !vector_i32::empty(&raw const (*this).catch_blocks_) {
            let control_depth = vector_vector_ValueType::size(&raw const (*this).blocks_).wrapping_sub(1) as i32;
            let catch_index: i32 =
                rt::rem(DataRange::get_u8(data) as i32, vector_i32::size(&raw const (*this).catch_blocks_) as i32);
            WasmFunctionBuilder::EmitWithU32V(
                (*this).builder_,
                kExprRethrow,
                control_depth.wrapping_sub(*vector_i32::op_index(&raw mut (*this).catch_blocks_, catch_index as usize))
                    as u32,
            );
        } else {
            let tag: i32 = rt::rem(
                DataRange::get_u8(data) as i32,
                WasmModuleBuilder::NumTags(WasmFunctionBuilder::builder((*this).builder_)),
            );
            let exception_sig = WasmModuleBuilder::GetTagType(WasmFunctionBuilder::builder((*this).builder_), tag);
            Self::Generate_Vector_const_ValueType(this, Signature::<ValueType>::parameters(exception_sig), data);
            WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprThrow, tag as u32);
        }
    }

    #[inline]
    pub unsafe fn sequence_3_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<3, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_4_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<4, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_1_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<1, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_2_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<2, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_3_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<0, 3, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_3(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<0, 3>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_4_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<0, 4, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_4(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<0, 4>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_1_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<0, 1, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_1(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<0, 1>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_2_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_bca63::<0, 2, 0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_2(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<0, 2>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_0_0_0_0_0_0_0(this: *mut Self, data: *mut DataRange) {
        Self::Generate_0_0_0_0_0_0_0_0(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_0_0_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_87919::<0>(this, data);
    }

    #[inline]
    pub unsafe fn sequence_0_0(this: *mut Self, data: *mut DataRange) {
        Self::local_Generate_DataRange_ptr_3858_54e9d::<0, 0>(this, data);
    }

    #[inline]
    pub unsafe fn memory_size(this: *mut Self, data: *mut DataRange) {
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        WasmFunctionBuilder::EmitWithU8((*this).builder_, kExprMemorySize, memory_index);
        // The `memory_size` returns an I32. However, `kExprMemorySize` for memory64
        // returns an I64, so we should convert it.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            WasmFunctionBuilder::Emit((*this).builder_, kExprI32ConvertI64);
        }
    }

    #[inline]
    pub unsafe fn grow_memory(this: *mut Self, data: *mut DataRange) {
        let memory_index = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumMemories(WasmFunctionBuilder::builder((*this).builder_)),
        ) as u8;
        // Generate the index and the arguments, if any.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            Self::Generate::<2>(this, data);
        } else {
            Self::Generate::<1>(this, data);
        }
        WasmFunctionBuilder::EmitWithU8((*this).builder_, kExprMemoryGrow, memory_index);
        // The `grow_memory` returns an I32. However, `kExprMemoryGrow` for memory64
        // returns an I64, so we should convert it.
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder((*this).builder_), memory_index as u32) {
            WasmFunctionBuilder::Emit((*this).builder_, kExprI32ConvertI64);
        }
    }

    #[inline]
    pub unsafe fn ref_null(this: *mut Self, type_: HeapType, data: *mut DataRange) {
        WasmFunctionBuilder::Emit((*this).builder_, kExprRefNull);
        WasmFunctionBuilder::EmitHeapType((*this).builder_, type_);
    }

    #[inline]
    pub unsafe fn get_local_ref(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let local = Self::GetRandomLocal(this, data, ValueType::RefMaybeNull(type_, nullable));
        if local.is_valid() && (local.type_.base.is_nullable() || (*this).locals_initialized_) {
            // With a small chance don't only get the local but first "shift" local
            // values around. This creates more interesting patterns for the typed
            // optimizations.
            if DataRange::get_u8(data) as i32 % 8 == 1 {
                Self::shift_locals_to(this, data, local);
            }
            WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprLocalGet, local.index);
            return true;
        }
        false
    }

    pub unsafe fn get_local_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::get_local_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn new_object(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let index = type_.ref_index();
        let new_default = DataRange::get_bool(data);
        let mbuilder = WasmFunctionBuilder::builder((*this).builder_);
        if WasmModuleBuilder::IsStructType_ModuleTypeIndex(mbuilder, index) {
            let struct_gen = WasmModuleBuilder::GetStructType_ModuleTypeIndex(mbuilder, index);
            let field_count = StructTypeBase::field_count(struct_gen as *const StructTypeBase) as i32;
            let can_be_defaultable = __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_86c37(
                StructType::fields(struct_gen).base_begin_const_9c209(),
                StructType::fields(struct_gen).base_end_const_3780d(),
                BodyGen_new_object_Lambda { _empty: 0 },
            );
            let has_descriptor = WasmModuleBuilder::HasDescriptor(mbuilder, index);
            let opcode: WasmOpcode;
            if new_default && can_be_defaultable {
                opcode = if has_descriptor { kExprStructNewDefaultDesc } else { kExprStructNewDefault };
            } else {
                opcode = if has_descriptor { kExprStructNewDesc } else { kExprStructNew };
                for i in 0..field_count {
                    Self::Generate_ValueType(this, StructType::field(struct_gen, i as u32).Unpacked(), data);
                }
            }
            if has_descriptor {
                let descriptor = WasmModuleBuilder::GetDescriptor(mbuilder, index);
                Self::GenerateRef_HeapType(
                    this,
                    HeapType::Index(
                        descriptor,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kStruct,
                        kAnySubtype,
                    )
                    .AsExact(kExact),
                    data,
                    kNonNullable,
                );
            }
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, opcode);
            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
        } else if WasmModuleBuilder::IsArrayType_ModuleTypeIndex(mbuilder, index) {
            let element_type = (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(mbuilder, index)).element_type();
            let can_be_defaultable = element_type.base.is_defaultable();
            let mut array_new_op: [WasmOpcode; 5] = [
                kExprArrayNew,
                kExprArrayNewFixed,
                kExprArrayNewData,
                kExprArrayNewElem,
                /* default op has to be at the end of the list. */ kExprArrayNewDefault,
            ];
            let mut op_size: usize = rt::len(&raw const array_new_op);
            if !can_be_defaultable {
                op_size = op_size.wrapping_sub(1);
            }
            let on_1 =
                *(&raw mut array_new_op as *mut WasmOpcode).add(rt::rem(DataRange::get_u8(data) as usize, op_size));
            match on_1 {
                kExprArrayNewElem | kExprArrayNewData | kExprArrayNew => 'switch: {
                    if matches!(on_1, kExprArrayNewElem | kExprArrayNewData) {
                        // This is more restrictive than it has to be.
                        // TODO(14034): Also support nonnullable and non-index reference
                        // types.
                        if element_type.base.has_index() && element_type.base.is_nullable() {
                            // Add a new element segment with the corresponding type.
                            let element_segment = GenerateRefTypeElementSegment(data, mbuilder, element_type);
                            // Generate offset, length.
                            // TODO(14034): Change the distribution here to make it more likely
                            // that the numbers are in range.
                            Self::Generate_initializer_list_ValueTypeBase(
                                this,
                                initializer_list::<ValueTypeBase> {
                                    __begin_: &[kWasmI32.base, kWasmI32.base] as *const [ValueTypeBase; 2]
                                        as *const ValueTypeBase,
                                    __size_: 2,
                                },
                                data,
                            );
                            // Generate array.new_elem instruction.
                            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayNewElem);
                            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                            WasmFunctionBuilder::EmitU32V((*this).builder_, element_segment);
                            break 'switch;
                        } else if !element_type.base.is_ref() {
                            // Lazily create a data segment if the module doesn't have one yet.
                            if WasmModuleBuilder::NumDataSegments(mbuilder) == 0 {
                                GeneratePassiveDataSegment(data, mbuilder);
                            }
                            let data_index: i32 =
                                rt::rem(DataRange::get_u8(data) as i32, WasmModuleBuilder::NumDataSegments(mbuilder));
                            // Generate offset, length.
                            Self::Generate_initializer_list_ValueTypeBase(
                                this,
                                initializer_list::<ValueTypeBase> {
                                    __begin_: &[kWasmI32.base, kWasmI32.base] as *const [ValueTypeBase; 2]
                                        as *const ValueTypeBase,
                                    __size_: 2,
                                },
                                data,
                            );
                            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayNewData);
                            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                            WasmFunctionBuilder::EmitU32V((*this).builder_, data_index as u32);
                            break 'switch;
                        }
                    }
                    Self::Generate_ValueType(this, element_type.Unpacked(), data);
                    Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
                    WasmFunctionBuilder::EmitI32Const((*this).builder_, kMaxArraySize);
                    WasmFunctionBuilder::Emit((*this).builder_, kExprI32RemS);
                    WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayNew);
                    WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                }
                kExprArrayNewFixed => {
                    let element_count = (DataRange::get_u8(data) as usize).min(DataRange::size(data));
                    for _ in 0..element_count {
                        Self::Generate_ValueType(this, element_type.Unpacked(), data);
                    }
                    WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayNewFixed);
                    WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                    WasmFunctionBuilder::EmitU32V((*this).builder_, element_count as u32);
                }
                kExprArrayNewDefault => {
                    Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
                    WasmFunctionBuilder::EmitI32Const((*this).builder_, kMaxArraySize);
                    WasmFunctionBuilder::Emit((*this).builder_, kExprI32RemS);
                    WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayNewDefault);
                    WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"Unimplemented opcode");
                }
            }
        } else {
            rt::check!(
                WasmModuleBuilder::IsSignature_ModuleTypeIndex(mbuilder, index),
                V8_Fatal,
                c"mbuilder->IsSignature(index)"
            );
            // Map the type index to a function index.
            // TODO(14034): Consider choosing a random function from among those
            // matching the signature (including function subtyping?).
            let mut declared_func_index = index.base.index.wrapping_sub(
                vector_ModuleTypeIndex::size((*this).arrays_)
                    .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_)) as u32,
            );
            let num_functions = WasmModuleBuilder::NumDeclaredFunctions(mbuilder) as usize;
            let sig = WasmModuleBuilder::GetSignature_ModuleTypeIndex(mbuilder, index);
            for _ in 0..num_functions {
                if sig == WasmFunctionBuilder::signature(WasmModuleBuilder::GetFunction(mbuilder, declared_func_index))
                {
                    let absolute_func_index =
                        (Self::NumImportedFunctions(this) as u32).wrapping_add(declared_func_index);
                    WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprRefFunc, absolute_func_index);
                    return true;
                }
                declared_func_index = rt::rem(declared_func_index.wrapping_add(1) as usize, num_functions) as u32;
            }
            // We did not find a function matching the requested signature.
            WasmFunctionBuilder::EmitWithI32V((*this).builder_, kExprRefNull, index.base.index as i32);
            if !nullable {
                WasmFunctionBuilder::Emit((*this).builder_, kExprRefAsNonNull);
            }
        }
        true
    }

    pub unsafe fn new_object_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::new_object(p0, rt::same_bytes(p1), p2, p3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_new_object_Lambda {
    pub _empty: u8,
}

impl BodyGen_new_object_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: ValueType) -> bool { type_.base.is_defaultable() }
}

impl BodyGen {
    #[inline]
    pub unsafe fn table_op(
        this: *mut Self,
        index: u32,
        types: *mut vector_ValueType,
        data: *mut DataRange,
        opcode: WasmOpcode,
    ) {
        let mut i: usize = 0;
        while i < vector_ValueType::size(types) {
            // When passing the reftype by default kWasmFuncRef is used.
            // Then the type is changed according to its table type.
            if kWasmFuncRef.base.op_eq(*vector_ValueType::op_index(types, i)) {
                *vector_ValueType::op_index(types, i) =
                    WasmModuleBuilder::GetTableType(WasmFunctionBuilder::builder((*this).builder_), index);
            }
            i = i.wrapping_add(1);
        }
        Self::Generate_Vector_const_ValueType(
            this,
            base_VectorOf_T_256_c0fd9::<ValueType>(types).to_Vector_const_ValueType_ValueType(),
            data,
        );
        if opcode == kExprTableSet {
            WasmFunctionBuilder::Emit((*this).builder_, opcode);
        } else {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, opcode);
        }
        WasmFunctionBuilder::EmitU32V((*this).builder_, index);
        // The `table_size` and `table_grow` should return an I32. However, the Wasm
        // instruction for table64 returns an I64, so it should be converted.
        if (opcode == kExprTableSize || opcode == kExprTableGrow)
            && WasmModuleBuilder::IsTable64(WasmFunctionBuilder::builder((*this).builder_), index)
        {
            WasmFunctionBuilder::Emit((*this).builder_, kExprI32ConvertI64);
        }
    }

    #[inline]
    pub unsafe fn table_address_type(this: *mut Self, table_index: i32) -> ValueType {
        (if WasmModuleBuilder::IsTable64(WasmFunctionBuilder::builder((*this).builder_), table_index as u32) {
            kWasmI64
        } else {
            kWasmI32
        })
        .to_ValueType()
    }

    #[inline]
    pub unsafe fn select_random_table(this: *mut Self, data: *mut DataRange) -> pair<i32, ValueType> {
        let num_tables = WasmModuleBuilder::NumTables(WasmFunctionBuilder::builder((*this).builder_));
        let index: i32 = rt::rem(DataRange::get_u8(data) as i32, num_tables);
        let address_type = Self::table_address_type(this, index);
        pair::<i32, ValueType>::__Cr_new_T_T_155_a811d(index, address_type)
    }

    #[inline]
    pub unsafe fn table_get(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        let table_count = WasmModuleBuilder::NumTables(WasmFunctionBuilder::builder((*this).builder_));
        let mut table = ZoneVector::<u32>::new(WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder_)));
        for i in 0..table_count {
            if WasmModuleBuilder::GetTableType(WasmFunctionBuilder::builder((*this).builder_), i as u32)
                .op_eq(needed_type)
            {
                ZoneVector::<u32>::internal_push_back_T_ed28d(&raw mut table, &mut (i as u32));
            }
        }
        if ZoneVector::<u32>::empty(&raw const table) {
            return false;
        }
        let table_index = *ZoneVector::<u32>::op_index(
            &raw mut table,
            rt::rem(DataRange::get_u8(data) as i32, ZoneVector::<u32>::size(&raw const table) as i32) as usize,
        ) as i32;
        let address_type = Self::table_address_type(this, table_index);
        Self::Generate_ValueType(this, address_type, data);
        WasmFunctionBuilder::Emit((*this).builder_, kExprTableGet);
        WasmFunctionBuilder::EmitU32V((*this).builder_, table_index as u32);
        true
    }

    pub unsafe fn table_get_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::table_get(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn table_set(this: *mut Self, data: *mut DataRange) {
        let mut parts = Self::select_random_table(this, data);
        let table_index = __Cr_get_T_610_8d36b::<i32, ValueType>(&raw mut parts);
        let address_type = __Cr_get_T_610_04e97::<i32, ValueType>(&raw mut parts);
        {
            let mut t_2 = rt::room!([ValueType; 2]);
            rt::temp!(t_1, vector_ValueType);
            Self::table_op(
                this,
                *table_index as u32,
                {
                    vector_ValueType::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<ValueType> {
                            __begin_: {
                                t_2 = [*address_type, kWasmFuncRef.base.to_ValueType()];
                                &raw const t_2
                            } as *const ValueType,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
                data,
                kExprTableSet,
            );
        }
    }

    #[inline]
    pub unsafe fn table_size(this: *mut Self, data: *mut DataRange) {
        let mut parts = Self::select_random_table(this, data);
        let table_index = __Cr_get_T_610_8d36b::<i32, ValueType>(&raw mut parts);
        Self::table_op(this, *table_index as u32, &mut rt::scoped(vector_ValueType::new()).0, data, kExprTableSize);
    }

    #[inline]
    pub unsafe fn table_grow(this: *mut Self, data: *mut DataRange) {
        let mut parts = Self::select_random_table(this, data);
        let table_index = __Cr_get_T_610_8d36b::<i32, ValueType>(&raw mut parts);
        let address_type = __Cr_get_T_610_04e97::<i32, ValueType>(&raw mut parts);
        {
            let mut t_2 = rt::room!([ValueType; 2]);
            rt::temp!(t_1, vector_ValueType);
            Self::table_op(
                this,
                *table_index as u32,
                {
                    vector_ValueType::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<ValueType> {
                            __begin_: {
                                t_2 = [kWasmFuncRef.base.to_ValueType(), *address_type];
                                &raw const t_2
                            } as *const ValueType,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
                data,
                kExprTableGrow,
            );
        }
    }

    #[inline]
    pub unsafe fn table_fill(this: *mut Self, data: *mut DataRange) {
        let mut parts = Self::select_random_table(this, data);
        let table_index = __Cr_get_T_610_8d36b::<i32, ValueType>(&raw mut parts);
        let address_type = __Cr_get_T_610_04e97::<i32, ValueType>(&raw mut parts);
        {
            let mut t_2 = rt::room!([ValueType; 3]);
            rt::temp!(t_1, vector_ValueType);
            Self::table_op(
                this,
                *table_index as u32,
                {
                    vector_ValueType::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<ValueType> {
                            __begin_: {
                                t_2 = [*address_type, kWasmFuncRef.base.to_ValueType(), *address_type];
                                &raw const t_2
                            } as *const ValueType,
                            __size_: 3,
                        },
                    );
                    t_1.live()
                },
                data,
                kExprTableFill,
            );
        }
    }

    #[inline]
    pub unsafe fn table_copy(this: *mut Self, data: *mut DataRange) {
        let needed_type =
            (*if DataRange::get_bool(data) { kWasmFuncRef_.p() } else { kWasmExternRef_.p() }).base.to_ValueType();
        let table_count = WasmModuleBuilder::NumTables(WasmFunctionBuilder::builder((*this).builder_));
        let mut table = ZoneVector::<u32>::new(WasmModuleBuilder::zone(WasmFunctionBuilder::builder((*this).builder_)));
        for i in 0..table_count {
            if WasmModuleBuilder::GetTableType(WasmFunctionBuilder::builder((*this).builder_), i as u32)
                .op_eq(needed_type)
            {
                ZoneVector::<u32>::internal_push_back_T_ed28d(&raw mut table, &mut (i as u32));
            }
        }
        if ZoneVector::<u32>::empty(&raw const table) {
            return;
        }
        let first_index: i32 =
            rt::rem(DataRange::get_u8(data) as i32, ZoneVector::<u32>::size(&raw const table) as i32);
        let second_index: i32 =
            rt::rem(DataRange::get_u8(data) as i32, ZoneVector::<u32>::size(&raw const table) as i32);
        let first_addrtype =
            Self::table_address_type(this, *ZoneVector::<u32>::op_index(&raw mut table, first_index as usize) as i32);
        let second_addrtype =
            Self::table_address_type(this, *ZoneVector::<u32>::op_index(&raw mut table, second_index as usize) as i32);
        let result_addrtype: ValueType =
            if kWasmI32.op_eq(first_addrtype) { kWasmI32.to_ValueType() } else { second_addrtype };
        Self::Generate_ValueType(this, first_addrtype, data);
        Self::Generate_ValueType(this, second_addrtype, data);
        Self::Generate_ValueType(this, result_addrtype, data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprTableCopy);
        WasmFunctionBuilder::EmitU32V(
            (*this).builder_,
            *ZoneVector::<u32>::op_index(&raw mut table, first_index as usize),
        );
        WasmFunctionBuilder::EmitU32V(
            (*this).builder_,
            *ZoneVector::<u32>::op_index(&raw mut table, second_index as usize),
        );
    }

    #[inline]
    pub unsafe fn find_suitable_array(
        this: *mut Self,
        value_type: ValueType,
        allow_packed: bool,
        data: *mut DataRange,
    ) -> __Cr_optional_15d95<ModuleTypeIndex> {
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut array_indices = ZoneVector::<ModuleTypeIndex>::new(WasmModuleBuilder::zone(builder));
        for i in rt::values(
            vector_ModuleTypeIndex::begin_const((*this).arrays_).__i_,
            vector_ModuleTypeIndex::end_const((*this).arrays_).__i_,
        ) {
            let result_type: ValueType = if allow_packed {
                (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, i)).element_type().Unpacked()
            } else {
                (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, i)).element_type()
            };
            if result_type.op_eq(value_type) {
                ZoneVector::<ModuleTypeIndex>::internal_push_back_T_8c5cf(&raw mut array_indices, &raw const i);
            }
        }
        if ZoneVector::<ModuleTypeIndex>::empty(&raw const array_indices) {
            return __Cr_optional_15d95::<ModuleTypeIndex>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<ModuleTypeIndex>::size(&raw const array_indices) as i32,
        );
        __Cr_optional_15d95::<ModuleTypeIndex>::__Cr_new_T_389_124fd(*ZoneVector::<ModuleTypeIndex>::op_index(
            &raw mut array_indices,
            index as usize,
        ))
    }

    #[inline]
    pub unsafe fn array_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut matching_array = Self::find_suitable_array(this, value_type, true, data);
        if !matching_array.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let array_index = *__Cr_optional_15d95::<ModuleTypeIndex>::__Cr_op_deref_67575(&raw mut matching_array);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                array_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        if (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, array_index)).element_type().base.is_packed() {
            WasmFunctionBuilder::EmitWithPrefix(
                (*this).builder_,
                if DataRange::get_bool(data) { kExprArrayGetS } else { kExprArrayGetU },
            );
        } else {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayGet);
        }
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index);
        true
    }

    #[inline]
    pub unsafe fn array_get_3(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::Primitive(3), data);
        if !got_array_value {
            Self::Generate::<3>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_4(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::Primitive(4), data);
        if !got_array_value {
            Self::Generate::<4>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_1(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::Primitive(1), data);
        if !got_array_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_2(this: *mut Self, data: *mut DataRange) {
        let got_array_value = Self::array_get_helper(this, ValueType::Primitive(2), data);
        if !got_array_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_get_ref(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::array_get_helper(this, needed_type, data)
    }

    pub unsafe fn array_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::array_get_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn array_atomic_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            return false;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut matching_array = Self::find_suitable_array(this, value_type, true, data);
        if !matching_array.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let array_index = *__Cr_optional_15d95::<ModuleTypeIndex>::__Cr_op_deref_67575(&raw mut matching_array);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                array_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        if (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, array_index)).element_type().base.is_packed() {
            WasmFunctionBuilder::EmitWithPrefix(
                (*this).builder_,
                if DataRange::get_bool(data) { kExprArrayAtomicGetS } else { kExprArrayAtomicGetU },
            );
        } else {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayAtomicGet);
        }
        WasmFunctionBuilder::EmitByte(
            (*this).builder_,
            if DataRange::get_bool(data) { kAtomicSeqCst } else { kAtomicAcqRel },
        );
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index);
        true
    }

    #[inline]
    pub unsafe fn array_atomic_get_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).op_eq(kWasmAnyRef.to_HeapType()) {
            // array.atomic.get is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::array_atomic_get_helper(this, needed_type, data)
    }

    pub unsafe fn array_atomic_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::array_atomic_get_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_helper(
        this: *mut Self,
        opcode: WasmOpcode,
        value_type: ValueType,
        data: *mut DataRange,
    ) -> bool {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            return false;
        }
        let mut matching_array = Self::find_suitable_array(this, value_type, false, data);
        if !matching_array.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let array_index = *__Cr_optional_15d95::<ModuleTypeIndex>::__Cr_op_deref_67575(&raw mut matching_array);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                array_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::Generate_ValueType(this, value_type, data);
        if opcode == kExprArrayAtomicCompareExchange {
            Self::Generate_ValueType(this, value_type, data);
        }
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, opcode);
        WasmFunctionBuilder::EmitByte(
            (*this).builder_,
            if DataRange::get_bool(data) { kAtomicSeqCst } else { kAtomicAcqRel },
        );
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index);
        true
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65131_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65131, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65131_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65131, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65133_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65133, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65133_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65133, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65137_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65137, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65137_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65137, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65136_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65136, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65136_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65136, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65134_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65134, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65134_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65134, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65132_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65132, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65132_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65132, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65135_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65135, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_op_65135_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::array_atomic_rmw_helper(this, 65135, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_xchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).op_eq(kWasmAnyRef.to_HeapType()) {
            // array.atomic.rmw.xchg is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::array_atomic_rmw_helper(this, kExprArrayAtomicExchange, needed_type, data)
    }

    pub unsafe fn array_atomic_rmw_xchg_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::array_atomic_rmw_xchg_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn array_atomic_rmw_cmpxchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).op_eq(kWasmEqRef.to_HeapType()) {
            // array.atomic.rmw.cmpxchg is only valid on subtypes of eqref.
            return false;
        }
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::array_atomic_rmw_helper(this, kExprArrayAtomicCompareExchange, needed_type, data)
    }

    pub unsafe fn array_atomic_rmw_cmpxchg_ref_plain(
        p0: *mut Self,
        p1: u32,
        p2: *mut DataRange,
        p3: Nullability,
    ) -> bool {
        Self::array_atomic_rmw_cmpxchg_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn i31_get(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmI31Ref.to_HeapType(), data, kNullable);
        if DataRange::get_bool(data) {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprI31GetS);
        } else {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprI31GetU);
        }
    }

    #[inline]
    pub unsafe fn array_len(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmArrayRef.to_HeapType(), data, kNullable);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayLen);
    }

    #[inline]
    pub unsafe fn array_copy(this: *mut Self, data: *mut DataRange) {
        // TODO(14034): The source element type only has to be a subtype of the
        // destination element type. Currently this only generates copy from same
        // typed arrays.
        let array_index = *vector_ModuleTypeIndex::op_index_const(
            (*this).arrays_,
            rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).arrays_)),
        );
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                array_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        ); // destination
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data); // destination index
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                array_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        ); // source
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data); // source index
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data); // length
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayCopy);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index); // destination array type index
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index); // source array type index
    }

    #[inline]
    pub unsafe fn array_fill(this: *mut Self, data: *mut DataRange) {
        let array_index = *vector_ModuleTypeIndex::op_index_const(
            (*this).arrays_,
            rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).arrays_)),
        );
        let element_type = (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(
            WasmFunctionBuilder::builder((*this).builder_),
            array_index,
        ))
        .element_type()
        .Unpacked();
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                array_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        ); // array
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data); // offset
        Self::Generate_ValueType(this, element_type, data); // value
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data); // length
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayFill);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index);
    }

    #[inline]
    pub unsafe fn array_init_data(this: *mut Self, data: *mut DataRange) {
        let array_index = *vector_ModuleTypeIndex::op_index_const(
            (*this).arrays_,
            rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).arrays_)),
        );
        let array_type = WasmModuleBuilder::GetArrayType_ModuleTypeIndex(
            WasmFunctionBuilder::builder((*this).builder_),
            array_index,
        );
        let element_type = (*array_type).element_type().Unpacked();
        if element_type.base.is_ref() {
            return;
        }
        if WasmModuleBuilder::NumDataSegments(WasmFunctionBuilder::builder((*this).builder_)) == 0 {
            GeneratePassiveDataSegment(data, WasmFunctionBuilder::builder((*this).builder_));
        }
        let data_index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            WasmModuleBuilder::NumDataSegments(WasmFunctionBuilder::builder((*this).builder_)),
        );
        // Generate array, index, data_offset, length.
        Self::Generate_initializer_list_ValueTypeBase(
            this,
            initializer_list::<ValueTypeBase> {
                __begin_: &[
                    ValueType::RefNull_ModuleTypeIndex(
                        array_index,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kArray,
                    )
                    .base,
                    kWasmI32.base,
                    kWasmI32.base,
                    kWasmI32.base,
                ] as *const [ValueTypeBase; 4] as *const ValueTypeBase,
                __size_: 4,
            },
            data,
        );
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayInitData);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, data_index as u32);
    }

    #[inline]
    pub unsafe fn array_init_elem(this: *mut Self, data: *mut DataRange) {
        let array_index = *vector_ModuleTypeIndex::op_index_const(
            (*this).arrays_,
            rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).arrays_)),
        );
        let array_type = WasmModuleBuilder::GetArrayType_ModuleTypeIndex(
            WasmFunctionBuilder::builder((*this).builder_),
            array_index,
        );
        let element_type = (*array_type).element_type().Unpacked();
        // This is more restrictive than it has to be.
        // TODO(14034): Also support nonnullable and non-index reference
        // types.
        if !element_type.base.has_index() || element_type.base.is_non_nullable() {
            return;
        }
        // Add a new element segment with the corresponding type.
        let element_segment =
            GenerateRefTypeElementSegment(data, WasmFunctionBuilder::builder((*this).builder_), element_type);
        // Generate array, index, elem_offset, length.
        // TODO(14034): Change the distribution here to make it more likely
        // that the numbers are in range.
        Self::Generate_initializer_list_ValueTypeBase(
            this,
            initializer_list::<ValueTypeBase> {
                __begin_: &[
                    ValueType::RefNull_ModuleTypeIndex(
                        array_index,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kArray,
                    )
                    .base,
                    kWasmI32.base,
                    kWasmI32.base,
                    kWasmI32.base,
                ] as *const [ValueTypeBase; 4] as *const ValueTypeBase,
                __size_: 4,
            },
            data,
        );
        // Generate array.new_elem instruction.
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayInitElem);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, array_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, element_segment);
    }

    #[inline]
    pub unsafe fn array_set(this: *mut Self, data: *mut DataRange) {
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut array_indices = ZoneVector::<ModuleTypeIndex>::new(WasmModuleBuilder::zone(builder));
        for i in rt::values(
            vector_ModuleTypeIndex::begin_const((*this).arrays_).__i_,
            vector_ModuleTypeIndex::end_const((*this).arrays_).__i_,
        ) {
            if (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, i)).base.mutability() {
                ZoneVector::<ModuleTypeIndex>::internal_push_back_T_8c5cf(&raw mut array_indices, &raw const i);
            }
        }
        if ZoneVector::<ModuleTypeIndex>::empty(&raw const array_indices) {
            return;
        }
        let index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<ModuleTypeIndex>::size(&raw const array_indices) as i32,
        );
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                *ZoneVector::<ModuleTypeIndex>::op_index(&raw mut array_indices, index as usize),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::Generate_ValueType(
            this,
            (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(
                builder,
                *ZoneVector::<ModuleTypeIndex>::op_index(&raw mut array_indices, index as usize),
            ))
            .element_type()
            .Unpacked(),
            data,
        );
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArraySet);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex(
            (*this).builder_,
            *ZoneVector::<ModuleTypeIndex>::op_index(&raw mut array_indices, index as usize),
        );
    }

    #[inline]
    pub unsafe fn array_atomic_set(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            return;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut array_indices = ZoneVector::<ModuleTypeIndex>::new(WasmModuleBuilder::zone(builder));
        for i in rt::values(
            vector_ModuleTypeIndex::begin_const((*this).arrays_).__i_,
            vector_ModuleTypeIndex::end_const((*this).arrays_).__i_,
        ) {
            let type_ = WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, i);
            let element_type = (*type_).element_type();
            if (*type_).base.mutability() {
                match element_type.base.kind() {
                    kI8 | kI16 | kI32 | kI64 => {
                        ZoneVector::<ModuleTypeIndex>::internal_push_back_T_8c5cf(&raw mut array_indices, &raw const i);
                    }
                    kRef | kRefNull => {
                        if Self::top_type(this, element_type.heap_type()).op_eq(kWasmAnyRef.to_HeapType()) {
                            ZoneVector::<ModuleTypeIndex>::internal_push_back_T_8c5cf(
                                &raw mut array_indices,
                                &raw const i,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
        if ZoneVector::<ModuleTypeIndex>::empty(&raw const array_indices) {
            return;
        }
        let index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector::<ModuleTypeIndex>::size(&raw const array_indices) as i32,
        );
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                *ZoneVector::<ModuleTypeIndex>::op_index(&raw mut array_indices, index as usize),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::Generate_ValueType(
            this,
            (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(
                builder,
                *ZoneVector::<ModuleTypeIndex>::op_index(&raw mut array_indices, index as usize),
            ))
            .element_type()
            .Unpacked(),
            data,
        );
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayAtomicSet);
        WasmFunctionBuilder::EmitByte(
            (*this).builder_,
            if DataRange::get_bool(data) { kAtomicSeqCst } else { kAtomicAcqRel },
        );
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex(
            (*this).builder_,
            *ZoneVector::<ModuleTypeIndex>::op_index(&raw mut array_indices, index as usize),
        );
    }

    #[inline]
    pub unsafe fn find_suitable_struct_and_field(
        this: *mut Self,
        value_type: ValueType,
        require_mutable: bool,
        data: *mut DataRange,
    ) -> optional_pair_ModuleTypeIndex_u32 {
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut matching_fields = ZoneVector_pair_ModuleTypeIndex_u32::new(WasmModuleBuilder::zone(builder));
        for mut i in rt::values(
            vector_ModuleTypeIndex::begin_const((*this).structs_).__i_,
            vector_ModuleTypeIndex::end_const((*this).structs_).__i_,
        ) {
            let struct_type = WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, i);
            let field_count = StructTypeBase::field_count(struct_type as *const StructTypeBase) as i32;
            let mut index: i32 = 0;
            while index < field_count {
                'next: {
                    // TODO(14034): This should be a subtype check!
                    if !StructType::field(struct_type, index as u32).op_eq(value_type) {
                        break 'next;
                    }
                    if require_mutable
                        && !StructTypeBase::mutability(struct_type as *const StructTypeBase, index as u32)
                    {
                        break 'next;
                    }
                    ZoneVector_pair_ModuleTypeIndex_u32::emplace_back_ModuleTypeIndex_ref_i32_ref(
                        &raw mut matching_fields,
                        &raw mut i,
                        &raw mut index,
                    );
                }
                index = index.wrapping_add(1);
            }
        }
        if ZoneVector_pair_ModuleTypeIndex_u32::empty(&raw const matching_fields) {
            return optional_pair_ModuleTypeIndex_u32::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        let mut index: i32 = rt::rem(
            DataRange::get_u8(data) as i32,
            ZoneVector_pair_ModuleTypeIndex_u32::size(&raw const matching_fields) as i32,
        );
        optional_pair_ModuleTypeIndex_u32::__Cr_new_T_389_979e9(*ZoneVector_pair_ModuleTypeIndex_u32::op_index(
            &raw mut matching_fields,
            index as usize,
        ))
    }

    #[inline]
    pub unsafe fn struct_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut field = Self::find_suitable_struct_and_field(this, value_type, false, data);
        if !field.__Cr_to_bool_const_d0cc5() {
            return false;
        }
        let parts =
            optional_pair_ModuleTypeIndex_u32::__Cr_op_deref_6bdcb(&raw mut field) as *const pair<ModuleTypeIndex, u32>;
        let struct_index = __Cr_get_T_604_b0417::<ModuleTypeIndex, u32>(parts);
        let field_index = __Cr_get_T_604_94f2d::<ModuleTypeIndex, u32>(parts);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                *struct_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        if StructType::field(WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, *struct_index), *field_index)
            .base
            .is_packed()
        {
            WasmFunctionBuilder::EmitWithPrefix(
                (*this).builder_,
                if DataRange::get_bool(data) { kExprStructGetS } else { kExprStructGetU },
            );
        } else {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprStructGet);
        }
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, *struct_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, *field_index);
        true
    }

    #[inline]
    pub unsafe fn struct_get_3(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::Primitive(3), data);
        if !got_struct_value {
            Self::Generate::<3>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_4(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::Primitive(4), data);
        if !got_struct_value {
            Self::Generate::<4>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_1(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::Primitive(1), data);
        if !got_struct_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_2(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_get_helper(this, ValueType::Primitive(2), data);
        if !got_struct_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_get_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::struct_get_helper(this, needed_type, data)
    }

    pub unsafe fn struct_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::struct_get_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn struct_atomic_get_helper(this: *mut Self, value_type: ValueType, data: *mut DataRange) -> bool {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            return false;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let mut field = Self::find_suitable_struct_and_field(this, value_type, false, data);
        if !field.__Cr_to_bool_const_d0cc5() {
            return false;
        }
        let parts =
            optional_pair_ModuleTypeIndex_u32::__Cr_op_deref_6bdcb(&raw mut field) as *const pair<ModuleTypeIndex, u32>;
        let struct_index = __Cr_get_T_604_b0417::<ModuleTypeIndex, u32>(parts);
        let field_index = __Cr_get_T_604_94f2d::<ModuleTypeIndex, u32>(parts);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                *struct_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        if StructType::field(WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, *struct_index), *field_index)
            .base
            .is_packed()
        {
            WasmFunctionBuilder::EmitWithPrefix(
                (*this).builder_,
                if DataRange::get_bool(data) { kExprStructAtomicGetS } else { kExprStructAtomicGetU },
            );
        } else {
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprStructAtomicGet);
        }
        WasmFunctionBuilder::EmitByte(
            (*this).builder_,
            if DataRange::get_bool(data) { kAtomicSeqCst } else { kAtomicAcqRel },
        );
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, *struct_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, *field_index);
        true
    }

    #[inline]
    pub unsafe fn struct_atomic_get_1(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_atomic_get_helper(this, ValueType::Primitive(1), data);
        if !got_struct_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_get_2(this: *mut Self, data: *mut DataRange) {
        let got_struct_value = Self::struct_atomic_get_helper(this, ValueType::Primitive(2), data);
        if !got_struct_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_get_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).op_eq(kWasmAnyRef.to_HeapType()) {
            // struct.atomic.get is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::struct_atomic_get_helper(this, needed_type, data)
    }

    pub unsafe fn struct_atomic_get_ref_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::struct_atomic_get_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_helper(
        this: *mut Self,
        opcode: WasmOpcode,
        value_type: ValueType,
        data: *mut DataRange,
    ) -> bool {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            return false;
        }
        let mut field = Self::find_suitable_struct_and_field(this, value_type, true, data);
        if !field.__Cr_to_bool_const_d0cc5() {
            return false;
        }
        let parts =
            optional_pair_ModuleTypeIndex_u32::__Cr_op_deref_6bdcb(&raw mut field) as *const pair<ModuleTypeIndex, u32>;
        let struct_index = __Cr_get_T_604_b0417::<ModuleTypeIndex, u32>(parts);
        let field_index = __Cr_get_T_604_94f2d::<ModuleTypeIndex, u32>(parts);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                *struct_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, value_type, data);
        if opcode == kExprStructAtomicCompareExchange {
            Self::Generate_ValueType(this, value_type, data);
        }
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, opcode);
        WasmFunctionBuilder::EmitByte(
            (*this).builder_,
            if DataRange::get_bool(data) { kAtomicSeqCst } else { kAtomicAcqRel },
        );
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, *struct_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, *field_index);
        true
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65120_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65120, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65120_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65120, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65122_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65122, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65122_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65122, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65126_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65126, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65126_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65126, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65125_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65125, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65125_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65125, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65123_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65123, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65123_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65123, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65121_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65121, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65121_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65121, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65124_1(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65124, ValueType::Primitive(1), data);
        if !got_value {
            Self::Generate::<1>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_op_65124_2(this: *mut Self, data: *mut DataRange) {
        let got_value = Self::struct_atomic_rmw_helper(this, 65124, ValueType::Primitive(2), data);
        if !got_value {
            Self::Generate::<2>(this, data);
        }
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_xchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).op_eq(kWasmAnyRef.to_HeapType()) {
            // struct.atomic.rmw.xchg is only valid on subtypes of anyref.
            return false;
        }
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::struct_atomic_rmw_helper(this, kExprStructAtomicExchange, needed_type, data)
    }

    pub unsafe fn struct_atomic_rmw_xchg_ref_plain(
        p0: *mut Self,
        p1: u32,
        p2: *mut DataRange,
        p3: Nullability,
    ) -> bool {
        Self::struct_atomic_rmw_xchg_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn struct_atomic_rmw_cmpxchg_ref(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !Self::top_type(this, type_).op_eq(kWasmEqRef.to_HeapType()) {
            // struct.atomic.rmw.cmpxchg is only valid on subtypes of eqref.
            return false;
        }
        let needed_type = ValueType::RefMaybeNull(type_, nullable);
        Self::struct_atomic_rmw_helper(this, kExprStructAtomicCompareExchange, needed_type, data)
    }

    pub unsafe fn struct_atomic_rmw_cmpxchg_ref_plain(
        p0: *mut Self,
        p1: u32,
        p2: *mut DataRange,
        p3: Nullability,
    ) -> bool {
        Self::struct_atomic_rmw_cmpxchg_ref(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn ref_cast(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let input_type = Self::top_type(this, type_);
        Self::GenerateRef_HeapType(this, input_type, data, kNullable);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, if nullable { kExprRefCastNull } else { kExprRefCast });
        WasmFunctionBuilder::EmitHeapType((*this).builder_, type_);
        // It always produces the desired result type.
        true
    }

    pub unsafe fn ref_cast_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::ref_cast(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn ref_cast_desc_eq(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !TypeDefinition::has_descriptor(WasmModuleBuilder::GetType_Unsafe(
            WasmFunctionBuilder::builder((*this).builder_),
            type_.ref_index(),
        )) {
            return false;
        }
        let input_type = Self::top_type(this, type_);
        Self::GenerateRef_HeapType(this, input_type, data, kNullable);
        let desc_type = HeapType::Index(
            (*WasmModuleBuilder::GetType_Unsafe(WasmFunctionBuilder::builder((*this).builder_), type_.ref_index()))
                .descriptor,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kStruct,
            kAnySubtype,
        )
        .AsExact(type_.base.exactness());
        Self::GenerateRef_HeapType(this, desc_type, data, kNonNullable);
        WasmFunctionBuilder::EmitWithPrefix(
            (*this).builder_,
            if nullable { kExprRefCastDescEqNull } else { kExprRefCastDescEq },
        );
        WasmFunctionBuilder::EmitHeapType((*this).builder_, type_);
        true
    }

    pub unsafe fn ref_cast_desc_eq_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::ref_cast_desc_eq(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn ref_get_desc(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let target_def =
            WasmModuleBuilder::GetType_Unsafe(WasmFunctionBuilder::builder((*this).builder_), type_.ref_index())
                as *const TypeDefinition;
        if !TypeDefinition::is_descriptor(target_def) {
            return false;
        }
        let source = HeapType::Index(
            (*target_def).describes,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kStruct,
            kAnySubtype,
        )
        .AsExact(type_.base.exactness());
        Self::GenerateRef_HeapType(this, source, data, kNullable);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprRefGetDesc);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, source.ref_index());
        true
    }

    pub unsafe fn ref_get_desc_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::ref_get_desc(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn top_type(this: *mut Self, type_: HeapType) -> HeapType {
        ToTopType(ValueType::RefNull(type_)).heap_type()
    }

    #[inline]
    pub unsafe fn choose_sub_type(this: *mut Self, type_: HeapType, data: *mut DataRange) -> HeapType {
        if type_.base.has_index() {
            // Collect all (direct) sub types.
            // TODO(14034): Also collect indirect sub types.
            let mut subtypes = vector_ModuleTypeIndex::new();
            let _subtypes = rt::guard(&raw mut subtypes);
            let type_count = WasmModuleBuilder::NumTypes(WasmFunctionBuilder::builder((*this).builder_)) as u32;
            for i in 0..type_count {
                if WasmModuleBuilder::GetSuperType(WasmFunctionBuilder::builder((*this).builder_), i)
                    .op_eq(type_.ref_index())
                {
                    vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
                        &raw mut subtypes,
                        ModuleTypeIndex { base: TypeIndex { index: i } },
                    );
                }
            }
            if vector_ModuleTypeIndex::empty(&raw const subtypes) {
                // No downcast possible.
                return type_;
            }
            return HeapType::Index(
                *vector_ModuleTypeIndex::op_index(
                    &raw mut subtypes,
                    rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size(&raw const subtypes)),
                ),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                type_.base.ref_type_kind(),
                kAnySubtype,
            );
        }
        match type_.base.generic_kind() {
            generic_kind::kAny => {
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector_ModuleTypeIndex::size((*this).arrays_)
                        .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_))
                        .wrapping_add(rt::len(BodyGen_choose_sub_type_generic_types_2417.p())),
                );
                if choice < vector_ModuleTypeIndex::size((*this).arrays_) {
                    return HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).arrays_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kArray,
                        kAnySubtype,
                    );
                }
                choice = choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).arrays_));
                if choice < vector_ModuleTypeIndex::size((*this).structs_) {
                    return HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).structs_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kStruct,
                        kAnySubtype,
                    );
                }
                choice = choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).structs_));
                return HeapType::Generic(
                    *(BodyGen_choose_sub_type_generic_types_2417.p() as *const GenericKind).add(choice),
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
            }
            generic_kind::kEq => {
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector_ModuleTypeIndex::size((*this).arrays_)
                        .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_))
                        .wrapping_add(rt::len(BodyGen_choose_sub_type_generic_types_2438.p())),
                );
                if choice < vector_ModuleTypeIndex::size((*this).arrays_) {
                    return HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).arrays_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kArray,
                        kAnySubtype,
                    );
                }
                choice = choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).arrays_));
                if choice < vector_ModuleTypeIndex::size((*this).structs_) {
                    return HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).structs_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kStruct,
                        kAnySubtype,
                    );
                }
                choice = choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).structs_));
                return HeapType::Generic(
                    *(BodyGen_choose_sub_type_generic_types_2438.p() as *const GenericKind).add(choice),
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
            }
            generic_kind::kStruct => {
                let type_count = vector_ModuleTypeIndex::size((*this).structs_);
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    type_count.wrapping_add(rt::len(BodyGen_choose_sub_type_generic_types_2459.p())),
                );
                return if choice >= type_count {
                    HeapType::Generic(
                        *(BodyGen_choose_sub_type_generic_types_2459.p() as *const GenericKind)
                            .add(choice.wrapping_sub(type_count)),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    )
                } else {
                    HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).structs_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kStruct,
                        kAnySubtype,
                    )
                };
            }
            generic_kind::kArray => {
                let type_count = vector_ModuleTypeIndex::size((*this).arrays_);
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    type_count.wrapping_add(rt::len(BodyGen_choose_sub_type_generic_types_2473.p())),
                );
                return if choice >= type_count {
                    HeapType::Generic(
                        *(BodyGen_choose_sub_type_generic_types_2473.p() as *const GenericKind)
                            .add(choice.wrapping_sub(type_count)),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    )
                } else {
                    HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).arrays_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kArray,
                        kAnySubtype,
                    )
                };
            }
            generic_kind::kFunc => {
                let type_count = vector_ModuleTypeIndex::size((*this).functions_);
                let mut choice: usize = rt::rem(
                    DataRange::get_u8(data) as usize,
                    type_count.wrapping_add(rt::len(BodyGen_choose_sub_type_generic_types_2487.p())),
                );
                return if choice >= type_count {
                    HeapType::Generic(
                        *(BodyGen_choose_sub_type_generic_types_2487.p() as *const GenericKind)
                            .add(choice.wrapping_sub(type_count)),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    )
                } else {
                    HeapType::Index(
                        *vector_ModuleTypeIndex::op_index_const((*this).functions_, choice),
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kFunction,
                        kAnySubtype,
                    )
                };
            }
            generic_kind::kExtern => {
                // About 10% of chosen subtypes will be kNoExtern.
                return HeapType::Generic(
                    if DataRange::get_u8(data) > 25 { generic_kind::kExtern } else { generic_kind::kNoExtern },
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
            }
            generic_kind::kVoid
            | generic_kind::kTop
            | generic_kind::kBottom
            | generic_kind::kExternString
            | generic_kind::kNoCont
            | generic_kind::kNoExn
            | generic_kind::kNoExtern
            | generic_kind::kNoFunc
            | generic_kind::kNone
            | generic_kind::kExn
            | generic_kind::kCont
            | generic_kind::kI31
            | generic_kind::kString
            | generic_kind::kStringViewWtf8
            | generic_kind::kStringViewWtf16
            | generic_kind::kStringViewIter
            | generic_kind::kWaitqueue
            | generic_kind::kNoWaitqueue => return type_,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub static BodyGen_choose_sub_type_generic_types_2417: rt::Const<[GenericKind; 6]> = rt::Const::new([
    generic_kind::kAny,
    generic_kind::kEq,
    generic_kind::kArray,
    generic_kind::kStruct,
    generic_kind::kI31,
    generic_kind::kNone,
]);

pub static BodyGen_choose_sub_type_generic_types_2438: rt::Const<[GenericKind; 5]> = rt::Const::new([
    generic_kind::kEq,
    generic_kind::kArray,
    generic_kind::kStruct,
    generic_kind::kI31,
    generic_kind::kNone,
]);

pub static BodyGen_choose_sub_type_generic_types_2459: rt::Const<[GenericKind; 2]> =
    rt::Const::new([generic_kind::kStruct, generic_kind::kNone]);

pub static BodyGen_choose_sub_type_generic_types_2473: rt::Const<[GenericKind; 2]> =
    rt::Const::new([generic_kind::kArray, generic_kind::kNone]);

pub static BodyGen_choose_sub_type_generic_types_2487: rt::Const<[GenericKind; 2]> =
    rt::Const::new([generic_kind::kFunc, generic_kind::kNoFunc]);

impl BodyGen {
    #[inline]
    pub unsafe fn br_on_cast(this: *mut Self, type_: HeapType, data: *mut DataRange, nullable: Nullability) -> bool {
        let target_block =
            rt::rem(DataRange::get_u8(data) as usize, vector_vector_ValueType::size(&raw const (*this).blocks_)) as u32;
        let block_index = (vector_vector_ValueType::size(&raw const (*this).blocks_) as u32)
            .wrapping_sub(1)
            .wrapping_sub(target_block);
        let break_types = base_VectorOf_T_256_c0fd9::<ValueType>(vector_vector_ValueType::op_index(
            &raw mut (*this).blocks_,
            target_block as usize,
        ));
        if break_types.empty() {
            return false;
        }
        let break_type = *break_types.back();
        if !break_type.base.is_ref() {
            return false;
        }
        Self::Generate_Vector_const_ValueType(
            this,
            break_types.SubVector(0, break_types.size().wrapping_sub(1)).to_Vector_const_ValueType_ValueType(),
            data,
        );
        let config = DataRange::get_u8(data);
        let br_on_success = (config & 1) != 0;
        let use_descriptor = (config & 2) != 0;
        let source_is_nullable = (config & 4) != 0;
        let mut target_is_nullable = (config & 8) != 0;
        rt::local!(fallthrough_types, SmallVector_ValueType_32);
        SmallVector_ValueType_32::base_ctor_T_T_5ce51::<{ base_kInlineSize_ac348 }>(
            fallthrough_types,
            __Cr_span_af3c9::<ValueType, *const ValueType>::__Cr_new_T_465_db797(break_types),
            rt::zeroed!(allocator<ValueType>),
        );
        let _fallthrough_types = rt::guard(fallthrough_types);
        let mut opcode: WasmOpcode;
        let source_type: HeapType;
        let target_type: HeapType;
        if br_on_success {
            opcode = kExprBrOnCast;
            source_type = Self::top_type(this, break_type.heap_type());
            target_type = break_type.heap_type();
            target_is_nullable = source_is_nullable && break_type.base.is_nullable() && target_is_nullable;
            // Fallthrough: The type has been up-cast to the source type of the
            // br_on_cast instruction! (If the type on the stack was more specific,
            // this loses type information.)
            *SmallVector_ValueType_32::back(fallthrough_types) =
                ValueType::RefMaybeNull(source_type, if source_is_nullable { kNullable } else { kNonNullable });
        } else {
            opcode = kExprBrOnCastFail;
            source_type = break_type.heap_type();
            target_is_nullable = source_is_nullable && (!break_type.base.is_nullable() || target_is_nullable);
            target_type = Self::choose_sub_type(this, source_type, data);
            // Fallthrough: The type has been cast to the target type.
            *SmallVector_ValueType_32::back(fallthrough_types) =
                ValueType::RefMaybeNull(target_type, if target_is_nullable { kNullable } else { kNonNullable });
        }
        Self::GenerateRef_HeapType(this, source_type, data, if source_is_nullable { kNullable } else { kNonNullable });
        if use_descriptor && target_type.base.has_index() {
            let target_type_def = WasmModuleBuilder::GetType_Unsafe(
                WasmFunctionBuilder::builder((*this).builder_),
                target_type.ref_index(),
            ) as *const TypeDefinition;
            if TypeDefinition::has_descriptor(target_type_def) {
                let desc_type = HeapType::Index(
                    (*target_type_def).descriptor,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ref_type_kind::kStruct,
                    kAnySubtype,
                )
                .AsExact(target_type.base.exactness());
                Self::GenerateRef_HeapType(this, desc_type, data, kNonNullable);
                if opcode == kExprBrOnCast {
                    opcode = kExprBrOnCastDescEq;
                }
                if opcode == kExprBrOnCastFail {
                    opcode = kExprBrOnCastDescEqFail;
                }
            }
        }
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, opcode);
        WasmFunctionBuilder::EmitU32V(
            (*this).builder_,
            (source_is_nullable as u32).wrapping_add((target_is_nullable as u32) << 1),
        );
        WasmFunctionBuilder::EmitU32V((*this).builder_, block_index);
        WasmFunctionBuilder::EmitHeapType((*this).builder_, source_type);
        WasmFunctionBuilder::EmitHeapType((*this).builder_, target_type);
        Self::ConsumeAndGenerate(
            this,
            base_VectorOf_T_256_5c07f::<ValueType, 32, 128>(fallthrough_types).to_Vector_const_ValueType_ValueType(),
            base_Vector_d161b::<ValueType>::new(),
            data,
        );
        // Generate the actually desired ref type.
        Self::GenerateRef_HeapType(this, type_, data, nullable);
        true
    }

    pub unsafe fn br_on_cast_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::br_on_cast(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn any_convert_extern(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        if !type_.op_eq(kWasmAnyRef.to_HeapType()) {
            return false;
        }
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprAnyConvertExtern);
        if nullable == kNonNullable {
            WasmFunctionBuilder::Emit((*this).builder_, kExprRefAsNonNull);
        }
        true
    }

    pub unsafe fn any_convert_extern_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::any_convert_extern(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn ref_as_non_null(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullable: Nullability,
    ) -> bool {
        Self::GenerateRef_HeapType(this, type_, data, kNullable);
        WasmFunctionBuilder::Emit((*this).builder_, kExprRefAsNonNull);
        true
    }

    pub unsafe fn ref_as_non_null_plain(p0: *mut Self, p1: u32, p2: *mut DataRange, p3: Nullability) -> bool {
        Self::ref_as_non_null(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn struct_set(this: *mut Self, data: *mut DataRange) {
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let struct_index = *vector_ModuleTypeIndex::op_index_const(
            (*this).structs_,
            rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).structs_)),
        );
        let struct_type = WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, struct_index);
        let mut field_indices = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            if StructTypeBase::mutability(struct_type as *const StructTypeBase, i) {
                ZoneVector::<u32>::internal_push_back_T_8c5cf(&raw mut field_indices, &raw const i);
            }
            i = i.wrapping_add(1);
        }
        if ZoneVector::<u32>::empty(&raw const field_indices) {
            return;
        }
        let field_index = *ZoneVector::<u32>::op_index(
            &raw mut field_indices,
            rt::rem(DataRange::get_u8(data) as usize, ZoneVector::<u32>::size(&raw const field_indices)),
        ) as i32;
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                struct_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, StructType::field(struct_type, field_index as u32).Unpacked(), data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprStructSet);
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, struct_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, field_index as u32);
    }

    #[inline]
    pub unsafe fn struct_atomic_set(this: *mut Self, data: *mut DataRange) {
        if !(*v8_flags.p()).wasm_shared.to_bool() {
            return;
        }
        let builder = WasmFunctionBuilder::builder((*this).builder_);
        let struct_index = *vector_ModuleTypeIndex::op_index_const(
            (*this).structs_,
            rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).structs_)),
        );
        let struct_type = WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, struct_index);
        let mut field_indices = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            if StructTypeBase::mutability(struct_type as *const StructTypeBase, i) {
                let field_type = StructType::field(struct_type, i);
                match field_type.base.kind() {
                    kI8 | kI16 | kI32 | kI64 => {
                        ZoneVector::<u32>::internal_push_back_T_8c5cf(&raw mut field_indices, &raw const i);
                    }
                    kRef | kRefNull => {
                        if Self::top_type(this, field_type.heap_type()).op_eq(kWasmAnyRef.to_HeapType()) {
                            ZoneVector::<u32>::internal_push_back_T_8c5cf(&raw mut field_indices, &raw const i);
                        }
                    }
                    _ => {}
                }
            }
            i = i.wrapping_add(1);
        }
        if ZoneVector::<u32>::empty(&raw const field_indices) {
            return;
        }
        let field_index = *ZoneVector::<u32>::op_index(
            &raw mut field_indices,
            rt::rem(DataRange::get_u8(data) as usize, ZoneVector::<u32>::size(&raw const field_indices)),
        ) as i32;
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                struct_index,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, StructType::field(struct_type, field_index as u32).Unpacked(), data);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprStructAtomicSet);
        WasmFunctionBuilder::EmitByte(
            (*this).builder_,
            if DataRange::get_bool(data) { kAtomicSeqCst } else { kAtomicAcqRel },
        );
        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, struct_index);
        WasmFunctionBuilder::EmitU32V((*this).builder_, field_index as u32);
    }

    #[inline]
    pub unsafe fn ref_is_null(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmAnyRef.to_HeapType(), data, kNullable);
        WasmFunctionBuilder::Emit((*this).builder_, kExprRefIsNull);
    }

    #[inline]
    pub unsafe fn ref_test_64276(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmAnyRef.to_HeapType(), data, kNullable);
        let num_types =
            vector_ModuleTypeIndex::size((*this).structs_).wrapping_add(vector_ModuleTypeIndex::size((*this).arrays_));
        let num_all_types = num_types.wrapping_add(rt::len(BodyGen_ref_test_generic_types.p()));
        let mut type_choice: usize = rt::rem(DataRange::get_u8(data) as usize, num_all_types);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64276);
        if type_choice < vector_ModuleTypeIndex::size((*this).structs_) {
            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex(
                (*this).builder_,
                *vector_ModuleTypeIndex::op_index_const((*this).structs_, type_choice),
            );
            return;
        }
        type_choice = type_choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).structs_));
        if type_choice < vector_ModuleTypeIndex::size((*this).arrays_) {
            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex(
                (*this).builder_,
                *vector_ModuleTypeIndex::op_index_const((*this).arrays_, type_choice),
            );
            return;
        }
        type_choice = type_choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).arrays_));
        WasmFunctionBuilder::EmitU32V(
            (*this).builder_,
            *(BodyGen_ref_test_generic_types.p() as *const i32).add(type_choice) as u32,
        );
    }

    #[inline]
    pub unsafe fn ref_test_64277(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmAnyRef.to_HeapType(), data, kNullable);
        let num_types =
            vector_ModuleTypeIndex::size((*this).structs_).wrapping_add(vector_ModuleTypeIndex::size((*this).arrays_));
        let num_all_types = num_types.wrapping_add(rt::len(BodyGen_ref_test_generic_types.p()));
        let mut type_choice: usize = rt::rem(DataRange::get_u8(data) as usize, num_all_types);
        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, 64277);
        if type_choice < vector_ModuleTypeIndex::size((*this).structs_) {
            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex(
                (*this).builder_,
                *vector_ModuleTypeIndex::op_index_const((*this).structs_, type_choice),
            );
            return;
        }
        type_choice = type_choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).structs_));
        if type_choice < vector_ModuleTypeIndex::size((*this).arrays_) {
            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex(
                (*this).builder_,
                *vector_ModuleTypeIndex::op_index_const((*this).arrays_, type_choice),
            );
            return;
        }
        type_choice = type_choice.wrapping_sub(vector_ModuleTypeIndex::size((*this).arrays_));
        WasmFunctionBuilder::EmitU32V(
            (*this).builder_,
            *(BodyGen_ref_test_generic_types.p() as *const i32).add(type_choice) as u32,
        );
    }
}

pub static BodyGen_ref_test_generic_types: rt::Const<[i32; 6]> = rt::Const::new([
    kAnyRefCode as i32,
    kEqRefCode as i32,
    kArrayRefCode as i32,
    kStructRefCode as i32,
    kNoneCode as i32,
    kI31RefCode as i32,
]);

impl BodyGen {
    #[inline]
    pub unsafe fn ref_eq(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmEqRef.to_HeapType(), data, kNullable);
        Self::GenerateRef_HeapType(this, kWasmEqRef.to_HeapType(), data, kNullable);
        WasmFunctionBuilder::Emit((*this).builder_, kExprRefEq);
    }

    #[inline]
    pub unsafe fn call_string_import(this: *mut Self, index: u32) {
        WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprCallFunction, index);
    }

    #[inline]
    pub unsafe fn string_cast(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).cast);
    }

    #[inline]
    pub unsafe fn string_test(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).test);
    }

    #[inline]
    pub unsafe fn string_fromcharcode(this: *mut Self, data: *mut DataRange) {
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).fromCharCode);
    }

    #[inline]
    pub unsafe fn string_fromcodepoint(this: *mut Self, data: *mut DataRange) {
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).fromCodePoint);
    }

    #[inline]
    pub unsafe fn string_charcodeat(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).charCodeAt);
    }

    #[inline]
    pub unsafe fn string_codepointat(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).codePointAt);
    }

    #[inline]
    pub unsafe fn string_length(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).length);
    }

    #[inline]
    pub unsafe fn string_concat(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).concat);
    }

    #[inline]
    pub unsafe fn string_substring(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).substring);
    }

    #[inline]
    pub unsafe fn string_equals(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).equals);
    }

    #[inline]
    pub unsafe fn string_compare(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).compare);
    }

    #[inline]
    pub unsafe fn string_fromcharcodearray(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                (*(*this).string_imports_).array_i16,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).fromCharCodeArray);
    }

    #[inline]
    pub unsafe fn string_intocharcodearray(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                (*(*this).string_imports_).array_i16,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).intoCharCodeArray);
    }

    #[inline]
    pub unsafe fn string_measureutf8(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).measureStringAsUTF8);
    }

    #[inline]
    pub unsafe fn string_intoutf8array(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                (*(*this).string_imports_).array_i8,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).encodeStringIntoUTF8Array);
    }

    #[inline]
    pub unsafe fn string_toutf8array(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(this, kWasmExternRef.to_HeapType(), data, kNullable);
        Self::call_string_import(this, (*(*this).string_imports_).encodeStringToUTF8Array);
    }

    #[inline]
    pub unsafe fn string_fromutf8array(this: *mut Self, data: *mut DataRange) {
        Self::GenerateRef_HeapType(
            this,
            HeapType::Index(
                (*(*this).string_imports_).array_i8,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kArray,
                kAnySubtype,
            ),
            data,
            kNullable,
        );
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
        Self::call_string_import(this, (*(*this).string_imports_).decodeStringFromUTF8Array);
    }

    #[inline]
    pub unsafe fn GenerateOneOf_array_member_233(
        this: *mut Self,
        alternatives: *const __Cr_array_b7f31<rt::MemberFn, 233>,
        data: *mut DataRange,
    ) {
        let which = DataRange::get_u8(data);
        let alternate = *__Cr_array_b7f31::<rt::MemberFn, 233>::op_index_const(
            alternatives,
            rt::rem(which as usize, __Cr_array_b7f31::<rt::MemberFn, 233>::__Cr_size_const_4e757(alternatives)),
        );
        alternate.get::<unsafe fn(*mut Self, *mut DataRange), _>(this)(alternate.adjust(this), data);
    }

    #[inline]
    pub unsafe fn GenerateOneOf_Vector_const_member(
        this: *mut Self,
        alternatives: *const base_Vector_d161b<rt::MemberFn>,
        data: *mut DataRange,
    ) {
        let which = DataRange::get_u8(data);
        let alternate = *(*alternatives).op_index(rt::rem(which as usize, (*alternatives).size()));
        alternate.get::<unsafe fn(*mut Self, *mut DataRange), _>(this)(alternate.adjust(this), data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_GeneratorRecursionScope {
    pub gen_: *mut BodyGen,
}

impl rt::Destroy for BodyGen_GeneratorRecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BodyGen_GeneratorRecursionScope) { BodyGen_GeneratorRecursionScope::dtor(this) }
}

impl BodyGen_GeneratorRecursionScope {
    #[inline]
    pub unsafe fn new(gen_: *mut BodyGen) -> Self {
        let this = Self { gen_ };
        (*gen_).recursion_depth = (*gen_).recursion_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).gen_).recursion_depth = (*(*this).gen_).recursion_depth.wrapping_sub(1);
    }
}

impl BodyGen {
    #[inline]
    pub unsafe fn ctor_WasmModuleGenerationOptions(
        this: *mut Self,
        options: WasmModuleGenerationOptions,
        fn_: *mut WasmFunctionBuilder,
        functions: *const vector_ModuleTypeIndex,
        globals: *const vector_ValueType,
        mutable_globals: *const vector_JsType,
        structs: *const vector_ModuleTypeIndex,
        arrays: *const vector_ModuleTypeIndex,
        strings: *const StringImports,
        module_imports: *mut vector_ExportData,
        data: *mut DataRange,
        types_fixer: *mut TypesFixer,
    ) {
        (*this).options_ = options;
        (*this).builder_ = fn_;
        (*this).blocks_ = vector_vector_ValueType::new();
        (*this).functions_ = functions;
        (*this).function_types_ = vector_ModuleTypeIndex::new();
        (*this).locals_ = vector_ValueType::new();
        vector_ValueType::__Cr_ctor_T_b7b0f(&raw mut (*this).globals_, globals);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).mutable_globals_, mutable_globals);
        (*this).recursion_depth = 0;
        (*this).catch_blocks_ = vector_i32::new();
        (*this).structs_ = structs;
        (*this).arrays_ = arrays;
        (*this).string_imports_ = strings;
        (*this).module_imports_ = module_imports;
        (*this).types_fixer_ = types_fixer;
        (*this).locals_initialized_ = false;
        let sig = WasmFunctionBuilder::signature(fn_);
        vector_vector_ValueType::__Cr_emplace_back_1091_22537(&raw mut (*this).blocks_);
        let mut i: usize = 0;
        while i < Signature::<ValueType>::return_count(sig) {
            vector_ValueType::__Cr_push_back_T_780bf(
                vector_vector_ValueType::back(&raw mut (*this).blocks_),
                Signature::<ValueType>::GetReturn(sig, i),
            );
            i = i.wrapping_add(1);
        }
        vector_ValueType::__Cr_resize_usize_4351d(
            &raw mut (*this).locals_,
            (DataRange::get_u8(data) as u32 % kMaxLocals) as usize,
        );
        // Deduplicate function types to get an accurate count of available types.
        rt::local!(function_types, set_u32);
        set_u32::ctor(function_types);
        let _function_types = rt::guard(function_types);
        for type_ in rt::values(
            vector_ModuleTypeIndex::begin_const((*this).functions_).__i_,
            vector_ModuleTypeIndex::end_const((*this).functions_).__i_,
        ) {
            set_u32::__Cr_insert_u32_ref_cc683(function_types, &raw const type_.base.index);
        }
        let mut begin_2 = set_u32::__Cr_begin_23251::<__Cr___tree_node_51565<u32>>(function_types);
        let end_2 = set_u32::__Cr_end_f4c17::<__Cr___tree_node_51565<u32>>(function_types);
        while __Cr_op_ne_T_T_76893::<u32, __Cr___tree_node_51565<u32>>(begin_2, end_2) {
            let type_ = *__tree_const_iterator_u32_9018::__Cr_op_deref_const_d92db(&raw const begin_2);
            vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
                &raw mut (*this).function_types_,
                ModuleTypeIndex { base: TypeIndex { index: type_ } },
            );
            __tree_const_iterator_u32_9018::op_inc(&raw mut begin_2);
        }
        let num_types = vector_ModuleTypeIndex::size(&raw const (*this).function_types_)
            .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_))
            .wrapping_add(vector_ModuleTypeIndex::size((*this).arrays_)) as u32;
        for local in rt::each(
            vector_ValueType::begin(&raw mut (*this).locals_).__i_,
            vector_ValueType::end(&raw mut (*this).locals_).__i_,
        ) {
            *local = GetValueType(options, data, num_types);
            TypesFixer::FixupValueType(types_fixer, local);
            WasmFunctionBuilder::AddLocal(fn_, *local);
        }
    }

    #[inline]
    pub unsafe fn NumImportedFunctions(this: *mut Self) -> i32 {
        WasmModuleBuilder::NumImportedFunctions(WasmFunctionBuilder::builder((*this).builder_))
    }

    /// Returns the number of locals including parameters.
    #[inline]
    pub unsafe fn all_locals_count(this: *const Self) -> usize {
        Signature::<ValueType>::parameter_count(WasmFunctionBuilder::signature((*this).builder_))
            .wrapping_add(vector_ValueType::size(&raw const (*this).locals_))
    }

    /// Returns the type of the local with the given index.
    #[inline]
    pub unsafe fn local_type(this: *const Self, index: u32) -> ValueType {
        let num_params = Signature::<ValueType>::parameter_count(WasmFunctionBuilder::signature((*this).builder_));
        if (index as usize) < num_params {
            Signature::<ValueType>::GetParam(WasmFunctionBuilder::signature((*this).builder_), index as usize)
        } else {
            *vector_ValueType::op_index_const(&raw const (*this).locals_, (index as usize).wrapping_sub(num_params))
        }
    }

    // Generator functions.
    // Implementation detail: We define non-template Generate*TYPE*() functions
    // instead of templatized Generate<TYPE>(). This is because we cannot define
    // the templatized Generate<TYPE>() functions:
    //  - outside of the class body without specializing the template of the
    //  `BodyGen` (results in partial template specialization error);
    //  - inside of the class body (gcc complains about explicit specialization in
    //  non-namespace scope).

    #[inline]
    pub unsafe fn GenerateVoid(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) == 0 {
            return;
        }
        Self::GenerateOneOf::<43, 5, 8, 48, 51, 56>(this, BodyGen_GenerateVoid_kAlternativesPerOptions.p(), data);
    }
}

pub static BodyGen_GenerateVoid_kAlternativesPerOptions: rt::Const<GeneratorAlternativesPerOption_43_5_8> =
    rt::Const::new(GeneratorAlternativesPerOption_43_5_8 {
        mvp_: __Cr_array_b7f31::<rt::MemberFn, 43> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_54_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_58_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_59_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_55_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_60_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_61_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_62_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_56_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_57_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65047_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65049_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65050_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65048_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65051_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65052_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65053_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::drop_ as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd_: __Cr_array_b7f31::<rt::MemberFn, 48> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_54_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_58_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_59_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_55_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_60_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_61_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_62_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_56_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_57_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65047_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65049_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65050_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65048_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65051_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65052_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65053_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::drop_ as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_64779_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64856_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64857_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64858_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64859_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        wasmgc_: __Cr_array_b7f31::<rt::MemberFn, 51> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_54_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_58_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_59_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_55_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_60_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_61_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_62_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_56_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_57_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65047_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65049_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65050_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65048_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65051_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65052_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65053_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::drop_ as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_data as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_elem as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all_: __Cr_array_b7f31::<rt::MemberFn, 56> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_0_0_0_0_0_0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::return_op as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_54_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_58_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_59_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_55_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_60_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_61_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_62_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_56_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_57_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65047_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65049_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65050_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65048_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65051_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65052_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65053_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::drop_ as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_local as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::set_global as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::throw_or_rethrow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::shift_locals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_64779_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64856_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64857_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64858_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_memop_64859_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_set as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_copy as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_fill as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_data as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_init_elem as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateI32(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= 1 {
            // Rather than evenly distributing values across the full 32-bit range,
            // distribute them evenly over the possible bit lengths. In particular,
            // for values used as indices into something else, smaller values are
            // more likely to be useful.
            let size = 1i32.wrapping_add((DataRange::getPseudoRandom_u8_1(data) & 31) as i32) as u8;
            let mask = kMaxUInt32.wrapping_shr(32i32.wrapping_sub(size as i32) as u32);
            WasmFunctionBuilder::EmitI32Const(
                (*this).builder_,
                (DataRange::local_getPseudoRandom_154_0eff5::<4>(data) & mask) as i32,
            );
            return;
        }
        Self::GenerateOneOf::<108, 14, 32, 122, 140, 154>(this, BodyGen_GenerateI32_kAlternativesPerOptions.p(), data);
    }
}

pub static BodyGen_GenerateI32_kAlternativesPerOptions: rt::Const<GeneratorAlternativesPerOption_108_14_32> =
    rt::Const::new(GeneratorAlternativesPerOption_108_14_32 {
        mvp_: __Cr_array_b7f31::<rt::MemberFn, 108> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_69_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_70_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_71_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_72_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_73_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_78_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_79_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_80_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_81_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_82_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_83_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_84_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_89_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_90_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_91_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_92_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_93_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_96_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_97_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_98_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_99_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_102_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_106_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_107_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_108_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_109_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_110_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_111_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_112_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_113_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_114_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_115_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_116_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_118_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_117_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_120_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_119_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_103_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_104_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_105_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_167_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_168_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_169_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_170_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_171_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_188_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64512_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64513_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64514_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64515_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_40 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_44 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_45 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_46 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_47 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65040 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65042 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65043 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65054_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65061_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65068_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65075_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65082_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65089_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65096_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65056_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65063_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65070_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65077_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65084_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65091_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65098_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65057_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65064_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65071_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65078_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65085_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65092_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65099_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_1_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd_: __Cr_array_b7f31::<rt::MemberFn, 122> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_69_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_70_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_71_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_72_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_73_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_78_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_79_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_80_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_81_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_82_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_83_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_84_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_89_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_90_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_91_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_92_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_93_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_96_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_97_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_98_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_99_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_102_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_106_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_107_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_108_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_109_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_110_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_111_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_112_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_113_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_114_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_115_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_116_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_118_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_117_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_120_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_119_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_103_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_104_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_105_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_167_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_168_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_169_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_170_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_171_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_188_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64512_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64513_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64514_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64515_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_40 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_44 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_45 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_46 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_47 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65040 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65042 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65043 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65054_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65061_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65068_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65075_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65082_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65089_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65096_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65056_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65063_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65070_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65077_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65084_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65091_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65098_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65057_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65064_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65071_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65078_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65085_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65092_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65099_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_1_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64851_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64867_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64868_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64899_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64900_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64931_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64932_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64963_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64964_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64789_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64790_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64792_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64793_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64795_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        wasmgc_: __Cr_array_b7f31::<rt::MemberFn, 140> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_69_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_70_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_71_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_72_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_73_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_78_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_79_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_80_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_81_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_82_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_83_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_84_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_89_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_90_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_91_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_92_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_93_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_96_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_97_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_98_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_99_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_102_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_106_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_107_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_108_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_109_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_110_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_111_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_112_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_113_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_114_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_115_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_116_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_118_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_117_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_120_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_119_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_103_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_104_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_105_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_167_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_168_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_169_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_170_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_171_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_188_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64512_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64513_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64514_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64515_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_40 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_44 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_45 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_46 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_47 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65040 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65042 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65043 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65054_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65061_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65068_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65075_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65082_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65089_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65096_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65056_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65063_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65070_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65077_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65084_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65091_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65098_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65057_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65064_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65071_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65078_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65085_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65092_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65099_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_1_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i31_get as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65120_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65121_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65122_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65123_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65124_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65125_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65126_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_len as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65131_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65132_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65133_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65134_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65135_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65136_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65137_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_is_null as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_64276 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_64277 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_charcodeat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_codepointat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_length as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_equals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_compare as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intocharcodearray as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intoutf8array as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_measureutf8 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all_: __Cr_array_b7f31::<rt::MemberFn, 154> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i32_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i32_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_1_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_69_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_70_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_71_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_72_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_73_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_78_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_79_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_80_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_81_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_82_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_83_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_84_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_89_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_90_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_91_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_92_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_93_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_96_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_97_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_98_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_99_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_102_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_106_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_107_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_108_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_109_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_110_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_111_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_112_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_113_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_114_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_115_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_116_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_118_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_117_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_120_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_119_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_103_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_104_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_105_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_167_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_168_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_169_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_170_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_171_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_188_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64512_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64513_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64514_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64515_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_40 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_44 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_45 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_46 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_47 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65040 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65042 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65043 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65054_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65061_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65068_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65075_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65082_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65089_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65096_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65056_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65063_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65070_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65077_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65084_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65091_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65098_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65057_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65064_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65071_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65078_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65085_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65092_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65099_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memory_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::grow_memory as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_1_1_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_size as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::table_grow as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64851_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64867_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64868_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64899_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64900_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64931_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64932_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64963_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64964_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64789_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64790_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64792_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64793_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64795_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i31_get as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65120_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65121_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65122_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65123_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65124_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65125_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65126_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_len as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65131_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65132_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65133_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65134_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65135_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65136_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65137_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_is_null as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_eq as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_64276 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::ref_test_64277 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_test as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_charcodeat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_codepointat as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_length as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_equals as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_compare as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intocharcodearray as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_intoutf8array as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::string_measureutf8 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateI64(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= 1 {
            WasmFunctionBuilder::EmitI64Const((*this).builder_, DataRange::local_getPseudoRandom_154_d7f21::<8>(data));
            return;
        }
        Self::GenerateOneOf::<94, 1, 17, 95, 111, 112>(this, BodyGen_GenerateI64_kAlternativesPerOptions.p(), data);
    }
}

pub static BodyGen_GenerateI64_kAlternativesPerOptions: rt::Const<GeneratorAlternativesPerOption_94_1_17> =
    rt::Const::new(GeneratorAlternativesPerOption_94_1_17 {
        mvp_: __Cr_array_b7f31::<rt::MemberFn, 94> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_124_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_125_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_126_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_127_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_128_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_129_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_130_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_131_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_132_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_133_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_134_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_136_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_135_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_138_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_137_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_121_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_122_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_123_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64516_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64517_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64518_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64519_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64531_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64532_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64533_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64534_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_41 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_48 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_49 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_50 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_51 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_52 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_53 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65041 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65044 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65045 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65046 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65055_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65062_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65069_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65076_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65083_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65090_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65097_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65058_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65065_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65072_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65079_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65086_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65093_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65100_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65059_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65066_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65073_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65080_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65087_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65094_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65101_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65060_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65067_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65074_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65081_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65088_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65095_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65102_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_2_2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd_: __Cr_array_b7f31::<rt::MemberFn, 95> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_124_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_125_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_126_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_127_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_128_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_129_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_130_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_131_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_132_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_133_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_134_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_136_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_135_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_138_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_137_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_121_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_122_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_123_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64516_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64517_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64518_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64519_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64531_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64532_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64533_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64534_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_41 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_48 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_49 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_50 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_51 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_52 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_53 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65041 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65044 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65045 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65046 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65055_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65062_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65069_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65076_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65083_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65090_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65097_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65058_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65065_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65072_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65079_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65086_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65093_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65100_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65059_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65066_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65073_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65080_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65087_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65094_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65101_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65060_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65067_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65074_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65081_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65088_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65095_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65102_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_2_2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64797_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        wasmgc_: __Cr_array_b7f31::<rt::MemberFn, 111> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_124_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_125_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_126_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_127_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_128_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_129_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_130_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_131_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_132_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_133_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_134_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_136_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_135_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_138_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_137_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_121_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_122_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_123_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64516_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64517_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64518_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64519_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64531_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64532_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64533_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64534_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_41 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_48 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_49 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_50 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_51 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_52 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_53 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65041 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65044 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65045 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65046 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65055_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65062_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65069_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65076_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65083_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65090_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65097_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65058_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65065_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65072_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65079_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65086_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65093_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65100_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65059_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65066_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65073_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65080_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65087_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65094_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65101_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65060_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65067_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65074_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65081_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65088_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65095_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65102_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_2_2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65131_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65132_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65133_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65134_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65135_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65136_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65137_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65120_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65121_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65122_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65123_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65124_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65125_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65126_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all_: __Cr_array_b7f31::<rt::MemberFn, 112> {
            __elems_: [
                rt::MemberFn::new(BodyGen::i64_const_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_6 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_7 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::i64_const_8 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_2_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_124_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_125_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_126_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_127_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_128_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_129_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_130_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_131_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_132_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_133_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_134_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_136_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_135_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_138_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_137_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_121_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_122_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_123_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64516_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64517_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64518_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_with_prefix_64519_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64531_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64532_2_2_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64533_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::wide_arithmetic_op_64534_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_41 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_48 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_49 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_50 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_51 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_52 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_53 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65041 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65044 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65045 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65046 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65055_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65062_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65069_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65076_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65083_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65090_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65097_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65058_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65065_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65072_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65079_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65086_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65093_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65100_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65059_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65066_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65073_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65080_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65087_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65094_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65101_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65060_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65067_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65074_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65081_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65088_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65095_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_65102_2_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_2_2_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64797_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65131_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65132_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65133_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65134_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65135_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65136_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_atomic_rmw_op_65137_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_get_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65120_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65121_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65122_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65123_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65124_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65125_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_atomic_rmw_op_65126_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateF32(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= size_of::<f32>() {
            WasmFunctionBuilder::EmitF32Const((*this).builder_, DataRange::getPseudoRandom_f32_4(data));
            return;
        }
        Self::GenerateOneOf::<42, 1, 2, 43, 44, 45>(this, BodyGen_GenerateF32_kAlternativesPerOptions.p(), data);
    }
}

pub static BodyGen_GenerateF32_kAlternativesPerOptions: rt::Const<GeneratorAlternativesPerOption_42_1_2> =
    rt::Const::new(GeneratorAlternativesPerOption_42_1_2 {
        mvp_: __Cr_array_b7f31::<rt::MemberFn, 42> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_139_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_140_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_141_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_142_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_143_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_144_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_145_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_146_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_147_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_148_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_149_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_150_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_151_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_152_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_178_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_179_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_180_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_181_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_182_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_190_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_42 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_3_3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd_: __Cr_array_b7f31::<rt::MemberFn, 43> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_139_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_140_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_141_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_142_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_143_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_144_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_145_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_146_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_147_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_148_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_149_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_150_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_151_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_152_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_178_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_179_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_180_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_181_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_182_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_190_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_42 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_3_3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64799_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        wasmgc_: __Cr_array_b7f31::<rt::MemberFn, 44> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_139_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_140_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_141_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_142_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_143_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_144_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_145_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_146_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_147_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_148_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_149_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_150_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_151_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_152_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_178_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_179_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_180_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_181_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_182_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_190_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_42 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_3_3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all_: __Cr_array_b7f31::<rt::MemberFn, 45> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_3_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_139_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_140_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_141_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_142_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_143_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_144_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_145_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_146_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_147_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_148_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_149_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_150_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_151_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_152_3_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_178_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_179_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_180_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_181_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_182_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_190_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_42 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_3_3_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64799_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateF64(this: *mut Self, data: *mut DataRange) {
        let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= size_of::<f64>() {
            WasmFunctionBuilder::EmitF64Const((*this).builder_, DataRange::getPseudoRandom_f64_8(data));
            return;
        }
        Self::GenerateOneOf::<42, 1, 2, 43, 44, 45>(this, BodyGen_GenerateF64_kAlternativesPerOptions.p(), data);
    }
}

pub static BodyGen_GenerateF64_kAlternativesPerOptions: rt::Const<GeneratorAlternativesPerOption_42_1_2> =
    rt::Const::new(GeneratorAlternativesPerOption_42_1_2 {
        mvp_: __Cr_array_b7f31::<rt::MemberFn, 42> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_153_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_154_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_155_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_156_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_157_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_158_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_159_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_160_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_161_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_162_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_163_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_164_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_165_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_166_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_183_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_184_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_185_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_186_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_187_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_191_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_43 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_4_4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        simd_: __Cr_array_b7f31::<rt::MemberFn, 43> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_153_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_154_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_155_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_156_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_157_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_158_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_159_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_160_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_161_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_162_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_163_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_164_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_165_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_166_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_183_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_184_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_185_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_186_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_187_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_191_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_43 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_4_4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64801_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        wasmgc_: __Cr_array_b7f31::<rt::MemberFn, 44> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_153_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_154_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_155_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_156_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_157_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_158_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_159_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_160_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_161_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_162_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_163_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_164_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_165_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_166_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_183_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_184_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_185_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_186_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_187_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_191_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_43 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_4_4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
        all_: __Cr_array_b7f31::<rt::MemberFn, 45> {
            __elems_: [
                rt::MemberFn::new(BodyGen::sequence_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::sequence_0_4_0 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_153_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_154_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_155_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_156_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_157_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_158_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_159_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_160_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_161_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_162_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_163_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_164_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_165_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_166_4_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_183_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_184_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_185_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_186_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_187_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_191_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::loop__4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::finite_loop_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::if__4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_if_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_on_non_null_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::br_table_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_table_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::memop_43 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::tee_local_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::get_global_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::op_27_4_4_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::select_with_type_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_indirect_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::call_ref_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::try_block_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::simd_lane_op_64801_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::struct_get_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
                rt::MemberFn::new(BodyGen::array_get_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
            ],
        },
    });

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateS128(this: *mut Self, data: *mut DataRange) {
        rt::check!((*this).options_.generate_simd(), V8_Fatal, c"options_.generate_simd()");
        let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
        if Self::recursion_limit_reached(this) || DataRange::size(data) <= size_of::<i32>() {
            // TODO(v8:8460): v128.const is not implemented yet, and we need a way to
            // "bottom-out", so use a splat to generate this.
            WasmFunctionBuilder::EmitI32Const((*this).builder_, 0);
            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprI8x16Splat);
            return;
        }
        Self::GenerateOneOf_array_member_233(this, BodyGen_GenerateS128_alternatives.p(), data);
    }
}

pub static BodyGen_GenerateS128_alternatives: rt::Const<__Cr_array_b7f31<rt::MemberFn, 233>> =
    rt::Const::new(__Cr_array_b7f31::<rt::MemberFn, 233> {
        __elems_: [
            rt::MemberFn::new(BodyGen::simd_const as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_64791_16_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_64794_8_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_64796_4_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_64798_2_5_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_64800_4_5_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_op_64802_2_5_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64783_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64803_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64804_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64805_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64806_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64807_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64808_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64809_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64810_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64811_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64812_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64864_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64865_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64875_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64876_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64877_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64878_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64879_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64880_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64881_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64882_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64883_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64886_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64887_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64888_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64889_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64891_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64866_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64784_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64813_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64814_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64815_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64816_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64817_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64818_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64819_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64820_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64821_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64822_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64896_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64897_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64907_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64908_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64909_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64910_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64911_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64912_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64913_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64914_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64915_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64917_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64918_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64919_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64920_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64921_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64923_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64924_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64926_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64925_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64927_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64898_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64892_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64893_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64785_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64823_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64824_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64825_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64826_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64827_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64828_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64829_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64830_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64831_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64832_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64928_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64929_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64939_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64940_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64941_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64942_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64945_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64949_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64950_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64951_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64952_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64953_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64954_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64956_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64958_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64957_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64959_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64894_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64895_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64786_2 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64982_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64983_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64984_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64985_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64986_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64987_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64960_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64961_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64971_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64972_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64973_5_1 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64974_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64977_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64981_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64988_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64990_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64989_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64991_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64787_3 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64833_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64834_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64835_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64836_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64837_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64838_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64992_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64993_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64995_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64996_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64997_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64998_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64999_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65000_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65001_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65002_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65003_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64871_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64872_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64873_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64874_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64788_4 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64839_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64840_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64841_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64842_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64843_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64844_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65004_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65005_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65007_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65008_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65009_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65010_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65011_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65012_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65013_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65014_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65015_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64884_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64885_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64890_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64916_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64863_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65022_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65023_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64862_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65020_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65021_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64967_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64968_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64969_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64970_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65016_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65017_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65018_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_65019_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64869_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64870_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64901_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64902_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64903_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64904_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64905_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64906_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64935_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64936_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64937_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64938_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64845_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64846_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64847_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64848_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64849_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64850_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_shuffle as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_64782_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64768 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64769 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64770 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64771 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64772 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64773 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64774 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64775 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64776 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64777 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64778 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64860 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::memop_64861 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_memop_64852_16_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_memop_64853_8_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_memop_64854_4_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::simd_lane_memop_64855_2_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036544_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036553_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036554_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036555_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036556_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036549_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036550_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036551_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036552_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036557_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036558_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036559_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036560_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036545_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036546_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036547_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036548_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036562_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
            rt::MemberFn::new(BodyGen::op_with_prefix_1036563_5_5_5 as unsafe fn(*mut BodyGen, *mut DataRange)),
        ],
    });

impl BodyGen {
    #[inline]
    pub unsafe fn Generate_ValueType(this: *mut Self, type_: ValueType, data: *mut DataRange) {
        match type_.base.kind() {
            kVoid => {
                Self::GenerateVoid(this, data);
            }
            kI32 => {
                Self::GenerateI32(this, data);
            }
            kI64 => {
                Self::GenerateI64(this, data);
            }
            kF32 => {
                Self::GenerateF32(this, data);
            }
            kF64 => {
                Self::GenerateF64(this, data);
            }
            kS128 => {
                Self::GenerateS128(this, data);
            }
            kRefNull => {
                Self::GenerateRef_HeapType(this, type_.heap_type(), data, kNullable);
            }
            kRef => {
                Self::GenerateRef_HeapType(this, type_.heap_type(), data, kNonNullable);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn Generate_0_0_0_0_0_0_0_0(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<0>(this, &raw mut first_data);
        Self::Generate_0_0_0_0_0_0_0(this, data);
    }

    #[inline]
    pub unsafe fn Generate_0_0_0_0_0_0_0(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<0>(this, &raw mut first_data);
        Self::Generate_0_0_0_0_0_0(this, data);
    }

    #[inline]
    pub unsafe fn Generate_0_0_0_0_0_0(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<0>(this, &raw mut first_data);
        Self::Generate_0_0_0_0_0(this, data);
    }

    #[inline]
    pub unsafe fn Generate_0_0_0_0_0(this: *mut Self, data: *mut DataRange) {
        // TODO(clemensb): Implement a more even split.
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, data);
        Self::Generate::<0>(this, &raw mut first_data);
        Self::local_Generate_DataRange_ptr_3858_87919::<0>(this, data);
    }

    #[inline]
    pub unsafe fn GenerateRef_HeapType(
        this: *mut Self,
        type_: HeapType,
        data: *mut DataRange,
        nullability: Nullability,
    ) {
        let mut rec_scope = __Cr_optional_695cf::<
            BodyGen_GeneratorRecursionScope,
            __optional_move_base_GeneratorRecursionScope_0,
        >::__Cr_new_5e35f();
        let _rec_scope = rt::guard(&raw mut rec_scope);
        if nullability {
            __Cr_optional_695cf::<BodyGen_GeneratorRecursionScope, __optional_move_base_GeneratorRecursionScope_0>::emplace_BodyGen_ptr_0(&raw mut rec_scope, &mut { this });
        }
        if Self::recursion_limit_reached(this) || DataRange::size(data) == 0 {
            // For defaultable types, prefer to emit *.new_default, because that
            // makes functions more interesting to execute than ref.null.
            if type_.base.has_index() {
                let index = type_.ref_index();
                let type_def = WasmModuleBuilder::GetType_Unsafe(WasmFunctionBuilder::builder((*this).builder_), index)
                    as *const TypeDefinition;
                if (*type_def).kind == TypeDefinition::kStruct && !TypeDefinition::has_descriptor(type_def) {
                    let struct_type = *(*type_def).struct_type();
                    let is_defaultable =
                        __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_8a29c(
                            StructType::fields(struct_type).base_begin_const_9c209(),
                            StructType::fields(struct_type).base_end_const_3780d(),
                            BodyGen_GenerateRef_Lambda { _empty: 0 },
                        );
                    if is_defaultable {
                        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprStructNewDefault);
                        WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                        return;
                    }
                } else if type_.base.ref_type_kind() == ref_type_kind::kArray {
                    if (*type_def).kind == TypeDefinition::kArray {
                        if (**(*type_def).array_type()).element_type().base.is_defaultable() {
                            WasmFunctionBuilder::EmitI32Const((*this).builder_, 1); // Array length.
                            WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprArrayNewDefault);
                            WasmFunctionBuilder::EmitU32V_ModuleTypeIndex((*this).builder_, index);
                            return;
                        }
                    }
                }
            }
            if nullability == kNullable {
                Self::ref_null(this, type_, data);
                return;
            }
            // It is ok not to return here because the non-nullable types are not
            // recursive by construction, so the depth is limited already.
        }
        if type_.base.has_index() {
            if (*this).options_.generate_wasm_gc()
                && type_.ref_index().op_eq((*(*this).string_imports_).array_i8)
                && DataRange::get_u8(data) < 16
            {
                // ~1/16th chance, fits the number of remaining alternatives (15)
                // quite well.
                Self::string_toutf8array(this, data);
                return;
            }
            Self::GenerateOneOf_HeapType::<15>(
                this,
                BodyGen_GenerateRef_alternatives_indexed_type.p(),
                type_,
                data,
                nullability,
            );
            return;
        }
        let on_1 = type_.base.generic_kind();
        match on_1 {
            // For abstract types, sometimes generate one of their subtypes.
            generic_kind::kAny => {
                // Weighted according to the types in the module:
                // If there are D data types and F function types, the relative
                // frequencies for dataref is D, for funcref F, and for i31ref and
                // falling back to anyref 2.
                let num_data_types = vector_ModuleTypeIndex::size((*this).structs_)
                    .wrapping_add(vector_ModuleTypeIndex::size((*this).arrays_))
                    as u8;
                let emit_i31ref: u8 = 2;
                let fallback_to_anyref: u8 = 2;
                let mut random = rt::rem(
                    DataRange::get_u8(data) as i32,
                    (num_data_types as i32).wrapping_add(emit_i31ref as i32).wrapping_add(fallback_to_anyref as i32),
                ) as u8;
                // We have to compute this first so in case GenerateOneOf fails
                // we will continue to fall back on an alternative that is guaranteed
                // to generate a value of the wanted type.
                // In order to know which alternative to fall back to in case
                // GenerateOneOf failed, the random variable is recomputed.
                if random as i32 >= (num_data_types as i32).wrapping_add(emit_i31ref as i32) {
                    if Self::GenerateOneOf_HeapType::<12>(
                        this,
                        BodyGen_GenerateRef_alternatives_func_any.p(),
                        type_,
                        data,
                        nullability,
                    ) {
                        return;
                    }
                    random = rt::rem(
                        DataRange::get_u8(data) as i32,
                        (num_data_types as i32).wrapping_add(emit_i31ref as i32),
                    ) as u8;
                }
                if (random as usize) < vector_ModuleTypeIndex::size((*this).structs_) {
                    Self::GenerateRef_HeapType(this, kWasmStructRef.to_HeapType(), data, nullability);
                } else if random < num_data_types {
                    Self::GenerateRef_HeapType(this, kWasmArrayRef.to_HeapType(), data, nullability);
                } else {
                    Self::GenerateRef_HeapType(this, kWasmI31Ref.to_HeapType(), data, nullability);
                }
                return;
            }
            generic_kind::kArray => {
                let fallback_to_dataref: u8 = 1;
                let mut random = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector_ModuleTypeIndex::size((*this).arrays_).wrapping_add(fallback_to_dataref as usize),
                ) as u8;
                // Try generating one of the alternatives and continue to the rest of
                // the methods in case it fails.
                if random as usize >= vector_ModuleTypeIndex::size((*this).arrays_) {
                    if Self::GenerateOneOf_HeapType::<12>(
                        this,
                        BodyGen_GenerateRef_alternatives_other.p(),
                        type_,
                        data,
                        nullability,
                    ) {
                        return;
                    }
                    random =
                        rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).arrays_)) as u8;
                }
                let index = *vector_ModuleTypeIndex::op_index_const((*this).arrays_, random as usize);
                Self::GenerateRef_HeapType(
                    this,
                    HeapType::Index(
                        index,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kArray,
                        kAnySubtype,
                    ),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::kStruct => {
                let fallback_to_dataref: u8 = 2;
                let mut random = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector_ModuleTypeIndex::size((*this).structs_).wrapping_add(fallback_to_dataref as usize),
                ) as u8;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as usize >= vector_ModuleTypeIndex::size((*this).structs_) {
                    if Self::GenerateOneOf_HeapType::<12>(
                        this,
                        BodyGen_GenerateRef_alternatives_other.p(),
                        type_,
                        data,
                        nullability,
                    ) {
                        return;
                    }
                    random =
                        rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).structs_)) as u8;
                }
                let index = *vector_ModuleTypeIndex::op_index_const((*this).structs_, random as usize);
                Self::GenerateRef_HeapType(
                    this,
                    HeapType::Index(
                        index,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kStruct,
                        kAnySubtype,
                    ),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::kEq => {
                let num_types = vector_ModuleTypeIndex::size((*this).arrays_)
                    .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_)) as u8;
                let emit_i31ref: u8 = 2;
                let fallback_to_eqref: u8 = 1;
                let mut random = rt::rem(
                    DataRange::get_u8(data) as i32,
                    (num_types as i32).wrapping_add(emit_i31ref as i32).wrapping_add(fallback_to_eqref as i32),
                ) as u8;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as i32 >= (num_types as i32).wrapping_add(emit_i31ref as i32) {
                    if Self::GenerateOneOf_HeapType::<12>(
                        this,
                        BodyGen_GenerateRef_alternatives_other.p(),
                        type_,
                        data,
                        nullability,
                    ) {
                        return;
                    }
                    random =
                        rt::rem(DataRange::get_u8(data) as i32, (num_types as i32).wrapping_add(emit_i31ref as i32))
                            as u8;
                }
                if random < num_types {
                    // Using `HeapType(random)` here relies on the assumption that struct
                    // and array types come before signatures.
                    let kind: RefTypeKind = if WasmModuleBuilder::IsArrayType(
                        WasmFunctionBuilder::builder((*this).builder_),
                        random as u32,
                    ) {
                        ref_type_kind::kArray
                    } else if WasmModuleBuilder::IsStructType(
                        WasmFunctionBuilder::builder((*this).builder_),
                        random as u32,
                    ) {
                        ref_type_kind::kStruct
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code")
                    };
                    Self::GenerateRef_HeapType(
                        this,
                        HeapType::Index(
                            ModuleTypeIndex { base: TypeIndex { index: random as u32 } },
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                            kind,
                            kAnySubtype,
                        ),
                        data,
                        nullability,
                    );
                } else {
                    Self::GenerateRef_HeapType(this, kWasmI31Ref.to_HeapType(), data, nullability);
                }
                return;
            }
            generic_kind::kFunc => {
                let mut random = rt::rem(
                    DataRange::get_u8(data) as usize,
                    vector_ModuleTypeIndex::size((*this).functions_).wrapping_add(1),
                ) as u32;
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if random as usize >= vector_ModuleTypeIndex::size((*this).functions_) {
                    if Self::GenerateOneOf_HeapType::<12>(
                        this,
                        BodyGen_GenerateRef_alternatives_func_any.p(),
                        type_,
                        data,
                        nullability,
                    ) {
                        return;
                    }
                    random = rt::rem(DataRange::get_u8(data) as usize, vector_ModuleTypeIndex::size((*this).functions_))
                        as u32;
                }
                let signature_index = *vector_ModuleTypeIndex::op_index_const((*this).functions_, random as usize);
                Self::GenerateRef_HeapType(
                    this,
                    HeapType::Index(
                        signature_index,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kFunction,
                        kAnySubtype,
                    ),
                    data,
                    nullability,
                );
                return;
            }
            generic_kind::kI31 => {
                // Try generating one of the alternatives
                // and continue to the rest of the methods in case it fails.
                if DataRange::get_bool(data)
                    && Self::GenerateOneOf_HeapType::<12>(
                        this,
                        BodyGen_GenerateRef_alternatives_other.p(),
                        type_,
                        data,
                        nullability,
                    )
                {
                    return;
                }
                Self::Generate_ValueType(this, kWasmI32.to_ValueType(), data);
                WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprRefI31);
                return;
            }
            generic_kind::kExn => {
                // TODO(manoskouk): Can we somehow come up with a nontrivial exnref?
                Self::ref_null(this, type_, data);
                if nullability == kNonNullable {
                    WasmFunctionBuilder::Emit((*this).builder_, kExprRefAsNonNull);
                }
                return;
            }
            generic_kind::kExtern
            | generic_kind::kNoExtern
            | generic_kind::kNoFunc
            | generic_kind::kNone
            | generic_kind::kNoExn
            | generic_kind::kNoCont => {
                if on_1 == generic_kind::kExtern {
                    let choice = DataRange::get_u8(data);
                    if choice < 25 {
                        // ~10% chance of extern.convert_any.
                        Self::GenerateRef_HeapType(this, kWasmAnyRef.to_HeapType(), data, kNullable);
                        WasmFunctionBuilder::EmitWithPrefix((*this).builder_, kExprExternConvertAny);
                        if nullability == kNonNullable {
                            WasmFunctionBuilder::Emit((*this).builder_, kExprRefAsNonNull);
                        }
                        return;
                    }
                    // ~80% chance of string.
                    if choice < 230 && (*this).options_.generate_wasm_gc() {
                        let subchoice = (choice as i32 % 7) as u8;
                        match subchoice {
                            0 => {
                                Self::string_cast(this, data);
                                return;
                            }
                            1 => {
                                Self::string_fromcharcode(this, data);
                                return;
                            }
                            2 => {
                                Self::string_fromcodepoint(this, data);
                                return;
                            }
                            3 => {
                                Self::string_concat(this, data);
                                return;
                            }
                            4 => {
                                Self::string_substring(this, data);
                                return;
                            }
                            5 => {
                                Self::string_fromcharcodearray(this, data);
                                return;
                            }
                            6 => {
                                Self::string_fromutf8array(this, data);
                                return;
                            }
                            _ => {}
                        }
                    }
                    // ~10% chance of fallthrough.
                }
                Self::ref_null(this, type_, data);
                if nullability == kNonNullable {
                    WasmFunctionBuilder::Emit((*this).builder_, kExprRefAsNonNull);
                }
                return;
            }
            generic_kind::kCont
            | generic_kind::kString
            | generic_kind::kStringViewWtf8
            | generic_kind::kStringViewWtf16
            | generic_kind::kStringViewIter
            | generic_kind::kWaitqueue
            | generic_kind::kNoWaitqueue => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            generic_kind::kVoid | generic_kind::kTop | generic_kind::kBottom | generic_kind::kExternString => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_GenerateRef_Lambda {
    pub _empty: u8,
}

impl BodyGen_GenerateRef_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: ValueType) -> bool { type_.base.is_defaultable() }
}

///
pub static BodyGen_GenerateRef_alternatives_indexed_type: rt::Const<__Cr_array_b7f31<rt::MemberFn, 15>> =
    rt::Const::new(__Cr_array_b7f31::<rt::MemberFn, 15> {
        __elems_: [
            rt::MemberFn::new(
                BodyGen::get_local_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_get_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_rmw_xchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_rmw_cmpxchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_get_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_rmw_xchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_rmw_cmpxchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_cast_desc_eq_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_get_desc_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_as_non_null_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::new_object_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::br_on_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
        ],
    });

///
pub static BodyGen_GenerateRef_alternatives_func_any: rt::Const<__Cr_array_b7f31<rt::MemberFn, 12>> =
    rt::Const::new(__Cr_array_b7f31::<rt::MemberFn, 12> {
        __elems_: [
            rt::MemberFn::new(
                BodyGen::table_get_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::get_local_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_get_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_rmw_xchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_get_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_rmw_xchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::any_convert_extern_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_as_non_null_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::br_on_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
        ],
    });

///
pub static BodyGen_GenerateRef_alternatives_other: rt::Const<__Cr_array_b7f31<rt::MemberFn, 12>> =
    rt::Const::new(__Cr_array_b7f31::<rt::MemberFn, 12> {
        __elems_: [
            rt::MemberFn::new(
                BodyGen::array_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_get_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_rmw_xchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::array_atomic_rmw_cmpxchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::get_local_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_get_ref_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_get_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_rmw_xchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::struct_atomic_rmw_cmpxchg_ref_plain
                    as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::ref_as_non_null_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
            rt::MemberFn::new(
                BodyGen::br_on_cast_plain as unsafe fn(*mut BodyGen, u32, *mut DataRange, Nullability) -> bool,
            ),
        ],
    });

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateRef(this: *mut Self, data: *mut DataRange) {
        let type_ = *(BodyGen_GenerateRef_top_types.p() as *const HeapType)
            .add(DataRange::get_u8(data) as usize % rt::len(BodyGen_GenerateRef_top_types.p()));
        Self::GenerateRef_HeapType(this, type_, data, kNullable);
    }
}

pub static BodyGen_GenerateRef_top_types: rt::Const<[HeapType; 3]> = rt::Const::new([
    HeapType { base: ValueTypeBase { bit_field_: 5653 } },
    HeapType { base: ValueTypeBase { bit_field_: 5189 } },
    HeapType { base: ValueTypeBase { bit_field_: 6149 } },
]);

impl BodyGen {
    #[inline]
    pub unsafe fn GenerateTypes(ret: *mut vector_ValueType, this: *mut Self, data: *mut DataRange) {
        GenerateTypes(
            ret,
            (*this).options_,
            data,
            vector_ModuleTypeIndex::size(&raw const (*this).function_types_)
                .wrapping_add(vector_ModuleTypeIndex::size((*this).structs_))
                .wrapping_add(vector_ModuleTypeIndex::size((*this).arrays_)) as u32,
        );
    }

    #[inline]
    pub unsafe fn Generate_Vector_const_ValueType(
        this: *mut Self,
        types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        // Maybe emit a multi-value block with the expected return type. Use a
        // non-default value to indicate block generation to avoid recursion when we
        // reach the end of the data.
        let generate_block = DataRange::get_u8(data) as i32 % 32 == 1;
        if generate_block {
            let _rec_scope = rt::scoped(BodyGen_GeneratorRecursionScope::new(this));
            if !Self::recursion_limit_reached(this) {
                let mut param_types = rt::room!(vector_ValueType);
                Self::GenerateTypes(&raw mut param_types, this, data);
                let _param_types = rt::guard(&raw mut param_types);
                let mut i: usize = 0;
                while i < vector_ValueType::size(&raw const param_types) {
                    TypesFixer::FixupValueType(
                        (*this).types_fixer_,
                        vector_ValueType::op_index(&raw mut param_types, i),
                    );
                    i = i.wrapping_add(1);
                }
                Self::Generate_Vector_const_ValueType(
                    this,
                    base_VectorOf_T_256_c0fd9::<ValueType>(&raw mut param_types).to_Vector_const_ValueType_ValueType(),
                    data,
                );
                Self::any_block(
                    this,
                    base_VectorOf_T_256_c0fd9::<ValueType>(&raw mut param_types).to_Vector_const_ValueType_ValueType(),
                    types,
                    data,
                );
                return;
            }
        }
        if types.size() == 0 {
            Self::Generate_ValueType(this, kWasmVoid.base.to_ValueType(), data);
            return;
        }
        if types.size() == 1 {
            Self::Generate_ValueType(this, *types.op_index(0), data);
            return;
        }
        // Split the types in two halves and recursively generate each half.
        // Each half is non empty to ensure termination.
        let split_index = types.size() / 2;
        let lower_half = types.SubVector(0, split_index);
        let upper_half = types.SubVector(split_index, types.size());
        let mut first_range = rt::room!(DataRange);
        DataRange::split(&raw mut first_range, data);
        Self::Generate_Vector_const_ValueType(this, lower_half, &raw mut first_range);
        Self::Generate_Vector_const_ValueType(this, upper_half, data);
    }

    #[inline]
    pub unsafe fn Generate_initializer_list_ValueTypeBase(
        this: *mut Self,
        types: initializer_list<ValueTypeBase>,
        data: *mut DataRange,
    ) {
        let cast_types = base_VectorOf_T_usize_249_128b5::<ValueType>(types.begin() as *const ValueType, types.size());
        Self::Generate_Vector_const_ValueType(this, cast_types, data);
    }

    #[inline]
    pub unsafe fn Consume(this: *mut Self, type_: ValueType) {
        // Try to store the value in a local if there is a local with the same
        // type. TODO(14034): For reference types a local with a super type
        // would also be fine.
        let num_params = Signature::<ValueType>::parameter_count(WasmFunctionBuilder::signature((*this).builder_));
        let mut local_offset: u32 = 0;
        while (local_offset as usize) < vector_ValueType::size(&raw const (*this).locals_) {
            if (*vector_ValueType::op_index(&raw mut (*this).locals_, local_offset as usize)).op_eq(type_) {
                let local_index = local_offset.wrapping_add(num_params as u32);
                WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprLocalSet, local_index);
                return;
            }
            local_offset = local_offset.wrapping_add(1);
        }
        let mut param_index: u32 = 0;
        while (param_index as usize) < num_params {
            if Signature::<ValueType>::GetParam(WasmFunctionBuilder::signature((*this).builder_), param_index as usize)
                .op_eq(type_)
            {
                WasmFunctionBuilder::EmitWithU32V((*this).builder_, kExprLocalSet, param_index);
                return;
            }
            param_index = param_index.wrapping_add(1);
        }
        // No opportunity found to use the value, so just drop it.
        WasmFunctionBuilder::Emit((*this).builder_, kExprDrop);
    }

    /// Emit code to match an arbitrary signature.
    /// TODO(11954): Add the missing reference type conversion/upcasting.
    #[inline]
    pub unsafe fn ConsumeAndGenerate(
        this: *mut Self,
        param_types: base_Vector_d161b<ValueType>,
        return_types: base_Vector_d161b<ValueType>,
        data: *mut DataRange,
    ) {
        // This numeric conversion logic consists of picking exactly one
        // index in the return values and dropping all the values that come
        // before that index. Then we convert the value from that index to the
        // wanted type. If we don't find any value we generate it.
        let primitive = BodyGen_ConsumeAndGenerate_Lambda { _empty: 0 };
        if return_types.size() == 0
            || param_types.size() == 0
            || !BodyGen_ConsumeAndGenerate_Lambda::call(&raw const primitive, *return_types.op_index(0))
        {
            let range_1 = base_Reversed_T_104_58065::<ValueType>(param_types);
            let mut begin_1 = range_1.base_begin_const_9c209();
            let end_1 = range_1.base_end_const_3780d();
            while __Cr_op_ne_T_T_222_31f13::<ValueType>(begin_1, end_1) {
                let type_ = *begin_1.__Cr_op_deref_const_6831b();
                Self::Consume(this, type_);
                reverse_iterator::<*const ValueType>::__Cr_op_inc_f7f1b(&raw mut begin_1);
            }
            Self::Generate_Vector_const_ValueType(this, return_types, data);
            return;
        }
        let mut bottom_primitives: i32 = 0;
        while param_types.size() as i32 > bottom_primitives
            && BodyGen_ConsumeAndGenerate_Lambda::call(
                &raw const primitive,
                *param_types.op_index(bottom_primitives as usize),
            )
        {
            bottom_primitives = bottom_primitives.wrapping_add(1);
        }
        let return_index: i32 =
            if bottom_primitives > 0 { rt::rem(DataRange::get_u8(data) as i32, bottom_primitives) } else { -1 };
        let mut i = param_types.size().wrapping_sub(1) as i32;
        while i > return_index {
            Self::Consume(this, *param_types.op_index(i as usize));
            i = i.wrapping_sub(1);
        }
        let mut i = return_index;
        while i > 0 {
            Self::Convert(this, *param_types.op_index(i as usize), *param_types.op_index(i.wrapping_sub(1) as usize));
            WasmFunctionBuilder::EmitI32Const((*this).builder_, 0);
            WasmFunctionBuilder::Emit((*this).builder_, kExprSelect);
            i = i.wrapping_sub(1);
        }
        if return_index >= 0 {
            Self::Convert(this, *param_types.op_index(0), *return_types.op_index(0));
            Self::Generate_Vector_const_ValueType(this, return_types.op_add(1), data);
        } else {
            Self::Generate_Vector_const_ValueType(this, return_types, data);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyGen_ConsumeAndGenerate_Lambda {
    pub _empty: u8,
}

impl BodyGen_ConsumeAndGenerate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, t: ValueType) -> bool {
        match t.base.kind() {
            kI32 | kI64 | kF32 | kF64 => true,
            _ => false,
        }
    }
}

impl BodyGen {
    #[inline]
    pub unsafe fn InitializeNonDefaultableLocals(this: *mut Self, data: *mut DataRange) {
        let mut i: u32 = 0;
        while (i as usize) < vector_ValueType::size(&raw const (*this).locals_) {
            if !(*vector_ValueType::op_index(&raw mut (*this).locals_, i as usize)).base.is_defaultable() {
                Self::GenerateRef_HeapType(
                    this,
                    (*vector_ValueType::op_index(&raw mut (*this).locals_, i as usize)).heap_type(),
                    data,
                    kNonNullable,
                );
                WasmFunctionBuilder::EmitWithU32V(
                    (*this).builder_,
                    kExprLocalSet,
                    i.wrapping_add(Signature::<ValueType>::parameter_count(WasmFunctionBuilder::signature(
                        (*this).builder_,
                    )) as u32),
                );
            }
            i = i.wrapping_add(1);
        }
        (*this).locals_initialized_ = true;
    }

    #[inline]
    pub unsafe fn recursion_limit_reached(this: *mut Self) -> bool { (*this).recursion_depth >= kMaxRecursionDepth }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGen {
    pub zone_: *mut Zone,
    pub options_: WasmModuleGenerationOptions,
    pub builder_: *mut WasmModuleBuilder,
    pub module_range_: *mut DataRange,
    pub num_functions_: i32,
    pub num_structs_: i32,
    pub num_arrays_: i32,
    /// This will be set to {num_functions_ + num_structs_ + num_arrays_}, IOW
    /// it's the number of types that were generated intentionally up front.
    /// It does not include types that were added on demand later, e.g. for
    /// imports, blocks, and exceptions.
    /// Notably, all signatures up to this index are used by at least one function.
    pub num_types_: i32,
    pub imports_: *mut vector_ExportData,
}

impl ModuleGen {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        options: WasmModuleGenerationOptions,
        fn_: *mut WasmModuleBuilder,
        module_range: *mut DataRange,
        num_functions: i32,
        num_structs: i32,
        num_arrays: i32,
        num_signatures: i32,
    ) -> Self {
        Self {
            zone_: zone,
            options_: options,
            builder_: fn_,
            module_range_: module_range,
            num_functions_: num_functions,
            num_structs_: num_structs,
            num_arrays_: num_arrays,
            num_types_: num_signatures.wrapping_add(num_structs).wrapping_add(num_arrays),
            imports_: std::ptr::null_mut::<vector_ExportData>(),
        }
    }

    /// Generates and adds random number of memories.
    #[inline]
    pub unsafe fn GenerateRandomMemories(this: *mut Self) {
        let num_memories: i32 = 1i32.wrapping_add(DataRange::get_u8((*this).module_range_) as i32 % kMaxMemories);
        for _ in 0..num_memories {
            let random_byte = DataRange::get_u8((*this).module_range_);
            let mem64 = (random_byte & 1) != 0;
            let has_maximum = (random_byte & 2) != 0;
            const { assert!(kV8MaxWasmMemory64Pages <= kMaxUInt32 as usize) };
            let max_supported_pages: u32 = if mem64 { max_mem64_pages() } else { max_mem32_pages() };
            let mut min_pages = DataRange::get_u8((*this).module_range_) as u32;
            if min_pages >= 128 {
                // With a 50% chance, choose a very small number of pages.
                // This allows the differential fuzzing to compare the entire memory
                // ranges without decreasing the performance of the fuzzing too much.
                min_pages = (min_pages % 10).wrapping_add(1);
            } else if min_pages == 127 {
                // With a 1/256 chance, choose a potentially very large number of pages.
                min_pages = rt::rem(
                    DataRange::local_getPseudoRandom_154_0eff5::<4>((*this).module_range_),
                    max_supported_pages.wrapping_add(1),
                );
            }
            if has_maximum {
                let max_pages = min_pages
                    .max(rt::rem(DataRange::get_u32((*this).module_range_), max_supported_pages.wrapping_add(1)));
                if mem64 {
                    WasmModuleBuilder::AddMemory64_u32((*this).builder_, min_pages, max_pages);
                } else {
                    WasmModuleBuilder::AddMemory_u32((*this).builder_, min_pages, max_pages);
                }
            } else if mem64 {
                WasmModuleBuilder::AddMemory64((*this).builder_, min_pages);
            } else {
                WasmModuleBuilder::AddMemory((*this).builder_, min_pages);
            }
        }
    }

    /// Puts the types into random recursive groups.
    #[inline]
    pub unsafe fn GenerateRandomRecursiveGroups(ret: *mut map_u8_u8, this: *mut Self) {
        // (Type_index -> end of explicit rec group).
        map_u8_u8::ctor(ret);
        let _explicit_rec_groups = rt::guard(ret);
        // Exclude types that have already been defined. They should be in
        // legacy/singleton recgroups.
        let mut current_type_index = WasmModuleBuilder::NumTypes((*this).builder_) as u8;
        while (current_type_index as i32) < (*this).num_types_ {
            // First, pick a random start for the next group. We allow it to be
            // beyond the end of types (i.e., we add no further recursive groups).
            // Recgroups are more interesting than non-recgroups, so in 50% of cases
            // we want a recgroup to start right away.
            let mut diceroll = DataRange::get_u8((*this).module_range_);
            let group_start: u8 = if diceroll < 128 {
                current_type_index
            } else {
                (rt::rem(diceroll as i32, (*this).num_types_.wrapping_sub(current_type_index as i32).wrapping_add(1))
                    as u8)
                    .wrapping_add(current_type_index)
            };
            current_type_index = group_start;
            if (group_start as i32) < (*this).num_types_ {
                // If we did not reach the end of the types, pick a random group size.
                // We generate rather few types, and recgroups with some number of
                // types in them are more interesting, so in 50% of cases we want the
                // recgroup to extend all the way to the end.
                diceroll = DataRange::get_u8((*this).module_range_);
                let group_size: u8 = if diceroll < 128 {
                    ((*this).num_types_ as u8).wrapping_sub(group_start)
                } else {
                    rt::rem(diceroll as i32, (*this).num_types_.wrapping_sub(group_start as i32)).wrapping_add(1) as u8
                };
                let mut i = group_start;
                while (i as i32) < (group_start as i32).wrapping_add(group_size as i32) {
                    map_u8_u8::emplace_u8_ref_i32(
                        ret,
                        &raw mut i,
                        &mut (group_start as i32).wrapping_add(group_size as i32).wrapping_sub(1),
                    );
                    i = i.wrapping_add(1);
                }
                WasmModuleBuilder::AddRecursiveTypeGroup((*this).builder_, group_start as u32, group_size as u32);
                current_type_index = current_type_index.wrapping_add(group_size);
            }
        }
        core::mem::forget(_explicit_rec_groups);
    }

    /// Generates and adds random struct types.
    #[inline]
    pub unsafe fn GenerateRandomStructs(
        this: *mut Self,
        explicit_rec_groups: *const map_u8_u8,
        struct_types: *mut vector_ModuleTypeIndex,
    ) {
        let mut current_type_index = WasmModuleBuilder::NumTypes((*this).builder_) as u8;
        let last_struct_type_index = current_type_index.wrapping_add((*this).num_structs_ as u8);
        let mut is_descriptor_for = kNoType;
        let mut parent_descriptor = kNoType;
        while current_type_index < last_struct_type_index {
            let is_descriptor = !is_descriptor_for.op_eq(kNoType);
            let mut next_parent_descriptor = kNoType;
            let rec_group = map_u8_u8::find_u8_ref(explicit_rec_groups, &raw const current_type_index);
            let current_rec_group_end: u8 = if __Cr_op_ne_T_T_02a41::<u8, u8, __tree_node___value_type_u8_u8_void_ptr>(
                rec_group,
                map_u8_u8::end_const::<__tree_node___value_type_u8_u8_void_ptr>(explicit_rec_groups),
            ) {
                (*__map_const_iterator::<__tree_const_iterator_357b>::__Cr_op_arrow_const_58c93(&raw const rec_group))
                    .second
            } else {
                current_type_index
            };
            // Be frugal: only consume one byte of randomness for multiple decisions.
            // We only use two bits for the number of fields (so technically we
            // won't even reach 4 fields in one go, but subtypes will).
            const { assert!(kMaxStructFields <= 4) };
            let config = DataRange::get_u8((*this).module_range_);
            let mut is_final = (config & 3) == 0; // Bits 0-1
            let have_supertype = (config & 4) != 0; // Bit 2
            let mut have_descriptor = (config & 8) != 0; // Bit 3
            let mut num_fields = ((config as i32 >> 4) & 3) as u8; // Bits 4-5
            let mut maybe_supertype = ((config as i32 >> 6) & 3) as u8; // Bits 6-7
            let mut supertype = kNoSuperType;
            let existing_struct_types = vector_ModuleTypeIndex::size(struct_types) as u32;
            if is_descriptor {
                // Supertypes of descriptors must be descriptors themselves. We ensure
                // that by passing it along instead of picking it randomly.
                supertype = parent_descriptor;
                // It'd be nice to support descriptors that have descriptors themselves,
                // but this fuzzer is currently too limited for that: in particular,
                // {can_have_descriptor} would need to look more than one type ahead,
                // or the pre-selected number of structs would need to be allowed to
                // be exceeded.
                have_descriptor = false;
                // Described and descriptor types must have matching finality.
                is_final = (*WasmModuleBuilder::GetType_Unsafe((*this).builder_, is_descriptor_for)).is_final;
            } else if existing_struct_types > 0 && have_supertype {
                supertype = *vector_ModuleTypeIndex::op_index(
                    struct_types,
                    rt::rem(maybe_supertype as u32, existing_struct_types) as usize,
                );
                // A non-descriptor type can't inherit from a descriptor. Fix that
                // if necessary by going back. Due to the way we generate descriptor
                // types here, we know that there's always a non-descriptor right
                // before a descriptor.
                if TypeDefinition::is_descriptor(WasmModuleBuilder::GetType_Unsafe((*this).builder_, supertype)) {
                    maybe_supertype = maybe_supertype.wrapping_sub(1);
                    supertype = *vector_ModuleTypeIndex::op_index(
                        struct_types,
                        rt::rem(maybe_supertype as u32, existing_struct_types) as usize,
                    );
                }
                // If the chosen supertype is final, it can't be a supertype.
                if (*WasmModuleBuilder::GetType_Unsafe((*this).builder_, supertype)).is_final {
                    supertype = kNoSuperType;
                }
            }
            // Can't have a descriptor if this is the last type in the recgroup or
            // the last struct type, or if the chosen supertype has no descriptor.
            let can_have_descriptor = (*v8_flags.p()).wasm_custom_descriptors.to_bool()
                && current_type_index != current_rec_group_end
                && (current_type_index as i32) < (last_struct_type_index as i32).wrapping_sub(1)
                && (supertype.op_eq(kNoSuperType)
                    || TypeDefinition::has_descriptor(WasmModuleBuilder::GetType_Unsafe((*this).builder_, supertype)));
            have_descriptor = have_descriptor && can_have_descriptor;
            'once: {
                if supertype.op_eq(kNoSuperType) {
                    break 'once;
                }
                let supertype_def =
                    WasmModuleBuilder::GetType_Unsafe((*this).builder_, supertype) as *const TypeDefinition;
                // If the chosen supertype has a descriptor, this type must have one
                // too, otherwise that can't be the supertype.
                if TypeDefinition::has_descriptor(supertype_def) {
                    if can_have_descriptor {
                        have_descriptor = true;
                        // We'll generate the descriptor in the next loop iteration.
                        next_parent_descriptor = (*supertype_def).descriptor;
                    } else {
                        supertype = kNoSuperType;
                        break 'once;
                    }
                }
                num_fields = num_fields.wrapping_add(StructTypeBase::field_count(
                    WasmModuleBuilder::GetStructType_ModuleTypeIndex((*this).builder_, supertype)
                        as *const StructTypeBase,
                ) as u8);
            }
            // TODO(42204563): Add support for shared structs.
            let mut struct_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
                (*this).zone_,
                num_fields as u32,
                is_descriptor,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
            // Add all fields from super type.
            let mut field_index: u32 = 0;
            if !supertype.op_eq(kNoSuperType) {
                let parent = WasmModuleBuilder::GetStructType_ModuleTypeIndex((*this).builder_, supertype);
                while field_index < StructTypeBase::field_count(parent as *const StructTypeBase) {
                    // TODO(14034): This could also be any sub type of the supertype's
                    // element type.
                    StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
                        &raw mut struct_builder,
                        StructType::field(parent, field_index),
                        StructTypeBase::mutability(parent as *const StructTypeBase, field_index),
                        0,
                    );
                    field_index = field_index.wrapping_add(1);
                }
            }
            while field_index < num_fields as u32 {
                // Notes:
                // - We allow a type to only have non-nullable fields of types that
                //   are defined earlier. This way we avoid infinite non-nullable
                //   constructions. Also relevant for arrays and functions.
                //   If the current type is a descriptor, "defined earlier" means
                //   "defined before the type being described".
                // - On the other hand, nullable fields can be picked up to the end of
                //   the current recursive group.
                // - We exclude the non-nullable generic types arrayref, anyref,
                //   structref, eqref and externref from the fields of structs and
                //   arrays. This is so that GenerateInitExpr has a way to break a
                //   recursion between a struct/array field and those types
                //   ((ref extern) gets materialized through (ref any)).
                let mut max_non_nullable_type = current_type_index;
                if is_descriptor {
                    max_non_nullable_type = max_non_nullable_type.wrapping_sub(1);
                }
                let type_ = GetValueTypeHelper(
                    (*this).options_,
                    (*this).module_range_,
                    (current_rec_group_end as u32).wrapping_add(1),
                    max_non_nullable_type as u32,
                    kIncludeNumericTypes,
                    kIncludePackedTypes,
                    kExcludeSomeGenerics,
                    kIncludeS128,
                );
                let mutability = DataRange::get_bool((*this).module_range_);
                StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
                    &raw mut struct_builder,
                    type_,
                    mutability,
                    0,
                );
                field_index = field_index.wrapping_add(1);
            }
            let struct_fuz = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
                &raw mut struct_builder,
                kComputeOffsets,
            );
            let index = WasmModuleBuilder::AddStructType((*this).builder_, struct_fuz, is_final, supertype);
            vector_ModuleTypeIndex::__Cr_push_back_T_7444b(struct_types, index);
            if have_descriptor {
                (*WasmModuleBuilder::GetType_Unsafe((*this).builder_, index)).descriptor =
                    ModuleTypeIndex { base: TypeIndex { index: index.base.index.wrapping_add(1) } };
            }
            if is_descriptor {
                (*WasmModuleBuilder::GetType_Unsafe((*this).builder_, index)).describes = is_descriptor_for;
            }
            // Pass along required information to the next iteration, which will
            // generate the descriptor if we decided to have one.
            is_descriptor_for = if have_descriptor { index } else { kNoType };
            parent_descriptor = next_parent_descriptor;
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    /// Creates and adds random array types.
    #[inline]
    pub unsafe fn GenerateRandomArrays(
        this: *mut Self,
        explicit_rec_groups: *const map_u8_u8,
        array_types: *mut vector_ModuleTypeIndex,
    ) {
        let first_array_type_index = WasmModuleBuilder::NumTypes((*this).builder_) as u32;
        let mut current_type_index = first_array_type_index as u8;
        while (current_type_index as i32) < (*this).num_structs_.wrapping_add((*this).num_arrays_) {
            let rec_group = map_u8_u8::find_u8_ref(explicit_rec_groups, &raw const current_type_index);
            let current_rec_group_end: u8 = if __Cr_op_ne_T_T_02a41::<u8, u8, __tree_node___value_type_u8_u8_void_ptr>(
                rec_group,
                map_u8_u8::end_const::<__tree_node___value_type_u8_u8_void_ptr>(explicit_rec_groups),
            ) {
                (*__map_const_iterator::<__tree_const_iterator_357b>::__Cr_op_arrow_const_58c93(&raw const rec_group))
                    .second
            } else {
                current_type_index
            };
            let mut type_ = GetValueTypeHelper(
                (*this).options_,
                (*this).module_range_,
                (current_rec_group_end as u32).wrapping_add(1),
                current_type_index as u32,
                kIncludeNumericTypes,
                kIncludePackedTypes,
                kExcludeSomeGenerics,
                kIncludeS128,
            );
            let mut supertype = kNoSuperType;
            if current_type_index as u32 > first_array_type_index && DataRange::get_bool((*this).module_range_) {
                // Do not include the default array types, because they are final.
                let existing_array_types = current_type_index.wrapping_sub(first_array_type_index as u8);
                supertype = ModuleTypeIndex {
                    base: TypeIndex {
                        index: first_array_type_index.wrapping_add(rt::rem(
                            DataRange::get_u8((*this).module_range_) as i32,
                            existing_array_types as i32,
                        ) as u32),
                    },
                };
                // TODO(14034): This could also be any sub type of the supertype's
                // element type.
                type_ = (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex((*this).builder_, supertype)).element_type();
            }
            let array_fuz = Zone::internal_New_T_102_41a51::<ArrayType>(
                (*this).zone_,
                ArrayType::new(type_, true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            // TODO(14034): Generate some final types too.
            let index = WasmModuleBuilder::AddArrayType((*this).builder_, array_fuz, false, supertype);
            vector_ModuleTypeIndex::__Cr_push_back_T_7444b(array_types, index);
            current_type_index = current_type_index.wrapping_add(1);
        }
    }
}

pub type ModuleGen_SigKind = u32;
impl ModuleGen {
    pub const kFunctionSig: ModuleGen_SigKind = 0;
    pub const kExceptionSig: ModuleGen_SigKind = 1;

    #[inline]
    pub unsafe fn GenerateSig(
        this: *mut Self,
        sig_kind: ModuleGen_SigKind,
        num_types: i32,
    ) -> *mut Signature<ValueType> {
        // Generate enough parameters to spill some to the stack.
        let num_params = DataRange::get_u8((*this).module_range_) as i32 % (kMaxParameters + 1);
        let num_returns: i32 = if sig_kind == Self::kFunctionSig {
            DataRange::get_u8((*this).module_range_) as i32 % (kMaxReturns + 1)
        } else {
            0
        };
        let mut builder =
            SignatureBuilder_FunctionSig_ValueType::new((*this).zone_, num_returns as usize, num_params as usize);
        for _ in 0..num_returns {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(
                &raw mut builder,
                GetValueType((*this).options_, (*this).module_range_, num_types as u32),
            );
        }
        for _ in 0..num_params {
            SignatureBuilder_FunctionSig_ValueType::AddParam(
                &raw mut builder,
                GetValueType((*this).options_, (*this).module_range_, num_types as u32),
            );
        }
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder)
    }

    /// Creates and adds random function signatures.
    #[inline]
    pub unsafe fn GenerateRandomFunctionSigs(
        this: *mut Self,
        explicit_rec_groups: *const map_u8_u8,
        function_signatures: *mut vector_ModuleTypeIndex,
        kIsFinal: bool,
        reference_existing_types: bool,
    ) {
        // Recursive groups consist of recursive types that came with the WasmGC
        // proposal.
        let mut current_type_index = WasmModuleBuilder::NumTypes((*this).builder_) as u8;
        while (current_type_index as i32) < (*this).num_types_ {
            let rec_group = map_u8_u8::find_u8_ref(explicit_rec_groups, &raw const current_type_index);
            let current_rec_group_end: u8 = if __Cr_op_ne_T_T_02a41::<u8, u8, __tree_node___value_type_u8_u8_void_ptr>(
                rec_group,
                map_u8_u8::end_const::<__tree_node___value_type_u8_u8_void_ptr>(explicit_rec_groups),
            ) {
                (*__map_const_iterator::<__tree_const_iterator_357b>::__Cr_op_arrow_const_58c93(&raw const rec_group))
                    .second
            } else {
                current_type_index
            };
            let sig = Self::GenerateSig(
                this,
                Self::kFunctionSig,
                if reference_existing_types { (current_rec_group_end as i32).wrapping_add(1) } else { 0 },
            );
            let signature_index = WasmModuleBuilder::ForceAddSignature((*this).builder_, sig, kIsFinal, kNoSuperType);
            vector_ModuleTypeIndex::__Cr_push_back_T_7444b(function_signatures, signature_index);
            current_type_index = current_type_index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn GenerateRandomExceptions(this: *mut Self, num_exceptions: i32) {
        for _ in 0..num_exceptions {
            let sig = Self::GenerateSig(this, Self::kExceptionSig, (*this).num_types_);
            WasmModuleBuilder::AddTag((*this).builder_, sig);
        }
    }

    #[inline]
    pub unsafe fn AddImportedFunctions(this: *mut Self, imports: *mut vector_ExportData) {
        let kIsFinal = true;
        for import in rt::each(vector_ExportData::begin(imports).__i_, vector_ExportData::end(imports).__i_) {
            (*import).sig_index =
                WasmModuleBuilder::ForceAddSignature((*this).builder_, (*import).sig, kIsFinal, kNoSuperType);
            let mut encoding = wasm_module_builder_import_encoding::kRegular;
            if (*v8_flags.p()).wasm_compact_imports.to_bool() {
                match DataRange::get_u8((*this).module_range_) as i32 % 3 {
                    0 => {
                        encoding = wasm_module_builder_import_encoding::kCompactByModule;
                    }
                    1 => {
                        encoding = wasm_module_builder_import_encoding::kCompactByModuleAndType;
                    }
                    2 => {
                        encoding = wasm_module_builder_import_encoding::kRegular;
                    }
                    _ => {}
                }
            }
            let index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
                (*this).builder_,
                <basic_string<i8>>::to_string_view(&raw const (*import).name),
                (*import).sig,
                <basic_string<i8>>::to_string_view(&raw const (*import).module_name),
                /* force_new_sig= */ false,
                encoding,
            );
            (*import).index = index;
        }
        (*this).imports_ = imports;
    }

    /// Adds the "wasm:js-string" imports to the module.
    #[inline]
    pub unsafe fn AddImportedStringImports(this: *mut Self) -> StringImports {
        let mut strings = rt::room!(StringImports);
        strings.array_i8 = ModuleGen_AddImportedStringImports_kArrayI8;
        strings.array_i16 = ModuleGen_AddImportedStringImports_kArrayI16;
        // Shorthands: "r" = nullable "externref",
        // "e" = non-nullable "ref extern".
        // The signatures of compile-time imports must be defined in singleton
        // recgroups, so we can't allow them to get deduplicated against existing
        // signatures that might be in nontrivial recgroups. However, compile-time
        // imports with identical signatures can share the same singleton-recgroup
        // signature, which also enables compact imports by module and type (0x7E).
        let sig_e_r = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_e_r.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_i_r = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_i_r.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_e_i = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_e_i.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_i_ri = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_i_ri.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_e_rr = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_e_rr.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_e_rii = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_e_rii.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_i_rr = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_i_rr.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_from_a16 = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_from_a16.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_into_a16 = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_into_a16.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_into_a8 = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_into_a8.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_to_a8 = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_to_a8.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let sig_from_a8 = WasmModuleBuilder::ForceAddSignature(
            (*this).builder_,
            ModuleGen_AddImportedStringImports_kSig_from_a8.p(),
            ModuleGen_AddImportedStringImports_kIsFinal,
            kNoSuperType,
        );
        let compact_mode = if (*v8_flags.p()).wasm_compact_imports.to_bool() {
            DataRange::get_u8((*this).module_range_) as i32 % 4
        } else {
            4i32
        } as u8;
        let pick_encoding = ModuleGen_AddImportedStringImports_Lambda { compact_mode: &raw const compact_mode };
        strings.cast = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"cast".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            sig_e_r,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.test = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"test".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            sig_i_r,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.length = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"length".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            sig_i_r,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.fromCharCode = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fromCharCode".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            sig_e_i,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, true),
        );
        strings.fromCodePoint = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fromCodePoint".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            sig_e_i,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, true),
        );
        strings.charCodeAt = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"charCodeAt".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            sig_i_ri,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, true),
        );
        strings.codePointAt = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"codePointAt".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            sig_i_ri,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, true),
        );
        strings.concat = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"concat".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            sig_e_rr,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.substring = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"substring".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            sig_e_rii,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.equals = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"equals".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            sig_i_rr,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, true),
        );
        strings.compare = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"compare".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            sig_i_rr,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, true),
        );
        strings.fromCharCodeArray = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fromCharCodeArray".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            sig_from_a16,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.intoCharCodeArray = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"intoCharCodeArray".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            sig_into_a16,
            *ModuleGen_AddImportedStringImports_kJsString.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.measureStringAsUTF8 = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"measureStringAsUTF8".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            sig_i_r,
            *ModuleGen_AddImportedStringImports_kTextEncoder.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.encodeStringIntoUTF8Array = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"encodeStringIntoUTF8Array".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            sig_into_a8,
            *ModuleGen_AddImportedStringImports_kTextEncoder.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.encodeStringToUTF8Array = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"encodeStringToUTF8Array".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
            sig_to_a8,
            *ModuleGen_AddImportedStringImports_kTextEncoder.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings.decodeStringFromUTF8Array = WasmModuleBuilder::AddImport(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"decodeStringFromUTF8Array".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            sig_from_a8,
            *ModuleGen_AddImportedStringImports_kTextDecoder.p(),
            ModuleGen_AddImportedStringImports_Lambda::call(&raw const pick_encoding, false),
        );
        strings
    }
}

pub const ModuleGen_AddImportedStringImports_kArrayI8: ModuleTypeIndex =
    ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const ModuleGen_AddImportedStringImports_kArrayI16: ModuleTypeIndex =
    ModuleTypeIndex { base: TypeIndex { index: 1 } };

pub const ModuleGen_AddImportedStringImports_kRefExtern: ValueType =
    ValueType { base: ValueTypeBase { bit_field_: 6145 } };

pub const ModuleGen_AddImportedStringImports_kExternRef: ValueType =
    ValueType { base: ValueTypeBase { bit_field_: 6149 } };

pub const ModuleGen_AddImportedStringImports_kI32: ValueType = ValueType { base: ValueTypeBase { bit_field_: 11808 } };

pub const ModuleGen_AddImportedStringImports_kRefA8: ValueType = ValueType { base: ValueTypeBase { bit_field_: 195 } };

pub const ModuleGen_AddImportedStringImports_kRefNullA8: ValueType =
    ValueType { base: ValueTypeBase { bit_field_: 199 } };

pub const ModuleGen_AddImportedStringImports_kRefNullA16: ValueType =
    ValueType { base: ValueTypeBase { bit_field_: 711 } };

/// Shorthands: "r" = nullable "externref",
/// "e" = non-nullable "ref extern".
pub static ModuleGen_AddImportedStringImports_kReps_e_i: rt::Const<[ValueType; 2]> =
    rt::Const::new([ModuleGen_AddImportedStringImports_kRefExtern, ModuleGen_AddImportedStringImports_kI32]);

pub static ModuleGen_AddImportedStringImports_kReps_e_rr: rt::Const<[ValueType; 3]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kRefExtern,
    ModuleGen_AddImportedStringImports_kExternRef,
    ModuleGen_AddImportedStringImports_kExternRef,
]);

pub static ModuleGen_AddImportedStringImports_kReps_e_rii: rt::Const<[ValueType; 4]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kRefExtern,
    ModuleGen_AddImportedStringImports_kExternRef,
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kI32,
]);

pub static ModuleGen_AddImportedStringImports_kReps_i_ri: rt::Const<[ValueType; 3]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kExternRef,
    ModuleGen_AddImportedStringImports_kI32,
]);

pub static ModuleGen_AddImportedStringImports_kReps_i_rr: rt::Const<[ValueType; 3]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kExternRef,
    ModuleGen_AddImportedStringImports_kExternRef,
]);

pub static ModuleGen_AddImportedStringImports_kReps_from_a16: rt::Const<[ValueType; 4]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kRefExtern,
    ModuleGen_AddImportedStringImports_kRefNullA16,
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kI32,
]);

pub static ModuleGen_AddImportedStringImports_kReps_from_a8: rt::Const<[ValueType; 4]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kRefExtern,
    ModuleGen_AddImportedStringImports_kRefNullA8,
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kI32,
]);

pub static ModuleGen_AddImportedStringImports_kReps_into_a16: rt::Const<[ValueType; 4]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kExternRef,
    ModuleGen_AddImportedStringImports_kRefNullA16,
    ModuleGen_AddImportedStringImports_kI32,
]);

pub static ModuleGen_AddImportedStringImports_kReps_into_a8: rt::Const<[ValueType; 4]> = rt::Const::new([
    ModuleGen_AddImportedStringImports_kI32,
    ModuleGen_AddImportedStringImports_kExternRef,
    ModuleGen_AddImportedStringImports_kRefNullA8,
    ModuleGen_AddImportedStringImports_kI32,
]);

pub static ModuleGen_AddImportedStringImports_kReps_to_a8: rt::Const<[ValueType; 2]> =
    rt::Const::new([ModuleGen_AddImportedStringImports_kRefA8, ModuleGen_AddImportedStringImports_kExternRef]);

pub static ModuleGen_AddImportedStringImports_kSig_e_i: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 1,
        reps_: ModuleGen_AddImportedStringImports_kReps_e_i.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_e_r: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 1,
        reps_: ModuleGen_AddImportedStringImports_kReps_e_rr.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_e_rr: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 2,
        reps_: ModuleGen_AddImportedStringImports_kReps_e_rr.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_e_rii: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 3,
        reps_: ModuleGen_AddImportedStringImports_kReps_e_rii.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_i_r: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 1,
        reps_: ModuleGen_AddImportedStringImports_kReps_i_ri.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_i_ri: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 2,
        reps_: ModuleGen_AddImportedStringImports_kReps_i_ri.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_i_rr: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 2,
        reps_: ModuleGen_AddImportedStringImports_kReps_i_rr.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_from_a16: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 3,
        reps_: ModuleGen_AddImportedStringImports_kReps_from_a16.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_from_a8: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 3,
        reps_: ModuleGen_AddImportedStringImports_kReps_from_a8.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_into_a16: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 3,
        reps_: ModuleGen_AddImportedStringImports_kReps_into_a16.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_into_a8: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 3,
        reps_: ModuleGen_AddImportedStringImports_kReps_into_a8.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kSig_to_a8: rt::Const<Signature<ValueType>> =
    rt::Const::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 1,
        reps_: ModuleGen_AddImportedStringImports_kReps_to_a8.p() as *const ValueType,
    });

pub static ModuleGen_AddImportedStringImports_kJsString: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"wasm:js-string".as_ptr(),
        __size_: 14,
        _of: std::marker::PhantomData,
    });

pub static ModuleGen_AddImportedStringImports_kTextDecoder: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"wasm:text-decoder".as_ptr(),
        __size_: 17,
        _of: std::marker::PhantomData,
    });

pub static ModuleGen_AddImportedStringImports_kTextEncoder: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"wasm:text-encoder".as_ptr(),
        __size_: 17,
        _of: std::marker::PhantomData,
    });

/// The signatures of compile-time imports must be defined in singleton
/// recgroups, so we can't allow them to get deduplicated against existing
/// signatures that might be in nontrivial recgroups. However, compile-time
/// imports with identical signatures can share the same singleton-recgroup
/// signature, which also enables compact imports by module and type (0x7E).
pub const ModuleGen_AddImportedStringImports_kIsFinal: bool = true;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGen_AddImportedStringImports_Lambda {
    pub compact_mode: *const u8,
}

impl ModuleGen_AddImportedStringImports_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, shares_sig_with_neighbor: bool) -> WasmModuleBuilder_ImportEncoding {
        match *(*this).compact_mode {
            0 => {
                if shares_sig_with_neighbor {
                    wasm_module_builder_import_encoding::kCompactByModuleAndType
                } else {
                    wasm_module_builder_import_encoding::kCompactByModule
                }
            }
            1 => wasm_module_builder_import_encoding::kCompactByModule,
            2 => wasm_module_builder_import_encoding::kCompactByModuleAndType,
            3 => {
                if shares_sig_with_neighbor {
                    return wasm_module_builder_import_encoding::kCompactByModuleAndType;
                }
                wasm_module_builder_import_encoding::kRegular
            }
            _ => wasm_module_builder_import_encoding::kRegular,
        }
    }
}

impl ModuleGen {
    #[inline]
    pub unsafe fn FixupTypeDefinitions(this: *mut Self, fixer: *mut TypesFixer) {
        TypesFixer::Init(fixer, (*this).builder_);
        let num_types = WasmModuleBuilder::NumTypes((*this).builder_) as u32;
        for i in 0..num_types {
            TypesFixer::FixupTypedef(
                fixer,
                WasmModuleBuilder::GetType_Unsafe((*this).builder_, ModuleTypeIndex { base: TypeIndex { index: i } }),
            );
        }
    }

    /// Creates and adds random tables.
    #[inline]
    pub unsafe fn GenerateRandomTables(
        this: *mut Self,
        array_types: *const vector_ModuleTypeIndex,
        struct_types: *const vector_ModuleTypeIndex,
        types_fixer: *const TypesFixer,
    ) {
        let num_tables = (DataRange::get_u8((*this).module_range_) as i32 % kMaxTables).wrapping_add(1);
        let mut are_table64 = DataRange::get_u8((*this).module_range_) as i32;
        const { assert!(kMaxTables <= 8, "Too many tables. Use more random bits to choose their address type.") };
        let max_table_size = MaxTableSize();
        for i in 0..num_tables {
            let min_size = if i == 0 {
                (*this).num_functions_
            } else {
                rt::rem(DataRange::get_u8((*this).module_range_) as i32, max_table_size)
            } as u32;
            let max_size: u32 = rt::rem(
                DataRange::get_u8((*this).module_range_) as u32,
                (max_table_size as u32).wrapping_sub(min_size),
            )
            .wrapping_add(min_size);
            // Table 0 is always funcref. This guarantees that
            // - call_indirect has at least one funcref table to work with,
            // - we have a place to reference all functions in the program, so they
            //   count as "declared" for ref.func.
            let force_funcref = i == 0;
            let mut type_: ValueType = if force_funcref {
                kWasmFuncRef.base.to_ValueType()
            } else {
                GetValueTypeHelper(
                    (*this).options_,
                    (*this).module_range_,
                    (*this).num_types_ as u32,
                    (*this).num_types_ as u32,
                    kExcludeNumericTypes,
                    kExcludePackedTypes,
                    kIncludeAllGenerics,
                    kIncludeS128,
                )
            };
            TypesFixer::FixupValueType(types_fixer, &raw mut type_);
            let use_initializer = !type_.base.is_defaultable() || DataRange::get_bool((*this).module_range_);
            let use_table64 = (are_table64 & 1) != 0;
            are_table64 >>= 1;
            let address_type: AddressType = if use_table64 { address_type::kI64 } else { address_type::kI32 };
            let table_index: u32 = if use_initializer {
                WasmModuleBuilder::AddTable_ValueType_u32_u32_WasmInitExpr_AddressType(
                    (*this).builder_,
                    type_,
                    min_size,
                    max_size,
                    GenerateInitExpr(
                        (*this).zone_,
                        (*this).module_range_,
                        (*this).builder_,
                        type_,
                        struct_types,
                        array_types,
                        0,
                    ),
                    address_type,
                )
            } else {
                WasmModuleBuilder::AddTable_ValueType_u32_u32_AddressType(
                    (*this).builder_,
                    type_,
                    min_size,
                    max_size,
                    address_type,
                )
            };
            if type_.base.is_reference_to(generic_kind::kFunc) {
                // For function tables, initialize them with functions from the program.
                // Currently, the fuzzer assumes that every funcref/(ref func) table
                // contains the functions in the program in the order they are defined.
                // TODO(11954): Consider generalizing this.
                let init_expr: WasmInitExpr = if WasmModuleBuilder::IsTable64((*this).builder_, table_index) {
                    WasmInitExpr::new_isize(0)
                } else {
                    WasmInitExpr::new_i32(0)
                };
                rt::local!(segment, WasmModuleBuilder_WasmElemSegment);
                WasmModuleBuilder_WasmElemSegment::ctor_Zone_ptr_ValueType_u32_WasmInitExpr(
                    segment,
                    (*this).zone_,
                    type_,
                    table_index,
                    init_expr,
                );
                for entry_index in 0..min_size as i32 {
                    ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::emplace_back_Kind_i32(
                        &raw mut (*segment).entries,
                        &mut WasmModuleBuilder_WasmElemSegment_Entry::kRefFuncEntry,
                        &mut WasmModuleBuilder::NumImportedFunctions((*this).builder_)
                            .wrapping_add(rt::rem(entry_index, (*this).num_functions_)),
                    );
                }
                {
                    rt::local!(t_1, WasmModuleBuilder_WasmElemSegment);
                    WasmModuleBuilder::AddElementSegment((*this).builder_, {
                        WasmModuleBuilder_WasmElemSegment::ctor(t_1, segment);
                        t_1
                    });
                }
            }
        }
    }

    /// Creates and adds random globals.
    #[inline]
    pub unsafe fn GenerateRandomGlobals(
        ret: *mut tuple_vector_ValueType_vector_u8,
        this: *mut Self,
        array_types: *const vector_ModuleTypeIndex,
        struct_types: *const vector_ModuleTypeIndex,
        types_fixer: *const TypesFixer,
    ) {
        let num_globals = DataRange::get_u8((*this).module_range_) as i32 % (kMaxGlobals + 1);
        let mut globals = vector_ValueType::new();
        let _globals = rt::guard(&raw mut globals);
        let mut mutable_globals = vector_JsType::new();
        let _mutable_globals = rt::guard(&raw mut mutable_globals);
        vector_ValueType::__Cr_reserve_usize_4df19(&raw mut globals, num_globals as usize);
        vector_JsType::__Cr_reserve_usize_4df19(&raw mut mutable_globals, num_globals as usize);
        for i in 0..num_globals {
            let mut type_ = GetValueType((*this).options_, (*this).module_range_, (*this).num_types_ as u32);
            TypesFixer::FixupValueType(types_fixer, &raw mut type_);
            // 1/8 of globals are immutable.
            let mutability = DataRange::get_u8((*this).module_range_) as i32 % 8 != 0;
            WasmModuleBuilder::AddGlobal(
                (*this).builder_,
                type_,
                mutability,
                GenerateInitExpr(
                    (*this).zone_,
                    (*this).module_range_,
                    (*this).builder_,
                    type_,
                    struct_types,
                    array_types,
                    0,
                ),
            );
            vector_ValueType::__Cr_push_back_T_7444b(&raw mut globals, type_);
            if mutability {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut mutable_globals, i as u8);
            }
        }
        tuple_vector_ValueType_vector_u8::ctor_6558(ret, &raw mut globals, &raw mut mutable_globals);
    }
}

pub unsafe fn GenerateStructNewInitExpr(
    zone: *mut Zone,
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    index: ModuleTypeIndex,
    structs: *const vector_ModuleTypeIndex,
    arrays: *const vector_ModuleTypeIndex,
    recursion_depth: u32,
) -> WasmInitExpr {
    let struct_type = WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, index);
    let use_new_default = __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_d7e9c(
        StructType::fields(struct_type).base_begin_const_9c209(),
        StructType::fields(struct_type).base_end_const_3780d(),
        GenerateStructNewInitExpr_Lambda { _empty: 0 },
    ) && DataRange::get_bool(range);
    if use_new_default {
        let struct_def = WasmModuleBuilder::GetType_Unsafe(builder, index) as *const TypeDefinition;
        if TypeDefinition::has_descriptor(struct_def) {
            let type_ = ValueType::Ref_ModuleTypeIndex(
                (*struct_def).descriptor,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
            )
            .AsExact(kExact);
            let descriptor =
                GenerateInitExpr(zone, range, builder, type_, structs, arrays, recursion_depth.wrapping_add(1));
            return WasmInitExpr::StructNewDefaultDesc(zone, index, descriptor);
        }
        WasmInitExpr::StructNewDefault(index)
    } else {
        let elements =
            Zone::internal_New_T_102_41a51::<ZoneVector<WasmInitExpr>>(zone, ZoneVector::<WasmInitExpr>::new(zone));
        let field_count = StructTypeBase::field_count(struct_type as *const StructTypeBase) as i32;
        for field_index in 0..field_count {
            ZoneVector::<WasmInitExpr>::internal_push_back_T_ed28d(
                elements,
                &mut GenerateInitExpr(
                    zone,
                    range,
                    builder,
                    StructType::field(struct_type, field_index as u32),
                    structs,
                    arrays,
                    recursion_depth.wrapping_add(1),
                ),
            );
        }
        let struct_def = WasmModuleBuilder::GetType_Unsafe(builder, index) as *const TypeDefinition;
        if TypeDefinition::has_descriptor(struct_def) {
            let type_ = ValueType::Ref_ModuleTypeIndex(
                (*struct_def).descriptor,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ref_type_kind::kStruct,
            )
            .AsExact(kExact);
            ZoneVector::<WasmInitExpr>::internal_push_back_T_ed28d(
                elements,
                &mut GenerateInitExpr(zone, range, builder, type_, structs, arrays, recursion_depth.wrapping_add(1)),
            );
            return WasmInitExpr::StructNewDesc(index, elements);
        }
        WasmInitExpr::StructNew(index, elements)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStructNewInitExpr_Lambda {
    pub _empty: u8,
}

impl GenerateStructNewInitExpr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: ValueType) -> bool { type_.base.is_defaultable() }
}

pub unsafe fn GenerateArrayInitExpr(
    zone: *mut Zone,
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    index: ModuleTypeIndex,
    structs: *const vector_ModuleTypeIndex,
    arrays: *const vector_ModuleTypeIndex,
    recursion_depth: u32,
) -> WasmInitExpr {
    let kMaxArrayLength: i32 = 20;
    let choice = (DataRange::get_u8(range) as i32 % 3) as u8;
    let element_type = (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, index)).element_type();
    if choice == 0 {
        let mut element_count = (DataRange::get_u8(range) as i32 % kMaxArrayLength) as usize;
        if !element_type.base.is_defaultable() {
            // If the element type is not defaultable, limit the size to 0 or 1
            // to prevent having to create too many such elements on the value
            // stack. (With multiple non-nullable references, this can explode
            // in size very quickly.)
            element_count = element_count % 2;
        }
        let elements =
            Zone::internal_New_T_102_41a51::<ZoneVector<WasmInitExpr>>(zone, ZoneVector::<WasmInitExpr>::new(zone));
        for _ in 0..element_count {
            ZoneVector::<WasmInitExpr>::internal_push_back_T_ed28d(
                elements,
                &mut GenerateInitExpr(
                    zone,
                    range,
                    builder,
                    element_type,
                    structs,
                    arrays,
                    recursion_depth.wrapping_add(1),
                ),
            );
        }
        WasmInitExpr::ArrayNewFixed(index, elements)
    } else if choice == 1 || !element_type.base.is_defaultable() {
        // TODO(14034): Add other int expressions to length (same below).
        let length = WasmInitExpr::new_i32(DataRange::get_u8(range) as i32 % kMaxArrayLength);
        let init =
            GenerateInitExpr(zone, range, builder, element_type, structs, arrays, recursion_depth.wrapping_add(1));
        WasmInitExpr::ArrayNew(zone, index, init, length)
    } else {
        let length = WasmInitExpr::new_i32(DataRange::get_u8(range) as i32 % kMaxArrayLength);
        WasmInitExpr::ArrayNewDefault(zone, index, length)
    }
}

pub unsafe fn GenerateInitExpr(
    zone: *mut Zone,
    range: *mut DataRange,
    builder: *mut WasmModuleBuilder,
    type_: ValueType,
    structs: *const vector_ModuleTypeIndex,
    arrays: *const vector_ModuleTypeIndex,
    recursion_depth: u32,
) -> WasmInitExpr {
    let on_3 = type_.base.kind();
    match on_3 {
        kI8 | kI16 | kI32 => {
            if DataRange::size(range) == 0 || recursion_depth >= kMaxRecursionDepth {
                return WasmInitExpr::new_i32(0);
            }
            // 50% to generate a constant, 50% to generate a binary operator.
            let choice = (DataRange::get_u8(range) as i32 % 6) as u8;
            match choice {
                0 | 1 | 2 => {
                    if choice as i32 % 2 == 0 && WasmModuleBuilder::NumGlobals(builder) != 0 {
                        // Search for a matching global to emit a global.get.
                        let num_globals = WasmModuleBuilder::NumGlobals(builder);
                        let start_index: i32 = rt::rem(DataRange::get_u8(range) as i32, num_globals);
                        for i in 0..num_globals {
                            let index: i32 = rt::rem(start_index.wrapping_add(i), num_globals);
                            if WasmModuleBuilder::GetGlobalType(builder, index as u32).op_eq(type_)
                                && !WasmModuleBuilder::IsMutableGlobal(builder, index as u32)
                            {
                                return WasmInitExpr::GlobalGet(index as u32);
                            }
                        }
                        // Fall back to constant if no matching global was found.
                    }
                    return WasmInitExpr::new_i32(DataRange::local_getPseudoRandom_154_2f9b3::<4>(range));
                }
                _ => {
                    let op: WasmInitExpr_Operator = if choice == 3 {
                        WasmInitExpr::kI32Add
                    } else if choice == 4 {
                        WasmInitExpr::kI32Sub
                    } else {
                        WasmInitExpr::kI32Mul
                    };
                    return WasmInitExpr::Binop(
                        zone,
                        op,
                        GenerateInitExpr(
                            zone,
                            range,
                            builder,
                            kWasmI32.to_ValueType(),
                            structs,
                            arrays,
                            recursion_depth.wrapping_add(1),
                        ),
                        GenerateInitExpr(
                            zone,
                            range,
                            builder,
                            kWasmI32.to_ValueType(),
                            structs,
                            arrays,
                            recursion_depth.wrapping_add(1),
                        ),
                    );
                }
            }
        }
        kI64 => {
            if DataRange::size(range) == 0 || recursion_depth >= kMaxRecursionDepth {
                return WasmInitExpr::new_isize(0);
            }
            // 50% to generate a constant, 50% to generate a binary operator.
            let choice = (DataRange::get_u8(range) as i32 % 6) as u8;
            match choice {
                0 | 1 | 2 => return WasmInitExpr::new_isize(DataRange::get_isize(range)),
                _ => {
                    let op: WasmInitExpr_Operator = if choice == 3 {
                        WasmInitExpr::kI64Add
                    } else if choice == 4 {
                        WasmInitExpr::kI64Sub
                    } else {
                        WasmInitExpr::kI64Mul
                    };
                    return WasmInitExpr::Binop(
                        zone,
                        op,
                        GenerateInitExpr(
                            zone,
                            range,
                            builder,
                            kWasmI64.to_ValueType(),
                            structs,
                            arrays,
                            recursion_depth.wrapping_add(1),
                        ),
                        GenerateInitExpr(
                            zone,
                            range,
                            builder,
                            kWasmI64.to_ValueType(),
                            structs,
                            arrays,
                            recursion_depth.wrapping_add(1),
                        ),
                    );
                }
            }
        }
        kF16 | kF32 => return WasmInitExpr::new(0.0),
        kF64 => return WasmInitExpr::new_f64(0.0),
        kS128 => {
            let mut s128_const: [u8; kSimd128Size as usize] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            return {
                rt::local!(v_1, WasmInitExpr);
                WasmInitExpr::ctor(v_1, &raw mut s128_const as *mut u8);
                *v_1
            };
        }
        kRefNull | kRef | kVoid | kTop | kBottom => {
            if on_3 == kRefNull {
                let null_only = type_.base.is_none_type();
                if DataRange::size(range) == 0
                    || recursion_depth >= kMaxRecursionDepth
                    || null_only
                    || DataRange::get_u8(range) as i32 % 4 == 0
                {
                    return WasmInitExpr::RefNullConst(type_.heap_type());
                }
            }
            if matches!(on_3, kRefNull | kRef) {
                if type_.base.has_index() {
                    let index = type_.ref_index();
                    if WasmModuleBuilder::IsStructType_ModuleTypeIndex(builder, index) {
                        return GenerateStructNewInitExpr(
                            zone,
                            range,
                            builder,
                            index,
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    } else if WasmModuleBuilder::IsArrayType_ModuleTypeIndex(builder, index) {
                        return GenerateArrayInitExpr(zone, range, builder, index, structs, arrays, recursion_depth);
                    } else {
                        for i in 0..WasmModuleBuilder::NumDeclaredFunctions(builder) {
                            if WasmFunctionBuilder::sig_index(WasmModuleBuilder::GetFunction(builder, i as u32))
                                .op_eq(index)
                            {
                                return WasmInitExpr::RefFuncConst(
                                    WasmModuleBuilder::NumImportedFunctions(builder).wrapping_add(i) as u32,
                                );
                            }
                        }
                        // There has to be at least one function per signature, otherwise
                        // the init expression is unable to generate a non-nullable
                        // reference with the correct type.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                let on_2 = type_.base.generic_kind();
                match on_2 {
                    generic_kind::kStruct => {
                        let index = *vector_ModuleTypeIndex::op_index_const(
                            structs,
                            rt::rem(DataRange::get_u8(range) as usize, vector_ModuleTypeIndex::size(structs)),
                        );
                        return GenerateStructNewInitExpr(
                            zone,
                            range,
                            builder,
                            index,
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    }
                    generic_kind::kAny | generic_kind::kEq => {
                        if on_2 == generic_kind::kAny {
                            // Do not use 0 as the determining value here, otherwise an exhausted
                            // {range} will generate an infinite recursion with the {kExtern}
                            // case.
                            if recursion_depth < kMaxRecursionDepth
                                && DataRange::size(range) > 0
                                && DataRange::get_u8(range) as i32 % 4 == 3
                            {
                                return WasmInitExpr::AnyConvertExtern(
                                    zone,
                                    GenerateInitExpr(
                                        zone,
                                        range,
                                        builder,
                                        ValueType::RefMaybeNull(kWasmExternRef.to_HeapType(), type_.base.nullability()),
                                        structs,
                                        arrays,
                                        recursion_depth.wrapping_add(1),
                                    ),
                                );
                            }
                        }
                        let choice = (DataRange::get_u8(range) as i32 % 3) as u8;
                        let subtype = (if choice == 0 {
                            kWasmI31Ref
                        } else if choice == 1 {
                            kWasmArrayRef
                        } else {
                            kWasmStructRef
                        })
                        .to_HeapType();
                        return GenerateInitExpr(
                            zone,
                            range,
                            builder,
                            ValueType::RefMaybeNull(subtype, type_.base.nullability()),
                            structs,
                            arrays,
                            recursion_depth,
                        );
                    }
                    generic_kind::kFunc => {
                        let index: u32 = rt::rem(
                            DataRange::get_u32(range),
                            WasmModuleBuilder::NumDeclaredFunctions(builder)
                                .wrapping_add(WasmModuleBuilder::NumImportedFunctions(builder))
                                as u32,
                        );
                        return WasmInitExpr::RefFuncConst(index);
                    }
                    generic_kind::kExtern => {
                        return WasmInitExpr::ExternConvertAny(
                            zone,
                            GenerateInitExpr(
                                zone,
                                range,
                                builder,
                                ValueType::RefMaybeNull(kWasmAnyRef.to_HeapType(), type_.base.nullability()),
                                structs,
                                arrays,
                                recursion_depth.wrapping_add(1),
                            ),
                        );
                    }
                    generic_kind::kI31 => {
                        return WasmInitExpr::RefI31(
                            zone,
                            GenerateInitExpr(
                                zone,
                                range,
                                builder,
                                kWasmI32.to_ValueType(),
                                structs,
                                arrays,
                                recursion_depth.wrapping_add(1),
                            ),
                        );
                    }
                    generic_kind::kArray => {
                        let index = *vector_ModuleTypeIndex::op_index_const(
                            arrays,
                            rt::rem(DataRange::get_u8(range) as usize, vector_ModuleTypeIndex::size(arrays)),
                        );
                        return GenerateArrayInitExpr(zone, range, builder, index, structs, arrays, recursion_depth);
                    }
                    // Handled above.
                    generic_kind::kNone
                    | generic_kind::kNoFunc
                    | generic_kind::kNoExtern
                    | generic_kind::kNoCont
                    | generic_kind::kNoExn
                    | generic_kind::kVoid
                    | generic_kind::kTop
                    | generic_kind::kBottom
                    | generic_kind::kExternString => {
                        // Internal sentinels.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    generic_kind::kExn
                    | generic_kind::kCont
                    | generic_kind::kString
                    | generic_kind::kWaitqueue
                    | generic_kind::kNoWaitqueue
                    | generic_kind::kStringViewWtf8
                    | generic_kind::kStringViewWtf16
                    | generic_kind::kStringViewIter => {
                        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                    }
                    _ => {}
                }
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GenerateRandomWasmModule(
    zone: *mut Zone,
    options: WasmModuleGenerationOptions,
    data: base_Vector_d161b<u8>,
    module_exports: *mut vector_ExportData,
    module_imports: *mut vector_ExportData,
) -> base_Vector_02473<u8> {
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    // Split input data in two parts:
    // - One for the "module" (types, globals, ..)
    // - One for all the function bodies
    // This prevents using a too large portion on the module resulting in
    // uninteresting function bodies.
    rt::local!(module_range, DataRange);
    DataRange::ctor(module_range, data, -1);
    let mut functions_range = rt::room!(DataRange);
    DataRange::split(&raw mut functions_range, module_range);
    let mut function_signatures = vector_ModuleTypeIndex::new();
    let _function_signatures = rt::guard(&raw mut function_signatures);
    // At least 1 function is needed.
    let max_num_functions = MaxNumOfFunctions();
    let _cmp = CmpGEImpl_i32_i32(max_num_functions, 1);
    rt::check!(_cmp, V8_Fatal, c"max_num_functions >= 1");
    let num_functions: i32 = 1i32.wrapping_add(rt::rem(DataRange::get_u8(module_range) as i32, max_num_functions));
    // In case of WasmGC expressions:
    // Add struct and array types first so that we get a chance to generate
    // these types in function signatures.
    // Currently, `BodyGen` assumes this order for struct/array/signature
    // definitions.
    // Otherwise, for non-WasmGC we can't use structs/arrays.
    let mut num_structs: i32 = 0;
    let mut num_arrays: i32 = 0;
    let mut array_types = vector_ModuleTypeIndex::new();
    let _array_types = rt::guard(&raw mut array_types);
    let mut struct_types = vector_ModuleTypeIndex::new();
    let _struct_types = rt::guard(&raw mut struct_types);
    // In case of WasmGC expressions:
    // We always add two default array types with mutable i8 and i16 elements,
    // respectively.
    let kNumDefaultArrayTypesForWasmGC: u8 = 2;
    if options.generate_wasm_gc() {
        // We need at least one struct and one array in order to support
        // WasmInitExpr for abstract types.
        num_structs = 1i32.wrapping_add(DataRange::get_u8(module_range) as i32 % kMaxStructs);
        num_arrays =
            (kNumDefaultArrayTypesForWasmGC as i32).wrapping_add(DataRange::get_u8(module_range) as i32 % kMaxArrays);
    }
    let num_signatures = num_functions;
    let mut gen_module =
        ModuleGen::new(zone, options, builder, module_range, num_functions, num_structs, num_arrays, num_signatures);
    // Add random number of memories.
    // TODO(v8:14674): Add a mode without declaring any memory or memory
    // instructions.
    ModuleGen::GenerateRandomMemories(&raw mut gen_module);
    // In case of WasmGC expressions, we create recursive groups for the recursive
    // types.
    rt::local!(explicit_rec_groups, map_u8_u8);
    map_u8_u8::ctor(explicit_rec_groups);
    let _explicit_rec_groups = rt::guard(explicit_rec_groups);
    if options.generate_wasm_gc() {
        // Add default array types.
        let a8 = Zone::internal_New_T_102_41a51::<ArrayType>(
            zone,
            ArrayType::new(kWasmI8.to_ValueType(), true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
        );
        let _cmp = CmpEQImpl_46fe(
            GenerateRandomWasmModule_kArrayI8,
            WasmModuleBuilder::AddArrayType(builder, a8, true, kNoSuperType),
        );
        rt::check!(_cmp, V8_Fatal, c"kArrayI8 == builder.AddArrayType(a8, true, kNoSuperType)");
        vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut array_types, GenerateRandomWasmModule_kArrayI8);
        let a16 = Zone::internal_New_T_102_41a51::<ArrayType>(
            zone,
            ArrayType::new(kWasmI16.to_ValueType(), true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
        );
        let _cmp = CmpEQImpl_46fe(
            GenerateRandomWasmModule_kArrayI16,
            WasmModuleBuilder::AddArrayType(builder, a16, true, kNoSuperType),
        );
        rt::check!(_cmp, V8_Fatal, c"kArrayI16 == builder.AddArrayType(a16, true, kNoSuperType)");
        vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut array_types, GenerateRandomWasmModule_kArrayI16);
        // Put the following types into random recursive groups.
        {
            rt::temp!(t_1, map_u8_u8);
            ModuleGen::GenerateRandomRecursiveGroups(t_1.p(), &raw mut gen_module);
            map_u8_u8::__Cr_op_assign_T_7276d(explicit_rec_groups, t_1.live());
        }
        // Add randomly generated structs.
        ModuleGen::GenerateRandomStructs(&raw mut gen_module, explicit_rec_groups, &raw mut struct_types);
        // Add randomly generated arrays.
        ModuleGen::GenerateRandomArrays(&raw mut gen_module, explicit_rec_groups, &raw mut array_types);
    }
    // We keep the signature for the first (main) function constant.
    let kIsFinal = true;
    let main_sig = CreateSignature(
        zone,
        VectorOf_265::<ValueType>(initializer_list::<ValueType> {
            __begin_: &[
                ValueType { base: kWasmI32.base },
                ValueType { base: kWasmI32.base },
                ValueType { base: kWasmI32.base },
            ] as *const [ValueType; 3] as *const ValueType,
            __size_: 3,
        }),
        VectorOf_265::<ValueType>(initializer_list::<ValueType> {
            __begin_: &[ValueType { base: kWasmI32.base }] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        }),
    ) as *const Signature<ValueType>;
    vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
        &raw mut function_signatures,
        WasmModuleBuilder::ForceAddSignature(builder, main_sig, kIsFinal, kNoSuperType),
    );
    // Add randomly generated signatures.
    let reference_existing_types = module_exports.is_null() || !vector_ExportData::empty(module_exports);
    ModuleGen::GenerateRandomFunctionSigs(
        &raw mut gen_module,
        explicit_rec_groups,
        &raw mut function_signatures,
        kIsFinal,
        reference_existing_types,
    );
    // Add exceptions.
    let num_exceptions: i32 = 1i32.wrapping_add(DataRange::get_u8(module_range) as i32 % kMaxExceptions);
    ModuleGen::GenerateRandomExceptions(&raw mut gen_module, num_exceptions);
    // In case of WasmGC expressions:
    // Add the "wasm:js-string" imports to the module. They may or may not be
    // used later, but they'll always be available.
    let strings: StringImports = if options.generate_wasm_gc() {
        ModuleGen::AddImportedStringImports(&raw mut gen_module)
    } else {
        rt::zeroed!(StringImports)
    };
    if !module_imports.is_null() {
        ModuleGen::AddImportedFunctions(&raw mut gen_module, module_imports);
    }
    let mut types_fixer = TypesFixer::new();
    let _types_fixer = rt::guard(&raw mut types_fixer);
    ModuleGen::FixupTypeDefinitions(&raw mut gen_module, &raw mut types_fixer);
    // Generate function declarations before tables. This will be needed once we
    // have typed-function tables.
    let mut functions = vector_WasmFunctionBuilder_ptr::new();
    let _functions = rt::guard(&raw mut functions);
    vector_WasmFunctionBuilder_ptr::__Cr_reserve_usize_4df19(&raw mut functions, num_functions as usize);
    let mut i: u8 = 0;
    while (i as i32) < num_functions {
        // If we are using wasm-gc, we cannot allow signature normalization
        // performed by adding a function by {FunctionSig}, because we emit
        // everything in one recursive group which blocks signature
        // canonicalization.
        // TODO(14034): Relax this when we implement proper recursive-group
        // support.
        vector_WasmFunctionBuilder_ptr::__Cr_push_back_T_780bf(
            &raw mut functions,
            WasmModuleBuilder::AddFunction_ModuleTypeIndex(
                builder,
                *vector_ModuleTypeIndex::op_index(&raw mut function_signatures, i as usize),
            ),
        );
        if !module_exports.is_null() {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_2, ExportData);
                ExportData::ctor_string(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_3.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_4.p(),
                                    c"fuzzer_exported_".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            },
                            {
                                to_string_i32(t_5.p(), i as i32);
                                t_5.live()
                            },
                        );
                        t_3.live()
                    },
                    WasmFunctionBuilder::signature(*vector_WasmFunctionBuilder_ptr::back(&raw mut functions)),
                    {
                        <basic_string<i8>>::ctor_0(t_6.p(), c"fuzzer_module".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    0,
                );
                vector_ExportData::push_back_ExportData_ref(module_exports, t_2.live());
            }
        }
        i = i.wrapping_add(1);
    }
    // Generate tables before function bodies, so they are available for table
    // operations. Generate tables before the globals, so tables don't
    // accidentally use globals in their initializer expressions.
    // Always generate at least one table for call_indirect.
    ModuleGen::GenerateRandomTables(
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    // Add globals.
    let mut parts = rt::room!(tuple_vector_ValueType_vector_u8);
    ModuleGen::GenerateRandomGlobals(
        &raw mut parts,
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    let _parts = rt::guard(&raw mut parts);
    let globals = get_0_vector_ValueType_vector_u8(&raw mut parts);
    let mutable_globals = get_1_vector_ValueType_vector_u8(&raw mut parts);
    // Add passive data segments.
    let num_data_segments = DataRange::get_u8(module_range) as i32 % kMaxPassiveDataSegments;
    for _ in 0..num_data_segments {
        GeneratePassiveDataSegment(module_range, builder);
    }
    // Generate function bodies.
    for i in 0..num_functions {
        let f = *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, i as usize);
        // On the last function don't split the DataRange but just use the
        // existing DataRange.
        let mut function_range = rt::room!(DataRange);
        if i != num_functions.wrapping_sub(1) {
            DataRange::split(&raw mut function_range, &raw mut functions_range);
        } else {
            function_range = DataRange::new(&raw mut functions_range);
        }
        rt::local!(gen_body, BodyGen);
        BodyGen::ctor_WasmModuleGenerationOptions(
            gen_body,
            options,
            f,
            &raw const function_signatures,
            globals,
            mutable_globals,
            &raw const struct_types,
            &raw const array_types,
            &raw const strings,
            module_imports,
            &raw mut function_range,
            &raw mut types_fixer,
        );
        let _gen_body = rt::guard(gen_body);
        let sig = WasmFunctionBuilder::signature(f);
        let return_types = base_Vector_d161b::<ValueType>::new_T_usize(
            Signature::<ValueType>::returns(sig).begin(),
            Signature::<ValueType>::return_count(sig),
        );
        BodyGen::InitializeNonDefaultableLocals(gen_body, &raw mut function_range);
        BodyGen::Generate_Vector_const_ValueType(gen_body, return_types, &raw mut function_range);
        WasmFunctionBuilder::Emit(f, kExprEnd);
        if !module_exports.is_null() {
            WasmModuleBuilder::AddExport(
                builder,
                <basic_string<i8>>::to_string_view(
                    &raw const (*vector_ExportData::op_index(module_exports, i as usize)).name,
                ),
                f,
            );
        } else if i == 0 {
            WasmModuleBuilder::AddExport(
                builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"main".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                f,
            );
        }
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    base_VectorOf_T_usize_249_a1b3f::<u8>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

/// Add default array types.
pub const GenerateRandomWasmModule_kArrayI8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const GenerateRandomWasmModule_kArrayI16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

/// Used by the initializer expression fuzzer.
pub unsafe fn GenerateWasmModuleForInitExpressions(
    zone: *mut Zone,
    data: base_Vector_d161b<u8>,
    count: *mut usize,
) -> base_Vector_02473<u8> {
    // Don't limit expressions for the initializer expression fuzzer.
    let options = WasmModuleGenerationOptions { base: EnumSet::<u32, i32> { bits_: 3, _of: std::marker::PhantomData } };
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    rt::local!(module_range, DataRange);
    DataRange::ctor(module_range, data, -1);
    let mut function_signatures = vector_ModuleTypeIndex::new();
    let _function_signatures = rt::guard(&raw mut function_signatures);
    let mut array_types = vector_ModuleTypeIndex::new();
    let _array_types = rt::guard(&raw mut array_types);
    let mut struct_types = vector_ModuleTypeIndex::new();
    let _struct_types = rt::guard(&raw mut struct_types);
    let num_globals: i32 = 1i32.wrapping_add(DataRange::get_u8(module_range) as i32 % (kMaxGlobals + 1));
    let num_functions = num_globals as u8;
    *count = num_functions as usize;
    // We need at least one struct and one array in order to support
    // WasmInitExpr for abstract types.
    let num_structs = 1i32.wrapping_add(DataRange::get_u8(module_range) as i32 % kMaxStructs) as u8;
    let num_arrays = 1i32.wrapping_add(DataRange::get_u8(module_range) as i32 % kMaxArrays) as u8;
    let num_types = (num_functions as u16).wrapping_add(num_structs as u16).wrapping_add(num_arrays as u16);
    let mut current_type_index: u8 = 0;
    // Add random-generated types.
    let last_struct_type = current_type_index.wrapping_add(num_structs);
    while current_type_index < last_struct_type {
        let mut supertype = kNoSuperType;
        let mut num_fields = (DataRange::get_u8(module_range) as i32 % (kMaxStructFields + 1)) as u8;
        let existing_struct_types = current_type_index as u32;
        if existing_struct_types > 0 && DataRange::get_bool(module_range) {
            supertype = ModuleTypeIndex {
                base: TypeIndex { index: rt::rem(DataRange::get_u8(module_range) as u32, existing_struct_types) },
            };
            num_fields = num_fields.wrapping_add(StructTypeBase::field_count(
                WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, supertype) as *const StructTypeBase,
            ) as u8);
        }
        // TODO(403372470): Add support for custom descriptors.
        // TODO(42204563): Add support for shared structs.
        let mut struct_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            zone,
            num_fields as u32,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        // Add all fields from super type.
        let mut field_index: u32 = 0;
        if !supertype.op_eq(kNoSuperType) {
            let parent = WasmModuleBuilder::GetStructType_ModuleTypeIndex(builder, supertype);
            while field_index < StructTypeBase::field_count(parent as *const StructTypeBase) {
                StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
                    &raw mut struct_builder,
                    StructType::field(parent, field_index),
                    StructTypeBase::mutability(parent as *const StructTypeBase, field_index),
                    0,
                );
                field_index = field_index.wrapping_add(1);
            }
        }
        while field_index < num_fields as u32 {
            let mut type_ = GetValueTypeHelper(
                options,
                module_range,
                current_type_index as u32,
                current_type_index as u32,
                kIncludeNumericTypes,
                kIncludePackedTypes,
                kExcludeSomeGenerics,
                kIncludeS128,
            );
            // To prevent huge initializer expressions, limit the existence of
            // non-nullable references to the first 2 struct types (for non-inherited
            // fields).
            if current_type_index >= 2 && type_.base.is_non_nullable() {
                type_ = type_.AsNullable(kNullable);
            }
            let mutability = DataRange::get_bool(module_range);
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
                &raw mut struct_builder,
                type_,
                mutability,
                0,
            );
            field_index = field_index.wrapping_add(1);
        }
        let struct_fuz = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut struct_builder,
            kComputeOffsets,
        );
        let index = WasmModuleBuilder::AddStructType(builder, struct_fuz, false, supertype);
        vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut struct_types, index);
        current_type_index = current_type_index.wrapping_add(1);
    }
    while (current_type_index as i32) < (num_structs as i32).wrapping_add(num_arrays as i32) {
        let mut type_ = GetValueTypeHelper(
            options,
            module_range,
            current_type_index as u32,
            current_type_index as u32,
            kIncludeNumericTypes,
            kIncludePackedTypes,
            kExcludeSomeGenerics,
            kIncludeS128,
        );
        let mut supertype = kNoSuperType;
        if current_type_index > last_struct_type && DataRange::get_bool(module_range) {
            let existing_array_types = (current_type_index as u32).wrapping_sub(last_struct_type as u32);
            supertype = ModuleTypeIndex {
                base: TypeIndex {
                    index: (last_struct_type as u32)
                        .wrapping_add(rt::rem(DataRange::get_u8(module_range) as u32, existing_array_types)),
                },
            };
            type_ = (*WasmModuleBuilder::GetArrayType_ModuleTypeIndex(builder, supertype)).element_type();
        }
        let array_fuz = Zone::internal_New_T_102_41a51::<ArrayType>(
            zone,
            ArrayType::new(type_, true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
        );
        let index = WasmModuleBuilder::AddArrayType(builder, array_fuz, false, supertype);
        vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut array_types, index);
        current_type_index = current_type_index.wrapping_add(1);
    }
    let mut types_fixer = TypesFixer::new();
    let _types_fixer = rt::guard(&raw mut types_fixer);
    TypesFixer::Init(&raw mut types_fixer, builder);
    // We'll fix up structs and arrays now, and will create function signatures
    // below with correct types right away.
    let num_types_so_far = WasmModuleBuilder::NumTypes(builder) as u32;
    for i in 0..num_types_so_far {
        TypesFixer::FixupTypedef(
            &raw const types_fixer,
            WasmModuleBuilder::GetType_Unsafe(builder, ModuleTypeIndex { base: TypeIndex { index: i } }),
        );
    }
    // Choose global types and create function signatures.
    let kIsFinal = true;
    let mut globals = vector_ValueType::new();
    let _globals = rt::guard(&raw mut globals);
    while (current_type_index as i32) < num_types as i32 {
        let mut return_type = GetValueTypeHelper(
            options,
            module_range,
            (num_types as i32).wrapping_sub(num_globals) as u32,
            (num_types as i32).wrapping_sub(num_globals) as u32,
            kIncludeNumericTypes,
            kExcludePackedTypes,
            kIncludeAllGenerics,
            kExcludeS128,
        );
        TypesFixer::FixupValueType(&raw const types_fixer, &raw mut return_type);
        vector_ValueType::__Cr_push_back_T_7444b(&raw mut globals, return_type);
        // Create a new function signature for each global. These functions will be
        // used to compare against the initializer value of the global.
        let mut sig_builder = SignatureBuilder_FunctionSig_ValueType::new(zone, 1, 0);
        SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut sig_builder, return_type);
        let signature_index = WasmModuleBuilder::ForceAddSignature(
            builder,
            SignatureBuilder_FunctionSig_ValueType::Get(&raw const sig_builder),
            kIsFinal,
            kNoSuperType,
        );
        vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut function_signatures, signature_index);
        current_type_index = current_type_index.wrapping_add(1);
    }
    let mut functions = vector_WasmFunctionBuilder_ptr::new();
    let _functions = rt::guard(&raw mut functions);
    vector_WasmFunctionBuilder_ptr::__Cr_reserve_usize_4df19(&raw mut functions, num_functions as usize);
    for i in 0..num_functions {
        vector_WasmFunctionBuilder_ptr::__Cr_push_back_T_780bf(
            &raw mut functions,
            WasmModuleBuilder::AddFunction_ModuleTypeIndex(
                builder,
                *vector_ModuleTypeIndex::op_index(&raw mut function_signatures, i as usize),
            ),
        );
    }
    // Create globals.
    let mut mutable_globals = vector_JsType::new();
    let _mutable_globals = rt::guard(&raw mut mutable_globals);
    let mut init_exprs = vector_WasmInitExpr::new();
    let _init_exprs = rt::guard(&raw mut init_exprs);
    vector_WasmInitExpr::__Cr_reserve_usize_4df19(&raw mut init_exprs, num_globals as usize);
    vector_JsType::__Cr_reserve_usize_4df19(&raw mut mutable_globals, num_globals as usize);
    let _cmp = CmpEQImpl_usize_i32(vector_ValueType::size(&raw const globals), num_globals);
    rt::check!(_cmp, V8_Fatal, c"globals.size() == num_globals");
    let mut mutabilities = DataRange::get_usize(module_range);
    for i in 0..num_globals {
        let mut type_ = *vector_ValueType::op_index(&raw mut globals, i as usize);
        // 50% of globals are immutable.
        let mutability = (mutabilities & 1) != 0;
        mutabilities >>= 1;
        let init_expr =
            GenerateInitExpr(zone, module_range, builder, type_, &raw const struct_types, &raw const array_types, 0);
        vector_WasmInitExpr::__Cr_push_back_T_e0fab(&raw mut init_exprs, &raw const init_expr);
        let mut buffer = Zone::AllocateVector::<i8>(zone, 8);
        let len = SNPrintF(<__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(buffer), c"g%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::AddExportedGlobal(
            builder,
            type_,
            mutability,
            init_expr,
            basic_string_view::<i8, char_traits_i8>::new_T(buffer.begin(), len),
        );
        if mutability {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut mutable_globals, i as u8);
        }
    }
    // Create functions containing the initializer of each global as its function
    // body.
    for i in 0..num_functions as i32 {
        let f = *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, i as usize);
        WasmFunctionBuilder::EmitFromInitializerExpression(
            f,
            vector_WasmInitExpr::op_index(&raw mut init_exprs, i as usize),
        );
        let mut buffer = Zone::AllocateVector::<i8>(zone, 8);
        let len = SNPrintF(<__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(buffer), c"f%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::AddExport(builder, basic_string_view::<i8, char_traits_i8>::new_T(buffer.begin(), len), f);
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    base_VectorOf_T_usize_249_a1b3f::<u8>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

pub unsafe fn HasSameReturns(a: *const Signature<ValueType>, b: *const Signature<ValueType>) -> bool {
    if Signature::<ValueType>::return_count(a) != Signature::<ValueType>::return_count(b) {
        return false;
    }
    for i in 0..Signature::<ValueType>::return_count(a) {
        if !Signature::<ValueType>::GetReturn(a, i).op_eq(Signature::<ValueType>::GetReturn(b, i)) {
            return false;
        }
    }
    true
}

pub unsafe fn EmitDeoptAndReturnValues(
    gen_body: *mut BodyGen,
    f: *mut WasmFunctionBuilder,
    target_sig: *const Signature<ValueType>,
    target_sig_index: ModuleTypeIndex,
    global_index: u32,
    table_index: u32,
    use_table64: bool,
    data: *mut DataRange,
) {
    let return_types = Signature::<ValueType>::returns(WasmFunctionBuilder::signature(f));
    // Split the return types randomly and generate some values before the
    // deopting call and some afterwards. (This makes sure that we have deopts
    // where there are values on the wasm value stack which are not used by the
    // deopting call itself.)
    let returns_split = rt::rem(DataRange::get_u8(data) as usize, return_types.size().wrapping_add(1)) as u32;
    if returns_split != 0 {
        BodyGen::Generate_Vector_const_ValueType(gen_body, return_types.SubVector(0, returns_split as usize), data);
    }
    BodyGen::Generate_Vector_const_ValueType(gen_body, Signature::<ValueType>::parameters(target_sig), data);
    WasmFunctionBuilder::EmitWithU32V(f, kExprGlobalGet, global_index);
    if use_table64 {
        WasmFunctionBuilder::Emit(f, kExprI64UConvertI32);
    }
    // Tail calls can only be emitted if the return types match.
    let same_returns = HasSameReturns(target_sig, WasmFunctionBuilder::signature(f));
    let option_count = (same_returns as i32).wrapping_add(1).wrapping_mul(2) as usize;
    match rt::rem(DataRange::get_u8(data) as usize, option_count) {
        0 => {
            // Emit call_ref.
            WasmFunctionBuilder::Emit(f, kExprTableGet);
            WasmFunctionBuilder::EmitU32V(f, table_index);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprRefCast);
            WasmFunctionBuilder::EmitI32V_ModuleTypeIndex(f, target_sig_index);
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(f, kExprCallRef, target_sig_index);
        }
        1 => {
            // Emit call_indirect.
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(f, kExprCallIndirect, target_sig_index);
            WasmFunctionBuilder::EmitByte(f, table_index as u8);
        }
        2 => {
            // Emit return_call_ref.
            WasmFunctionBuilder::Emit(f, kExprTableGet);
            WasmFunctionBuilder::EmitU32V(f, table_index);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprRefCast);
            WasmFunctionBuilder::EmitI32V_ModuleTypeIndex(f, target_sig_index);
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(f, kExprReturnCallRef, target_sig_index);
        }
        3 => {
            // Emit return_call_indirect.
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(f, kExprReturnCallIndirect, target_sig_index);
            WasmFunctionBuilder::EmitByte(f, table_index as u8);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    BodyGen::ConsumeAndGenerate(
        gen_body,
        Signature::<ValueType>::returns(target_sig),
        return_types.SubVectorFrom(returns_split as usize),
        data,
    );
}

pub unsafe fn EmitCallAndReturnValues(
    gen_body: *mut BodyGen,
    f: *mut WasmFunctionBuilder,
    callee: *mut WasmFunctionBuilder,
    table_index: u32,
    use_table64: bool,
    data: *mut DataRange,
) {
    let callee_sig = WasmFunctionBuilder::signature(callee);
    let callee_index =
        WasmFunctionBuilder::func_index(callee).wrapping_add(BodyGen::NumImportedFunctions(gen_body) as u32);
    let return_types = Signature::<ValueType>::returns(WasmFunctionBuilder::signature(f));
    // Split the return types randomly and generate some values before the
    // deopting call and some afterwards to create more interesting test cases.
    let returns_split = rt::rem(DataRange::get_u8(data) as usize, return_types.size().wrapping_add(1)) as u32;
    if returns_split != 0 {
        BodyGen::Generate_Vector_const_ValueType(gen_body, return_types.SubVector(0, returns_split as usize), data);
    }
    BodyGen::Generate_Vector_const_ValueType(gen_body, Signature::<ValueType>::parameters(callee_sig), data);
    // Tail calls can only be emitted if the return types match.
    let same_returns = HasSameReturns(callee_sig, WasmFunctionBuilder::signature(f));
    let option_count = (same_returns as i32).wrapping_add(1).wrapping_mul(3) as usize;
    match rt::rem(DataRange::get_u8(data) as usize, option_count) {
        0 => {
            WasmFunctionBuilder::EmitWithU32V(f, kExprCallFunction, callee_index);
        }
        1 => {
            WasmFunctionBuilder::EmitWithU32V(f, kExprRefFunc, callee_index);
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(f, kExprCallRef, WasmFunctionBuilder::sig_index(callee));
        }
        2 => {
            // Note that this assumes that the declared function index is the same as
            // the index of the function in the table.
            if use_table64 {
                WasmFunctionBuilder::EmitI64Const(f, WasmFunctionBuilder::func_index(callee) as isize);
            } else {
                WasmFunctionBuilder::EmitI32Const(f, WasmFunctionBuilder::func_index(callee) as i32);
            }
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(
                f,
                kExprCallIndirect,
                WasmFunctionBuilder::sig_index(callee),
            );
            WasmFunctionBuilder::EmitByte(f, table_index as u8);
        }
        3 => {
            WasmFunctionBuilder::EmitWithU32V(f, kExprReturnCall, callee_index);
        }
        4 => {
            WasmFunctionBuilder::EmitWithU32V(f, kExprRefFunc, callee_index);
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(
                f,
                kExprReturnCallRef,
                WasmFunctionBuilder::sig_index(callee),
            );
        }
        5 => {
            // Note that this assumes that the declared function index is the same as
            // the index of the function in the table.
            if use_table64 {
                WasmFunctionBuilder::EmitI64Const(f, WasmFunctionBuilder::func_index(callee) as isize);
            } else {
                WasmFunctionBuilder::EmitI32Const(f, WasmFunctionBuilder::func_index(callee) as i32);
            }
            WasmFunctionBuilder::EmitWithU32V_ModuleTypeIndex(
                f,
                kExprReturnCallIndirect,
                WasmFunctionBuilder::sig_index(callee),
            );
            WasmFunctionBuilder::EmitByte(f, table_index as u8);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    BodyGen::ConsumeAndGenerate(
        gen_body,
        Signature::<ValueType>::returns(callee_sig),
        return_types.SubVectorFrom(returns_split as usize),
        data,
    );
}

pub unsafe fn GenerateWasmModuleForDeopt(
    zone: *mut Zone,
    data: base_Vector_d161b<u8>,
    callees: *mut vector_string,
    inlinees: *mut vector_string,
) -> base_Vector_02473<u8> {
    // Don't limit the features for the deopt fuzzer.
    let options = WasmModuleGenerationOptions { base: EnumSet::<u32, i32> { bits_: 3, _of: std::marker::PhantomData } };
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    rt::local!(range, DataRange);
    DataRange::ctor(range, data, -1);
    let mut function_signatures = vector_ModuleTypeIndex::new();
    let _function_signatures = rt::guard(&raw mut function_signatures);
    let mut array_types = vector_ModuleTypeIndex::new();
    let _array_types = rt::guard(&raw mut array_types);
    let mut struct_types = vector_ModuleTypeIndex::new();
    let _struct_types = rt::guard(&raw mut struct_types);
    let kMaxCallTargets: i32 = 5;
    let kMaxInlinees: i32 = 3;
    // We need at least 2 call targets to be able to trigger a deopt.
    let num_call_targets: i32 = 2i32.wrapping_add(DataRange::get_u8(range) as i32 % kMaxCallTargets.wrapping_sub(1));
    let num_inlinees = DataRange::get_u8(range) as i32 % kMaxInlinees.wrapping_add(1);
    // 1 main function + x inlinees + x callees.
    let num_functions = 1i32.wrapping_add(num_inlinees).wrapping_add(num_call_targets) as u8;
    // 1 signature for all the callees, 1 signature for the main function +
    // 1 signature per inlinee.
    let num_signatures = 2i32.wrapping_add(num_inlinees) as u8;
    let num_structs = 1i32.wrapping_add(DataRange::get_u8(range) as i32 % kMaxStructs) as u8;
    // In case of WasmGC expressions:
    // We always add two default array types with mutable i8 and i16 elements,
    // respectively.
    let kNumDefaultArrayTypesForWasmGC: u8 = 2;
    let num_arrays =
        ((DataRange::get_u8(range) as i32 % kMaxArrays) as u8).wrapping_add(kNumDefaultArrayTypesForWasmGC);
    // Just ignoring user-defined signature types in the signatures.
    let num_types = (num_structs as u16).wrapping_add(num_arrays as u16);
    let mut gen_module = ModuleGen::new(
        zone,
        options,
        builder,
        range,
        num_functions as i32,
        num_structs as i32,
        num_arrays as i32,
        num_signatures as i32,
    );
    ModuleGen::GenerateRandomMemories(&raw mut gen_module);
    // Add default array types.
    let a8 = Zone::internal_New_T_102_41a51::<ArrayType>(
        zone,
        ArrayType::new(kWasmI8.to_ValueType(), true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
    );
    let _cmp = CmpEQImpl_46fe(
        GenerateWasmModuleForDeopt_kArrayI8,
        WasmModuleBuilder::AddArrayType(builder, a8, true, kNoSuperType),
    );
    rt::check!(_cmp, V8_Fatal, c"kArrayI8 == builder.AddArrayType(a8, true, kNoSuperType)");
    vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut array_types, GenerateWasmModuleForDeopt_kArrayI8);
    let a16 = Zone::internal_New_T_102_41a51::<ArrayType>(
        zone,
        ArrayType::new(kWasmI16.to_ValueType(), true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
    );
    let _cmp = CmpEQImpl_46fe(
        GenerateWasmModuleForDeopt_kArrayI16,
        WasmModuleBuilder::AddArrayType(builder, a16, true, kNoSuperType),
    );
    rt::check!(_cmp, V8_Fatal, c"kArrayI16 == builder.AddArrayType(a16, true, kNoSuperType)");
    vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut array_types, GenerateWasmModuleForDeopt_kArrayI16);
    let mut explicit_rec_groups = rt::room!(map_u8_u8);
    ModuleGen::GenerateRandomRecursiveGroups(&raw mut explicit_rec_groups, &raw mut gen_module);
    let _explicit_rec_groups = rt::guard(&raw mut explicit_rec_groups);
    // Add random-generated types.
    ModuleGen::GenerateRandomStructs(&raw mut gen_module, &raw const explicit_rec_groups, &raw mut struct_types);
    ModuleGen::GenerateRandomArrays(&raw mut gen_module, &raw const explicit_rec_groups, &raw mut array_types);
    // Create signature for call target.
    rt::local!(return_types, vector_ValueType);
    GenerateTypes(return_types, options, range, num_types as u32);
    let _return_types = rt::guard(return_types);
    let kIsFinal = true;
    let target_sig: *const Signature<ValueType> = {
        rt::temp!(t_1, vector_ValueType);
        CreateSignature(
            WasmModuleBuilder::zone(builder),
            base_VectorOf_T_256_c0fd9::<ValueType>({
                GenerateTypes(t_1.p(), options, range, num_types as u32);
                t_1.live()
            })
            .to_Vector_const_ValueType_ValueType(),
            base_VectorOf_T_256_c0fd9::<ValueType>(return_types).to_Vector_const_ValueType_ValueType(),
        )
    };
    let target_sig_index = WasmModuleBuilder::ForceAddSignature(builder, target_sig, kIsFinal, kNoSuperType);
    vector_ModuleTypeIndex::__Cr_reserve_usize_4df19(&raw mut function_signatures, num_call_targets as usize);
    for _ in 0..num_call_targets {
        // Simplification: All call targets of a call_ref / call_indirect have the
        // same signature.
        vector_ModuleTypeIndex::__Cr_push_back_T_7444b(&raw mut function_signatures, target_sig_index);
    }
    // Create signatures for inlinees.
    // Use the same return types with a certain chance. This increases the chance
    // to emit return calls.
    let use_same_return = DataRange::get_u8(range);
    for i in 0..num_inlinees {
        if (use_same_return as i32 & 1i32.wrapping_shl(i as u32)) == 0 {
            {
                rt::temp!(t_2, vector_ValueType);
                GenerateTypes(t_2.p(), options, range, num_types as u32);
                vector_ValueType::__Cr_op_assign_T_3184f(return_types, t_2.live());
            }
        }
        let inlinee_sig: *const Signature<ValueType> = {
            rt::temp!(t_3, vector_ValueType);
            CreateSignature(
                WasmModuleBuilder::zone(builder),
                base_VectorOf_T_256_c0fd9::<ValueType>({
                    GenerateTypes(t_3.p(), options, range, num_types as u32);
                    t_3.live()
                })
                .to_Vector_const_ValueType_ValueType(),
                base_VectorOf_T_256_c0fd9::<ValueType>(return_types).to_Vector_const_ValueType_ValueType(),
            )
        };
        vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
            &raw mut function_signatures,
            WasmModuleBuilder::ForceAddSignature(builder, inlinee_sig, kIsFinal, kNoSuperType),
        );
    }
    // Create signature for main function.
    let main_sig = CreateSignature(
        WasmModuleBuilder::zone(builder),
        VectorOf_265::<ValueType>(initializer_list::<ValueType> {
            __begin_: &[ValueType { base: kWasmI32.base }] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        }),
        VectorOf_265::<ValueType>(initializer_list::<ValueType> {
            __begin_: &[ValueType { base: kWasmI32.base }] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        }),
    ) as *const Signature<ValueType>;
    vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
        &raw mut function_signatures,
        WasmModuleBuilder::ForceAddSignature(builder, main_sig, kIsFinal, kNoSuperType),
    );
    // This needs to be done after the signatures are added.
    let num_exceptions: i32 = 1i32.wrapping_add(DataRange::get_u8(range) as i32 % kMaxExceptions);
    ModuleGen::GenerateRandomExceptions(&raw mut gen_module, num_exceptions);
    let strings = ModuleGen::AddImportedStringImports(&raw mut gen_module);
    let mut types_fixer = TypesFixer::new();
    let _types_fixer = rt::guard(&raw mut types_fixer);
    ModuleGen::FixupTypeDefinitions(&raw mut gen_module, &raw mut types_fixer);
    // Add functions to module.
    let mut functions = vector_WasmFunctionBuilder_ptr::new();
    let _functions = rt::guard(&raw mut functions);
    vector_WasmFunctionBuilder_ptr::__Cr_reserve_usize_4df19(&raw mut functions, num_functions as usize);
    for i in 0..num_functions {
        vector_WasmFunctionBuilder_ptr::__Cr_push_back_T_780bf(
            &raw mut functions,
            WasmModuleBuilder::AddFunction_ModuleTypeIndex(
                builder,
                *vector_ModuleTypeIndex::op_index(&raw mut function_signatures, i as usize),
            ),
        );
    }
    let num_entries = num_call_targets.wrapping_add(num_inlinees) as u32;
    let use_table64 = DataRange::get_bool(range);
    let address_type: AddressType = if use_table64 { address_type::kI64 } else { address_type::kI32 };
    let table_index = WasmModuleBuilder::AddTable_ValueType_u32_u32_AddressType(
        builder,
        kWasmFuncRef.base.to_ValueType(),
        num_entries,
        num_entries,
        address_type,
    );
    rt::local!(segment, WasmModuleBuilder_WasmElemSegment);
    WasmModuleBuilder_WasmElemSegment::ctor_Zone_ptr_ValueType_u32_WasmInitExpr(
        segment,
        zone,
        kWasmFuncRef.base.to_ValueType(),
        table_index,
        if use_table64 { WasmInitExpr::new_isize(0) } else { WasmInitExpr::new_i32(0) },
    );
    for i in 0..num_entries {
        ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::emplace_back_Kind_ref(
            &raw mut (*segment).entries,
            &mut WasmModuleBuilder_WasmElemSegment_Entry::kRefFuncEntry,
            &mut (WasmModuleBuilder::NumImportedFunctions(builder) as u32).wrapping_add(i),
        );
    }
    {
        rt::local!(t_4, WasmModuleBuilder_WasmElemSegment);
        WasmModuleBuilder_WasmElemSegment::ctor(t_4, segment);
        WasmModuleBuilder::AddElementSegment(builder, t_4);
    }
    ModuleGen::GenerateRandomTables(
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    // Create global for call target index.
    // Simplification: This global is used to specify the call target at the deopt
    // point instead of passing the call target around dynamically.
    let global_index = WasmModuleBuilder::AddExportedGlobal(
        builder,
        kWasmI32.to_ValueType(),
        true,
        WasmInitExpr::new_i32(0),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"call_target_index".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
    );
    // Create inlinee bodies.
    for i in 0..num_inlinees {
        let declared_func_index = i.wrapping_add(num_call_targets) as u32;
        let f = *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, declared_func_index as usize);
        let mut function_range = rt::room!(DataRange);
        DataRange::split(&raw mut function_range, range);
        rt::local!(gen_body, BodyGen);
        BodyGen::ctor_WasmModuleGenerationOptions(
            gen_body,
            options,
            f,
            &raw const function_signatures,
            &rt::scoped(vector_ValueType::new()).0,
            &rt::scoped(vector_JsType::new()).0,
            &raw const struct_types,
            &raw const array_types,
            &raw const strings,
            std::ptr::null_mut::<vector_ExportData>(),
            &raw mut function_range,
            &raw mut types_fixer,
        );
        let _gen_body = rt::guard(gen_body);
        BodyGen::InitializeNonDefaultableLocals(gen_body, &raw mut function_range);
        if i == 0 {
            // For the inner-most inlinee, emit the deopt point (e.g. a call_ref).
            {
                rt::temp!(t_5, BodyGen);
                BodyGen::ctor(t_5.p(), gen_body);
                EmitDeoptAndReturnValues(
                    t_5.live(),
                    f,
                    target_sig,
                    target_sig_index,
                    global_index,
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        } else {
            // All other inlinees call the previous inlinee.
            let callee_declared_index = declared_func_index.wrapping_sub(1);
            {
                rt::temp!(t_6, BodyGen);
                BodyGen::ctor(t_6.p(), gen_body);
                EmitCallAndReturnValues(
                    t_6.live(),
                    f,
                    *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, callee_declared_index as usize),
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        }
        WasmFunctionBuilder::Emit(f, kExprEnd);
        let mut buffer = Zone::AllocateVector::<i8>(zone, 32);
        let mut len =
            SNPrintF(<__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(buffer), c"inlinee_%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::AddExport(builder, basic_string_view::<i8, char_traits_i8>::new_T(buffer.begin(), len), f);
        vector_string::emplace_back_i8_ptr_usize_ref(inlinees, &mut buffer.begin(), &raw mut len);
    }
    // Create main function body.
    {
        let declared_func_index = (num_functions as u32).wrapping_sub(1);
        let f = *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, declared_func_index as usize);
        let mut function_range = rt::room!(DataRange);
        DataRange::split(&raw mut function_range, range);
        rt::local!(gen_body, BodyGen);
        BodyGen::ctor_WasmModuleGenerationOptions(
            gen_body,
            options,
            f,
            &raw const function_signatures,
            &rt::scoped(vector_ValueType::new()).0,
            &rt::scoped(vector_JsType::new()).0,
            &raw const struct_types,
            &raw const array_types,
            &raw const strings,
            std::ptr::null_mut::<vector_ExportData>(),
            &raw mut function_range,
            &raw mut types_fixer,
        );
        let _gen_body_2 = rt::guard(gen_body);
        BodyGen::InitializeNonDefaultableLocals(gen_body, &raw mut function_range);
        // Store the call target
        WasmFunctionBuilder::EmitWithU32V(f, kExprLocalGet, 0);
        WasmFunctionBuilder::EmitWithU32V(f, kExprGlobalSet, 0);
        // Call inlinee or emit deopt.
        if num_inlinees == 0 {
            // If we don't have any inlinees, directly emit the deopt point.
            {
                rt::temp!(t_7, BodyGen);
                BodyGen::ctor(t_7.p(), gen_body);
                EmitDeoptAndReturnValues(
                    t_7.live(),
                    f,
                    target_sig,
                    target_sig_index,
                    global_index,
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        } else {
            // Otherwise call the "outer-most" inlinee.
            let callee_declared_index = declared_func_index.wrapping_sub(1);
            {
                rt::temp!(t_8, BodyGen);
                BodyGen::ctor(t_8.p(), gen_body);
                EmitCallAndReturnValues(
                    t_8.live(),
                    f,
                    *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, callee_declared_index as usize),
                    table_index,
                    use_table64,
                    &raw mut function_range,
                );
            }
        }
        WasmFunctionBuilder::Emit(f, kExprEnd);
        WasmModuleBuilder::AddExport(
            builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"main".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            f,
        );
    }
    // Create call target bodies.
    // This is done last as we care much less about the content of these
    // functions, so it's less of an issue if there aren't (m)any random bytes
    // left.
    for i in 0..num_call_targets {
        let f = *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, i as usize);
        let mut function_range = rt::room!(DataRange);
        DataRange::split(&raw mut function_range, range);
        rt::local!(gen_body, BodyGen);
        BodyGen::ctor_WasmModuleGenerationOptions(
            gen_body,
            options,
            f,
            &raw const function_signatures,
            &rt::scoped(vector_ValueType::new()).0,
            &rt::scoped(vector_JsType::new()).0,
            &raw const struct_types,
            &raw const array_types,
            &raw const strings,
            std::ptr::null_mut::<vector_ExportData>(),
            &raw mut function_range,
            &raw mut types_fixer,
        );
        let _gen_body_3 = rt::guard(gen_body);
        let sig = WasmFunctionBuilder::signature(f);
        let target_return_types = base_Vector_d161b::<ValueType>::new_T_usize(
            Signature::<ValueType>::returns(sig).begin(),
            Signature::<ValueType>::return_count(sig),
        );
        BodyGen::InitializeNonDefaultableLocals(gen_body, &raw mut function_range);
        BodyGen::Generate_Vector_const_ValueType(gen_body, target_return_types, &raw mut function_range);
        WasmFunctionBuilder::Emit(f, kExprEnd);
        let mut buffer = Zone::AllocateVector::<i8>(zone, 32);
        let mut len =
            SNPrintF(<__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(buffer), c"callee_%i".as_ptr(), rt::va!(i)) as usize;
        WasmModuleBuilder::AddExport(builder, basic_string_view::<i8, char_traits_i8>::new_T(buffer.begin(), len), f);
        vector_string::emplace_back_i8_ptr_usize_ref(callees, &mut buffer.begin(), &raw mut len);
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    base_VectorOf_T_usize_249_a1b3f::<u8>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

/// Add default array types.
pub const GenerateWasmModuleForDeopt_kArrayI8: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 0 } };

pub const GenerateWasmModuleForDeopt_kArrayI16: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: 1 } };

pub unsafe fn GenerateWasmModuleForRevec(zone: *mut Zone, data: base_Vector_d161b<u8>) -> base_Vector_02473<u8> {
    let options = WasmModuleGenerationOptions { base: EnumSet::<u32, i32> { bits_: 1, _of: std::marker::PhantomData } };
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    // Split input data in two parts:
    // - One for the "module" (types, globals, ..)
    // - One for all the function bodies
    // This prevents using a too large portion on the module resulting in
    // uninteresting function bodies.
    rt::local!(module_range, DataRange);
    DataRange::ctor(module_range, data, -1);
    let mut functions_range = rt::room!(DataRange);
    DataRange::split(&raw mut functions_range, module_range);
    let mut function_signatures = vector_ModuleTypeIndex::new();
    let _function_signatures = rt::guard(&raw mut function_signatures);
    // At least 1 function is needed.
    let max_num_functions = MaxNumOfFunctions();
    let _cmp = CmpGEImpl_i32_i32(max_num_functions, 1);
    rt::check!(_cmp, V8_Fatal, c"max_num_functions >= 1");
    let num_functions = 1i32.wrapping_add(rt::rem(DataRange::get_u8(module_range) as i32, max_num_functions)) as u8;
    let kNumStructs: u8 = 0;
    let kNumArrays: u8 = 0;
    let kNumTypes: u16 = 0;
    let mut array_types = vector_ModuleTypeIndex::new();
    let _array_types = rt::guard(&raw mut array_types);
    let mut struct_types = vector_ModuleTypeIndex::new();
    let _struct_types = rt::guard(&raw mut struct_types);
    let num_signatures = num_functions;
    let mut gen_module = ModuleGen::new(
        zone,
        options,
        builder,
        module_range,
        num_functions as i32,
        kNumStructs as i32,
        kNumArrays as i32,
        num_signatures as i32,
    );
    ModuleGen::GenerateRandomMemories(&raw mut gen_module);
    // We keep the signature for the first (main) function constant.
    let kIsFinal = true;
    let mut kMainFnSig = rt::room!(FixedSizeSignature_ValueType_1_3);
    {
        let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
        internal_FixedSizeSignature_bf14f::<ValueType>::Returns_IndependentValueType(&raw mut t_1, kWasmI32);
        FixedSizeSignature_ValueType_1::Params_3008(&raw mut kMainFnSig, &raw mut t_1, kWasmI32, kWasmI32, kWasmI32);
    }
    vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
        &raw mut function_signatures,
        WasmModuleBuilder::ForceAddSignature(
            builder,
            &raw mut kMainFnSig as *const Signature<ValueType>,
            kIsFinal,
            kNoSuperType,
        ),
    );
    // Other function signatures: return void with random params.
    for _ in 1..num_signatures as i32 {
        let function_sig: *const Signature<ValueType> = {
            rt::temp!(t_2, vector_ValueType);
            CreateSignature(
                WasmModuleBuilder::zone(builder),
                base_VectorOf_T_256_c0fd9::<ValueType>({
                    GenerateTypes(t_2.p(), options, module_range, kNumTypes as u32);
                    t_2.live()
                })
                .to_Vector_const_ValueType_ValueType(),
                *GenerateWasmModuleForRevec_kNoReturnType.p(),
            )
        };
        vector_ModuleTypeIndex::__Cr_push_back_T_780bf(
            &raw mut function_signatures,
            WasmModuleBuilder::ForceAddSignature(builder, function_sig, kIsFinal, kNoSuperType),
        );
    }
    // Add exceptions.
    let num_exceptions: i32 = 1i32.wrapping_add(DataRange::get_u8(module_range) as i32 % kMaxExceptions);
    ModuleGen::GenerateRandomExceptions(&raw mut gen_module, num_exceptions);
    let strings: StringImports = rt::zeroed!(StringImports);
    let mut types_fixer = TypesFixer::new();
    let _types_fixer = rt::guard(&raw mut types_fixer);
    ModuleGen::FixupTypeDefinitions(&raw mut gen_module, &raw mut types_fixer);
    // Generate function declarations before tables. This will be needed once we
    // have typed-function tables.
    let mut functions = vector_WasmFunctionBuilder_ptr::new();
    let _functions = rt::guard(&raw mut functions);
    vector_WasmFunctionBuilder_ptr::__Cr_reserve_usize_4df19(&raw mut functions, num_functions as usize);
    for i in 0..num_functions {
        vector_WasmFunctionBuilder_ptr::__Cr_push_back_T_780bf(
            &raw mut functions,
            WasmModuleBuilder::AddFunction_ModuleTypeIndex(
                builder,
                *vector_ModuleTypeIndex::op_index(&raw mut function_signatures, i as usize),
            ),
        );
    }
    ModuleGen::GenerateRandomTables(
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    // Add globals.
    let mut parts = rt::room!(tuple_vector_ValueType_vector_u8);
    ModuleGen::GenerateRandomGlobals(
        &raw mut parts,
        &raw mut gen_module,
        &raw const array_types,
        &raw const struct_types,
        &raw const types_fixer,
    );
    let _parts = rt::guard(&raw mut parts);
    let globals = get_0_vector_ValueType_vector_u8(&raw mut parts);
    let mutable_globals = get_1_vector_ValueType_vector_u8(&raw mut parts);
    // Add passive data segments.
    let num_data_segments = DataRange::get_u8(module_range) as i32 % kMaxPassiveDataSegments;
    for _ in 0..num_data_segments {
        GeneratePassiveDataSegment(module_range, builder);
    }
    // Generate function bodies.
    // Revec uses two contiguous S128Store instructions as seeds, the two
    // instructions share the same memory_index/alignment/index, the values to be
    // stored should be generated from the same DataRange. The second offset is 16
    // bytes larger than the first offset.
    for i in 0..num_functions as i32 {
        let f = *vector_WasmFunctionBuilder_ptr::op_index(&raw mut functions, i as usize);
        // On the last function don't split the DataRange but just use the
        // existing DataRange.
        let mut function_range = rt::room!(DataRange);
        if i != (num_functions as i32).wrapping_sub(1) {
            DataRange::split(&raw mut function_range, &raw mut functions_range);
        } else {
            function_range = DataRange::new(&raw mut functions_range);
        }
        rt::local!(gen_body, BodyGen);
        BodyGen::ctor_WasmModuleGenerationOptions(
            gen_body,
            options,
            f,
            &raw const function_signatures,
            globals,
            mutable_globals,
            &raw const struct_types,
            &raw const array_types,
            &raw const strings,
            std::ptr::null_mut::<vector_ExportData>(),
            &raw mut function_range,
            &raw mut types_fixer,
        );
        let _gen_body = rt::guard(gen_body);
        let sig = WasmFunctionBuilder::signature(f);
        base_Vector_d161b::<ValueType>::new_T_usize(
            Signature::<ValueType>::returns(sig).begin(),
            Signature::<ValueType>::return_count(sig),
        );
        BodyGen::InitializeNonDefaultableLocals(gen_body, &raw mut function_range);
        // Atomic operations need to be aligned exactly to their max alignment.
        let align = (DataRange::getPseudoRandom_u8_1(&raw mut function_range) as i32 % (4 + 1)) as u8;
        // Only memory0 is supported in revec for now.
        let kMemoryIndex0: u8 = 0;
        let mut offset = DataRange::get_u16(&raw mut function_range) as usize;
        // With a 1/256 chance generate potentially very large offsets.
        if (offset & 0xff) == 0xff {
            offset = if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder(f), kMemoryIndex0 as u32) {
                DataRange::local_getPseudoRandom_154_e177d::<8>(&raw mut function_range) & 0x1ffffffff
            } else {
                DataRange::local_getPseudoRandom_154_0eff5::<4>(&raw mut function_range) as usize
            };
        }
        let mut first_data = rt::room!(DataRange);
        DataRange::split(&raw mut first_data, &raw mut function_range);
        // === The first store. ===
        // Generate the index.
        let index: u32;
        if WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder(f), kMemoryIndex0 as u32) {
            index = WasmFunctionBuilder::AddLocal(f, kWasmI64.to_ValueType());
            BodyGen::Generate::<2>(gen_body, &raw mut first_data);
        } else {
            index = WasmFunctionBuilder::AddLocal(f, kWasmI32.to_ValueType());
            BodyGen::Generate::<1>(gen_body, &raw mut first_data);
        }
        WasmFunctionBuilder::EmitTeeLocal(f, index);
        // Generate the S128 value to be stored.
        // With 50% chance generated from the same sequence.
        let mut store2_range = rt::room!(DataRange);
        if DataRange::get_bool(&raw mut function_range) {
            DataRange::clone(&raw mut store2_range, &raw const function_range);
        } else {
            DataRange::split(&raw mut store2_range, &raw mut function_range);
        }
        BodyGen::Generate::<5>(gen_body, &raw mut function_range);
        // Format of the instruction (supports multi-memory):
        // memory_op (align | 0x40) memory_index offset
        WasmFunctionBuilder::EmitWithPrefix(f, kExprS128StoreMem);
        WasmFunctionBuilder::EmitU32V(f, (align | 0x40) as u32);
        WasmFunctionBuilder::EmitU32V(f, kMemoryIndex0 as u32);
        WasmFunctionBuilder::EmitU64V(f, offset);
        // === The second store. ===
        // Share the same index, value generated from same
        // DataRange and offset is 16 larger.
        WasmFunctionBuilder::EmitGetLocal(f, index);
        BodyGen::Generate::<5>(gen_body, &raw mut store2_range);
        WasmFunctionBuilder::EmitWithPrefix(f, kExprS128StoreMem);
        WasmFunctionBuilder::EmitU32V(f, (align | 0x40) as u32);
        WasmFunctionBuilder::EmitU32V(f, kMemoryIndex0 as u32);
        // offset + 16 shouldn't exceed the 32-bit range.
        let offset2: usize = if !WasmModuleBuilder::IsMemory64(WasmFunctionBuilder::builder(f), kMemoryIndex0 as u32)
            && offset.wrapping_add(16) >= u32::MAX as usize
        {
            offset.wrapping_sub(16)
        } else {
            offset.wrapping_add(16)
        };
        WasmFunctionBuilder::EmitU64V(f, offset2);
        // int32_t main(int32_t, int32_t, int32_t)
        // S128 a = load(index + offset)
        // S128 b = load(index + offset2)
        // S128 c = a ^ b
        // return lane(c, 0) ^ lane(c, 1) ^ lane(c, 2) ^ lane(c, 3)
        if i == 0 {
            // a = load(index + offset)
            WasmFunctionBuilder::EmitGetLocal(f, index);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprS128LoadMem);
            WasmFunctionBuilder::EmitU32V(f, (align | 0x40) as u32);
            WasmFunctionBuilder::EmitU32V(f, kMemoryIndex0 as u32);
            WasmFunctionBuilder::EmitU64V(f, offset);
            // b = load(index + offset2)
            WasmFunctionBuilder::EmitGetLocal(f, index);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprS128LoadMem);
            WasmFunctionBuilder::EmitU32V(f, (align | 0x40) as u32);
            WasmFunctionBuilder::EmitU32V(f, kMemoryIndex0 as u32);
            WasmFunctionBuilder::EmitU64V(f, offset2);
            // c = a ^ b
            WasmFunctionBuilder::EmitWithPrefix(f, kExprS128Xor);
            let xor_result = WasmFunctionBuilder::AddLocal(f, kWasmS128.to_ValueType());
            WasmFunctionBuilder::EmitTeeLocal(f, xor_result);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprI32x4ExtractLane);
            WasmFunctionBuilder::EmitByte(f, 0);
            WasmFunctionBuilder::EmitGetLocal(f, xor_result);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprI32x4ExtractLane);
            WasmFunctionBuilder::EmitByte(f, 1);
            // lane(c, 0) ^ lane(c, 1)
            WasmFunctionBuilder::Emit(f, kExprI32Xor);
            WasmFunctionBuilder::EmitGetLocal(f, xor_result);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprI32x4ExtractLane);
            WasmFunctionBuilder::EmitByte(f, 2);
            WasmFunctionBuilder::EmitGetLocal(f, xor_result);
            WasmFunctionBuilder::EmitWithPrefix(f, kExprI32x4ExtractLane);
            WasmFunctionBuilder::EmitByte(f, 3);
            // lane(c, 2) ^ lane(c, 3)
            WasmFunctionBuilder::Emit(f, kExprI32Xor);
            // lane(c, 0) ^ lane(c, 1) ^ lane(c, 2) ^ lane(c, 3)
            WasmFunctionBuilder::Emit(f, kExprI32Xor);
        }
        WasmFunctionBuilder::Emit(f, kExprEnd);
        if i == 0 {
            WasmModuleBuilder::AddExport(
                builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"main".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                f,
            );
        }
    }
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    base_VectorOf_T_usize_249_a1b3f::<u8>(ZoneBuffer::data(&raw const buffer), ZoneBuffer::size(&raw const buffer))
}

/// Other function signatures: return void with random params.
pub static GenerateWasmModuleForRevec_kNoReturnType: rt::Const<base_Vector_d161b<ValueType>> =
    rt::Const::new(rt::zeroed());

/// Defines what expressions should be generated by the fuzzer besides the MVP
/// ones.
pub type WasmModuleGenerationOption = u32;
pub const kGenerateSIMD: WasmModuleGenerationOption = 0;
pub const kGenerateWasmGC: WasmModuleGenerationOption = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportData {
    pub name: basic_string<i8>,
    pub sig: *const Signature<ValueType>,
    pub sig_index: ModuleTypeIndex,
    pub module_name: basic_string<i8>,
    pub index: u32,
}

impl rt::Destroy for ExportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExportData) { ExportData::dtor(this) }
}

impl ExportData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).sig = (*p1).sig;
        (*this).sig_index = (*p1).sig_index;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).module_name, &raw mut (*p1).module_name);
        (*this).index = (*p1).index;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).module_name);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn ctor_string(
        this: *mut Self,
        name: *mut basic_string<i8>,
        sig: *const Signature<ValueType>,
        module_name: *mut basic_string<i8>,
        index: u32,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
        (*this).sig = sig;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).module_name, module_name);
        (*this).index = index;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleGenerationOptions {
    pub base: EnumSet<u32, i32>,
}

impl WasmModuleGenerationOptions {
    /// Implicitly construct from a `base::EnumSet` (this allows to use `EnumSet`'s
    /// operators on a `WasmModuleGenerationOptions` object).
    #[inline]
    pub unsafe fn new(options: EnumSet<u32, i32>) -> Self { Self { base: options } }

    #[inline]
    pub unsafe fn generate_simd(self) -> bool { self.base.base_contains_T_const_38387(kGenerateSIMD) }

    #[inline]
    pub unsafe fn generate_wasm_gc(self) -> bool { self.base.base_contains_T_const_38387(kGenerateWasmGC) }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn MVP() -> Self { Self::new(EnumSet::<u32, i32>::base_new_a428f()) }

    #[inline]
    pub unsafe fn Simd() -> Self { Self::new(EnumSet::<u32, i32> { bits_: 1, _of: std::marker::PhantomData }) }

    #[inline]
    pub unsafe fn WasmGC() -> Self { Self::new(EnumSet::<u32, i32> { bits_: 2, _of: std::marker::PhantomData }) }

    #[inline]
    pub unsafe fn All() -> Self { Self::new(EnumSet::<u32, i32> { bits_: 3, _of: std::marker::PhantomData }) }
}
