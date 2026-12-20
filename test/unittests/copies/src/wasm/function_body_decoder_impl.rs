// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder-impl.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::uninitialized_algorithms::uninitialized_fill_bool_ptr_bool;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::src::base::bounds::IsInBounds_usize;
use crate::src::base::logging::FatalNoSecurityImpact;
use crate::src::base::small_vector::SmallVector_bool_32_ZoneBoolAllocator;
use crate::src::base::strong_alias::{SharedFlag, op_eq_SharedFlag_ref};
use crate::src::base::vector::{
    VectorOf_ValueBase_FullValidationTag, VectorOf_ValueBase_FullValidationTag_ValueBase_FullValidationTag_ptr,
    Vector_HandlerCase, Vector_ValueBase_FullValidationTag, Vector_const_ValueType, base_Vector_CatchCase_d7e83,
};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{ElementSizeLog2Of, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::kSimd128Size;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_bool_ptr_usize_bool;
use crate::src::copies::lib::__utility::pair::{get_0_WasmOpcode_u32, get_1_WasmOpcode_u32};
use crate::src::copies::lib::__vector::vector::{vector_ValueType, vector_WasmElemSegment, vector_WasmFunction};
use crate::src::copies::lib::array::{
    array_ValueBase_FullValidationTag_2, array_ValueBase_FullValidationTag_3, array_ValueBase_FullValidationTag_4,
    array_ValueBase_FullValidationTag_5, get_0_ValueBase_FullValidationTag_2, get_0_ValueBase_FullValidationTag_3,
    get_0_ValueBase_FullValidationTag_4, get_0_ValueBase_FullValidationTag_5, get_1_ValueBase_FullValidationTag_2,
    get_1_ValueBase_FullValidationTag_3, get_1_ValueBase_FullValidationTag_4, get_1_ValueBase_FullValidationTag_5,
    get_2_ValueBase_FullValidationTag_3, get_2_ValueBase_FullValidationTag_4, get_2_ValueBase_FullValidationTag_5,
    get_3_ValueBase_FullValidationTag_4, get_3_ValueBase_FullValidationTag_5, get_4_ValueBase_FullValidationTag_5,
};
use crate::src::copies::lib::initializer_list::initializer_list_ValueBase_FullValidationTag;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::strings::unicode::{Utf8Variant, utf8_variant};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag};
use crate::src::wasm::function_body_decoder::{
    CheckHardwareSupportsSimd, FunctionBody, LoadTransformationKind, load_transformation_kind,
};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BlockTypeImmediate, BrOnCastImmediate, BranchDepthImmediate, BranchTableImmediate,
    BranchTableIterator_FullValidationTag, CallFunctionImmediate, CallIndirectImmediate, CatchCase, ContIndexImmediate,
    ControlBase_b6fb, ControlKind, EffectHandlerTableImmediate, EffectHandlerTableIterator_FullValidationTag,
    FastZoneVector_ValueBase_FullValidationTag, FastZoneVector_dae2, FastZoneVector_u32, FieldImmediate, GetLoadType,
    GetStoreType, GlobalIndexImmediate, HandlerCase, HeapTypeImmediate, ImmF32Immediate, ImmF64Immediate,
    ImmI32Immediate, ImmI64Immediate, IndexImmediate, MemoryAccessImmediate, MemoryAccessImmediate_Kind,
    MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate, MemoryOrderImmediate,
    Merge_ValueBase_FullValidationTag, NoVector, PcForErrors_1, SelectTypeImmediate, SigIndexImmediate,
    Simd128Immediate, SimdLaneImmediate, StringConstImmediate, StructIndexImmediate, TableCopyImmediate,
    TableIndexImmediate, TableInitImmediate, TagIndexImmediate, TryTableIterator_FullValidationTag,
    ValueBase_FullValidationTag, WasmDecoder_FullValidationTag, kConstantExpression, kControlBlock, kControlIf,
    kControlIfElse, kControlLoop, kControlTry, kControlTryCatch, kControlTryCatchAll, kControlTryTable, kFunctionBody,
    kReachable, kSpecOnlyReachable, kUnreachable,
};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    Exactness, HeapType, IndependentHeapType, IndependentValueType, LoadType, ModuleTypeIndex, RefTypeKind, StoreType,
    ValueType, ValueTypeBase, generic_kind, kAnySubtype, kBottom, kExact, kNonNullable, kNullable, kRef, kRefNull,
    kWasmAnyRef, kWasmBottom, kWasmContRef, kWasmEqRef, kWasmEqRef_, kWasmExnRef, kWasmF32, kWasmF64, kWasmI16,
    kWasmI31Ref, kWasmI32, kWasmI64, kWasmI8, kWasmRefString, kWasmS128, kWasmSharedAnyRef, kWasmSharedEqRef_,
    kWasmStringRef, kWasmStringViewIter, kWasmStringViewWtf16, kWasmStringViewWtf8, kWasmVoid, kWasmWaitqueueRef,
    ref_type_kind,
};
use crate::src::wasm::wasm_constants::{kCatch, kCatchAll, kCatchAllRef, kCatchRef, kLastCatchKind, kOnSuspend, kSwitch};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::kV8MaxWasmArrayNewFixedLength;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmMemory, WasmModule, WasmTable};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kAtomicPrefix, kExprAnyConvertExtern, kExprArrayAtomicAdd, kExprArrayAtomicAnd,
    kExprArrayAtomicCompareExchange, kExprArrayAtomicExchange, kExprArrayAtomicGet, kExprArrayAtomicGetS,
    kExprArrayAtomicGetU, kExprArrayAtomicOr, kExprArrayAtomicSet, kExprArrayAtomicSub, kExprArrayAtomicXor,
    kExprArrayCopy, kExprArrayFill, kExprArrayGet, kExprArrayGetS, kExprArrayGetU, kExprArrayInitData,
    kExprArrayInitElem, kExprArrayLen, kExprArrayNew, kExprArrayNewData, kExprArrayNewDefault, kExprArrayNewElem,
    kExprArrayNewFixed, kExprArraySet, kExprArrayWait, kExprAtomicFence, kExprAtomicNotify, kExprBrOnCast,
    kExprBrOnCastDescEq, kExprBrOnCastDescEqFail, kExprBrOnCastFail, kExprDataDrop, kExprElemDrop,
    kExprExternConvertAny, kExprF16x8Abs, kExprF16x8Add, kExprF16x8Ceil, kExprF16x8DemoteF32x4Zero,
    kExprF16x8DemoteF64x2Zero, kExprF16x8Div, kExprF16x8Eq, kExprF16x8ExtractLane, kExprF16x8Floor, kExprF16x8Ge,
    kExprF16x8Gt, kExprF16x8Le, kExprF16x8Lt, kExprF16x8Max, kExprF16x8Min, kExprF16x8Mul, kExprF16x8Ne,
    kExprF16x8NearestInt, kExprF16x8Neg, kExprF16x8Pmax, kExprF16x8Pmin, kExprF16x8Qfma, kExprF16x8Qfms,
    kExprF16x8ReplaceLane, kExprF16x8SConvertI16x8, kExprF16x8Splat, kExprF16x8Sqrt, kExprF16x8Sub, kExprF16x8Trunc,
    kExprF16x8UConvertI16x8, kExprF32Abs, kExprF32Add, kExprF32Ceil, kExprF32ConvertF64, kExprF32CopySign, kExprF32Div,
    kExprF32Eq, kExprF32Floor, kExprF32Ge, kExprF32Gt, kExprF32Le, kExprF32LoadMemF16, kExprF32Lt, kExprF32Max,
    kExprF32Min, kExprF32Mul, kExprF32Ne, kExprF32NearestInt, kExprF32Neg, kExprF32ReinterpretI32, kExprF32SConvertI32,
    kExprF32SConvertI64, kExprF32Sqrt, kExprF32StoreMemF16, kExprF32Sub, kExprF32Trunc, kExprF32UConvertI32,
    kExprF32UConvertI64, kExprF32x4ExtractLane, kExprF32x4PromoteLowF16x8, kExprF32x4ReplaceLane, kExprF64Abs,
    kExprF64Add, kExprF64Ceil, kExprF64ConvertF32, kExprF64CopySign, kExprF64Div, kExprF64Eq, kExprF64Floor,
    kExprF64Ge, kExprF64Gt, kExprF64Le, kExprF64Lt, kExprF64Max, kExprF64Min, kExprF64Mul, kExprF64Ne,
    kExprF64NearestInt, kExprF64Neg, kExprF64ReinterpretI64, kExprF64SConvertI32, kExprF64SConvertI64, kExprF64Sqrt,
    kExprF64Sub, kExprF64Trunc, kExprF64UConvertI32, kExprF64UConvertI64, kExprF64x2ExtractLane, kExprF64x2ReplaceLane,
    kExprI16x8ExtractLaneS, kExprI16x8ExtractLaneU, kExprI16x8ReplaceLane, kExprI16x8SConvertF16x8,
    kExprI16x8UConvertF16x8, kExprI31GetS, kExprI31GetU, kExprI32Add, kExprI32And, kExprI32AtomicAdd,
    kExprI32AtomicAdd16U, kExprI32AtomicAdd8U, kExprI32AtomicAnd, kExprI32AtomicAnd16U, kExprI32AtomicAnd8U,
    kExprI32AtomicCompareExchange, kExprI32AtomicCompareExchange16U, kExprI32AtomicCompareExchange8U,
    kExprI32AtomicExchange, kExprI32AtomicExchange16U, kExprI32AtomicExchange8U, kExprI32AtomicLoad,
    kExprI32AtomicLoad16U, kExprI32AtomicLoad8U, kExprI32AtomicOr, kExprI32AtomicOr16U, kExprI32AtomicOr8U,
    kExprI32AtomicStore, kExprI32AtomicStore16U, kExprI32AtomicStore8U, kExprI32AtomicSub, kExprI32AtomicSub16U,
    kExprI32AtomicSub8U, kExprI32AtomicWait, kExprI32AtomicXor, kExprI32AtomicXor16U, kExprI32AtomicXor8U, kExprI32Clz,
    kExprI32Const, kExprI32ConvertI64, kExprI32Ctz, kExprI32DivS, kExprI32DivU, kExprI32Eq, kExprI32Eqz, kExprI32GeS,
    kExprI32GeU, kExprI32GtS, kExprI32GtU, kExprI32Ior, kExprI32LeS, kExprI32LeU, kExprI32LtS, kExprI32LtU,
    kExprI32Mul, kExprI32Ne, kExprI32Popcnt, kExprI32ReinterpretF32, kExprI32RemS, kExprI32RemU, kExprI32Rol,
    kExprI32Ror, kExprI32SConvertF32, kExprI32SConvertF64, kExprI32SConvertSatF32, kExprI32SConvertSatF64, kExprI32Shl,
    kExprI32ShrS, kExprI32ShrU, kExprI32Sub, kExprI32UConvertF32, kExprI32UConvertF64, kExprI32UConvertSatF32,
    kExprI32UConvertSatF64, kExprI32Xor, kExprI32x4ExtractLane, kExprI32x4ReplaceLane, kExprI64Add, kExprI64Add128,
    kExprI64And, kExprI64AtomicAdd, kExprI64AtomicAdd16U, kExprI64AtomicAdd32U, kExprI64AtomicAdd8U, kExprI64AtomicAnd,
    kExprI64AtomicAnd16U, kExprI64AtomicAnd32U, kExprI64AtomicAnd8U, kExprI64AtomicCompareExchange,
    kExprI64AtomicCompareExchange16U, kExprI64AtomicCompareExchange32U, kExprI64AtomicCompareExchange8U,
    kExprI64AtomicExchange, kExprI64AtomicExchange16U, kExprI64AtomicExchange32U, kExprI64AtomicExchange8U,
    kExprI64AtomicLoad, kExprI64AtomicLoad16U, kExprI64AtomicLoad32U, kExprI64AtomicLoad8U, kExprI64AtomicOr,
    kExprI64AtomicOr16U, kExprI64AtomicOr32U, kExprI64AtomicOr8U, kExprI64AtomicStore, kExprI64AtomicStore16U,
    kExprI64AtomicStore32U, kExprI64AtomicStore8U, kExprI64AtomicSub, kExprI64AtomicSub16U, kExprI64AtomicSub32U,
    kExprI64AtomicSub8U, kExprI64AtomicWait, kExprI64AtomicXor, kExprI64AtomicXor16U, kExprI64AtomicXor32U,
    kExprI64AtomicXor8U, kExprI64Clz, kExprI64Ctz, kExprI64DivS, kExprI64DivU, kExprI64Eq, kExprI64Eqz, kExprI64GeS,
    kExprI64GeU, kExprI64GtS, kExprI64GtU, kExprI64Ior, kExprI64LeS, kExprI64LeU, kExprI64LtS, kExprI64LtU,
    kExprI64Mul, kExprI64MulWideS, kExprI64MulWideU, kExprI64Ne, kExprI64Popcnt, kExprI64ReinterpretF64, kExprI64RemS,
    kExprI64RemU, kExprI64Rol, kExprI64Ror, kExprI64SConvertF32, kExprI64SConvertF64, kExprI64SConvertI32,
    kExprI64SConvertSatF32, kExprI64SConvertSatF64, kExprI64Shl, kExprI64ShrS, kExprI64ShrU, kExprI64Sub,
    kExprI64Sub128, kExprI64UConvertF32, kExprI64UConvertF64, kExprI64UConvertI32, kExprI64UConvertSatF32,
    kExprI64UConvertSatF64, kExprI64Xor, kExprI64x2ExtractLane, kExprI64x2ReplaceLane, kExprI8x16ExtractLaneS,
    kExprI8x16ExtractLaneU, kExprI8x16ReplaceLane, kExprI8x16Shuffle, kExprLocalGet, kExprMemoryCopy, kExprMemoryFill,
    kExprMemoryInit, kExprPause, kExprPublish, kExprRefCast, kExprRefCastDescEq, kExprRefCastDescEqNull,
    kExprRefCastNop, kExprRefCastNull, kExprRefGetDesc, kExprRefI31, kExprRefI31Shared, kExprRefTest, kExprRefTestNull,
    kExprReturnCall, kExprReturnCallIndirect, kExprReturnCallRef, kExprS128Const, kExprS128Load16Lane,
    kExprS128Load16Splat, kExprS128Load16x4S, kExprS128Load16x4U, kExprS128Load32Lane, kExprS128Load32Splat,
    kExprS128Load32Zero, kExprS128Load32x2S, kExprS128Load32x2U, kExprS128Load64Lane, kExprS128Load64Splat,
    kExprS128Load64Zero, kExprS128Load8Lane, kExprS128Load8Splat, kExprS128Load8x8S, kExprS128Load8x8U,
    kExprS128LoadMem, kExprS128Store16Lane, kExprS128Store32Lane, kExprS128Store64Lane, kExprS128Store8Lane,
    kExprS128StoreMem, kExprStringAsIter, kExprStringAsWtf16, kExprStringAsWtf8, kExprStringCompare, kExprStringConcat,
    kExprStringConst, kExprStringEncodeLossyUtf8, kExprStringEncodeLossyUtf8Array, kExprStringEncodeUtf8,
    kExprStringEncodeUtf8Array, kExprStringEncodeWtf16, kExprStringEncodeWtf16Array, kExprStringEncodeWtf8,
    kExprStringEncodeWtf8Array, kExprStringEq, kExprStringFromCodePoint, kExprStringHash, kExprStringIsUSVSequence,
    kExprStringMeasureUtf8, kExprStringMeasureWtf16, kExprStringMeasureWtf8, kExprStringNewLossyUtf8,
    kExprStringNewLossyUtf8Array, kExprStringNewUtf8, kExprStringNewUtf8Array, kExprStringNewUtf8ArrayTry,
    kExprStringNewUtf8Try, kExprStringNewWtf16, kExprStringNewWtf16Array, kExprStringNewWtf8, kExprStringNewWtf8Array,
    kExprStringViewIterAdvance, kExprStringViewIterNext, kExprStringViewIterRewind, kExprStringViewIterSlice,
    kExprStringViewWtf16Encode, kExprStringViewWtf16GetCodeunit, kExprStringViewWtf16Length, kExprStringViewWtf16Slice,
    kExprStringViewWtf8Advance, kExprStringViewWtf8EncodeLossyUtf8, kExprStringViewWtf8EncodeUtf8,
    kExprStringViewWtf8EncodeWtf8, kExprStringViewWtf8Slice, kExprStructAtomicAdd, kExprStructAtomicAnd,
    kExprStructAtomicCompareExchange, kExprStructAtomicExchange, kExprStructAtomicGet, kExprStructAtomicGetS,
    kExprStructAtomicGetU, kExprStructAtomicOr, kExprStructAtomicSet, kExprStructAtomicSub, kExprStructAtomicXor,
    kExprStructGet, kExprStructGetS, kExprStructGetU, kExprStructNew, kExprStructNewDefault, kExprStructNewDefaultDesc,
    kExprStructNewDesc, kExprStructSet, kExprStructWait, kExprTableCopy, kExprTableFill, kExprTableGrow,
    kExprTableInit, kExprTableSize, kExprWaitqueueNew, kExprWaitqueueNotify, kGCPrefix, kNumericPrefix,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_subtyping::{
    EquivalentIndices, EquivalentTypes, IsSameTypeHierarchy, IsSubtypeOf_ValueType_ValueType_WasmModule_ptr,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::SmallZoneVector_bool_32;
use crate::test_::unittests::copies::lib::__algorithm::any_of::any_of_CatchCase_ptr_Lambda;
use crate::test_::unittests::copies::lib::array::array_fn_256;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    EmptyInterfaceBase_PublishTrackingInterface, PublishTrackingInterface,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8 {
    pub base: WasmDecoder_FullValidationTag,
    pub locals_offset_: u32,
    pub interface_: PublishTrackingInterface,
    // The value stack, stored as individual pointers for maximum performance.
    pub stack_: FastZoneVector_ValueBase_FullValidationTag,
    // Indicates whether the local with the given index is currently initialized.
    // Entries for defaultable locals are meaningless; we have a byte for each
    // local because we expect that the effort required to densify this bit
    // vector would more than offset the memory savings.
    pub initialized_locals_: *mut bool,
    // Keeps track of initializing assignments to non-defaultable locals that
    // happened, so they can be discarded at the end of the current block.
    // Contains no duplicates, so the size of this stack is bounded (and pre-
    // allocated) to the number of non-defaultable locals in the function.
    pub locals_initializers_stack_: FastZoneVector_u32,
    // Control stack (blocks, loops, ifs, ...).
    pub control_: FastZoneVector_dae2,
    // Controls whether code should be generated for the current block (basically
    // a cache for {ok() && control_.back().reachable()}).
    pub current_code_reachable_and_ok_: bool,
    // Performance optimization: bail out of any functions dealing with non-
    // defaultable locals early when there are no such locals anyway.
    pub has_nondefaultable_locals_: bool,
    // Depth of the current try block.
    pub current_catch_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_vtable {
    pub destroy: unsafe fn(*mut WasmFullDecoder_c1a8),
    pub delete: unsafe fn(*mut WasmFullDecoder_c1a8),
    pub onFirstError: unsafe fn(*mut WasmFullDecoder_c1a8),
}

impl rt::Destroy for WasmFullDecoder_c1a8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFullDecoder_c1a8) { WasmFullDecoder_c1a8::dtor(this) }
}

pub static WasmFullDecoder_c1a8_VTABLE: rt::Const<(rt::VTable<WasmFullDecoder_c1a8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmFullDecoder_c1a8_vtable {
            destroy: WasmFullDecoder_c1a8::dtor,
            delete: |p0| unsafe {
                WasmFullDecoder_c1a8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: WasmFullDecoder_c1a8::onFirstError,
        },
    },));

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        enabled: WasmEnabledFeatures,
        detected: *mut WasmDetectedFeatures,
        body: *const FunctionBody,
    ) {
        WasmDecoder_FullValidationTag::ctor(
            this as *mut WasmDecoder_FullValidationTag,
            zone,
            module,
            enabled,
            detected,
            (*body).sig,
            (*body).start,
            (*body).end,
            (*body).offset,
        );
        (*this).base.base.vptr = &raw const WasmFullDecoder_c1a8_VTABLE.0.0.slots as *const rt::Table;
        (*this).locals_offset_ = 0;
        (*this).interface_ = PublishTrackingInterface::new();
        (*this).stack_ = FastZoneVector_ValueBase_FullValidationTag::new(16, zone);
        (*this).locals_initializers_stack_ = FastZoneVector_u32::new();
        (*this).control_ = FastZoneVector_dae2::new(16, zone);
        (*this).current_code_reachable_and_ok_ = true;
        (*this).has_nondefaultable_locals_ = true;
        (*this).current_catch_ = -1;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmFullDecoder_c1a8_VTABLE.0.0.slots as *const rt::Table;
        FastZoneVector_dae2::Reset(&raw mut (*this).control_, (*this).base.zone_);
        FastZoneVector_ValueBase_FullValidationTag::Reset(&raw mut (*this).stack_, (*this).base.zone_);
        FastZoneVector_u32::Reset(&raw mut (*this).locals_initializers_stack_, (*this).base.zone_);
        WasmDecoder_FullValidationTag::dtor(this as *mut WasmDecoder_FullValidationTag);
    }

    #[inline]
    pub unsafe fn interface(this: *mut Self) -> *mut PublishTrackingInterface { &raw mut (*this).interface_ }

    #[inline]
    pub unsafe fn Decode(this: *mut Self) {
        (*this).locals_offset_ = Decoder::pc_offset(this as *const Decoder);
        let locals_length = WasmDecoder_FullValidationTag::DecodeLocals(
            this as *mut WasmDecoder_FullValidationTag,
            Decoder::pc(this as *const Decoder),
        );
        if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
            Self::TraceFailed(this);
            return;
        }
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        let mut non_defaultable: i32 = 0;
        let params_count = FunctionSig::parameter_count((*this).base.sig_) as u32;
        let mut index = params_count;
        while index < WasmDecoder_FullValidationTag::num_locals(this as *const WasmDecoder_FullValidationTag) {
            if !WasmDecoder_FullValidationTag::local_type(this as *const WasmDecoder_FullValidationTag, index)
                .base
                .is_defaultable()
            {
                non_defaultable = non_defaultable.wrapping_add(1);
            }
            // We need this because reference locals are initialized with null, and
            // later we run a lowering step for null based on {detected_}.
            if WasmDecoder_FullValidationTag::local_type(this as *const WasmDecoder_FullValidationTag, index)
                .base
                .is_ref()
            {
                WasmDetectedFeatures::add_reftypes((*this).base.detected_);
            }
            index = index.wrapping_add(1);
        }
        Self::InitializeInitializedLocalsTracking(this, non_defaultable);
        // Cannot use CALL_INTERFACE_* macros because control is empty.
        Self::DecodeFunctionBody(this);
        // Decoding can fail even without validation, e.g. due to missing Liftoff
        // support.
        if Decoder::failed(this as *const Decoder) {
            Self::TraceFailed(this);
            return;
        }
        if !(!Decoder_FullValidationTag::validate || FastZoneVector_dae2::empty(&raw const (*this).control_)) {
            if FastZoneVector_dae2::size(&raw const (*this).control_) > 1 {
                WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*FastZoneVector_dae2::back(&raw mut (*this).control_)).base.pc(),
                    c"unterminated control structure".as_ptr(),
                );
            } else {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"function body must end with \"end\" opcode".as_ptr(),
                );
            }
            Self::TraceFailed(this);
            return;
        }
        // Cannot use CALL_INTERFACE_* macros because control is empty.
        if Decoder::failed(this as *const Decoder) {
            Self::TraceFailed(this);
            return;
        }
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"wasm-decode ok\n\n".as_ptr(), rt::va!());
        }
    }

    #[inline]
    pub unsafe fn TraceFailed(this: *mut Self) {
        if WasmError::offset(&raw const (*this).base.base.error_) != 0 {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"wasm-error module+%-6d func+%d: %s\n\n".as_ptr(),
                    rt::va!(
                        WasmError::offset(&raw const (*this).base.base.error_),
                        Decoder::GetBufferRelativeOffset(
                            this as *const Decoder,
                            WasmError::offset(&raw const (*this).base.base.error_)
                        ),
                        string::c_str(WasmError::message(&raw const (*this).base.base.error_))
                    ),
                );
            }
        } else if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"wasm-error: %s\n\n".as_ptr(),
                rt::va!(string::c_str(WasmError::message(&raw const (*this).base.base.error_))),
            );
        }
    }

    #[inline]
    pub unsafe fn SafeOpcodeNameAt(this: *mut Self, pc: *const u8) -> *const i8 {
        if pc.is_null() {
            return c"<null>".as_ptr();
        }
        if pc >= (*this).base.base.end_ {
            return c"<end>".as_ptr();
        }
        let mut opcode = *pc as WasmOpcode;
        if !WasmOpcodes::IsPrefixOpcode(opcode) {
            return WasmOpcodes::OpcodeName(opcode);
        }
        opcode = Decoder::read_prefixed_opcode_FullValidationTag(this as *mut Decoder, pc, c"prefixed opcode".as_ptr())
            .first;
        WasmOpcodes::OpcodeName(opcode)
    }

    #[inline]
    pub unsafe fn control_depth(this: *const Self) -> u32 { FastZoneVector_dae2::size(&raw const (*this).control_) }

    #[inline]
    pub unsafe fn control_at(this: *mut Self, depth: u32) -> *mut ControlBase_b6fb {
        FastZoneVector_dae2::end(&raw const (*this).control_).sub(1).offset((depth as isize).wrapping_neg())
    }

    #[inline]
    pub unsafe fn stack_size(this: *const Self) -> u32 {
        FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
    }

    #[inline]
    pub unsafe fn stack_value(this: *const Self, depth: u32) -> *mut ValueBase_FullValidationTag {
        FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
            .offset((depth as isize).wrapping_neg())
    }

    #[inline]
    pub unsafe fn current_catch(this: *const Self) -> i32 { (*this).current_catch_ }

    #[inline]
    pub unsafe fn control_depth_of_current_catch(this: *const Self) -> u32 {
        Self::control_depth(this).wrapping_sub(1).wrapping_sub(Self::current_catch(this) as u32)
    }

    #[inline]
    pub unsafe fn is_local_initialized(this: *mut Self, local_index: u32) -> bool {
        if !(*this).has_nondefaultable_locals_ {
            return true;
        }
        *(*this).initialized_locals_.offset(local_index as isize)
    }

    #[inline]
    pub unsafe fn set_local_initialized(this: *mut Self, local_index: u32) {
        if !(*this).has_nondefaultable_locals_ {
            return;
        }
        // This implicitly covers defaultable locals too (which are always
        // initialized).
        if Self::is_local_initialized(this, local_index) {
            return;
        }
        *(*this).initialized_locals_.offset(local_index as isize) = true;
        FastZoneVector_u32::push(&raw mut (*this).locals_initializers_stack_, local_index);
    }

    #[inline]
    pub unsafe fn locals_initialization_stack_depth(this: *const Self) -> u32 {
        FastZoneVector_u32::size(&raw const (*this).locals_initializers_stack_)
    }

    #[inline]
    pub unsafe fn RollbackLocalsInitialization(this: *mut Self, c: *mut ControlBase_b6fb) {
        if !(*this).has_nondefaultable_locals_ {
            return;
        }
        let previous_stack_height = (*c).init_stack_depth;
        while FastZoneVector_u32::size(&raw const (*this).locals_initializers_stack_) > previous_stack_height {
            let local_index = *FastZoneVector_u32::back(&raw mut (*this).locals_initializers_stack_);
            FastZoneVector_u32::pop(&raw mut (*this).locals_initializers_stack_, 1);
            *(*this).initialized_locals_.offset(local_index as isize) = false;
        }
    }

    #[inline]
    pub unsafe fn InitializeInitializedLocalsTracking(this: *mut Self, non_defaultable_locals: i32) {
        (*this).has_nondefaultable_locals_ = non_defaultable_locals > 0;
        if !(*this).has_nondefaultable_locals_ {
            return;
        }
        (*this).initialized_locals_ =
            Zone::AllocateArray_bool_bool_array((*this).base.zone_, (*this).base.num_locals_ as usize);
        // Parameters are always initialized.
        let num_params = FunctionSig::parameter_count((*this).base.sig_);
        fill_n_bool_ptr_usize_bool((*this).initialized_locals_, num_params, &true);
        // Locals are initialized if they are defaultable.
        let mut i = num_params;
        while i < (*this).base.num_locals_ as usize {
            *(*this).initialized_locals_.add(i) = (*(*this).base.local_types_.add(i)).base.is_defaultable();
            i = i.wrapping_add(1);
        }
        FastZoneVector_u32::EnsureMoreCapacity(
            &raw mut (*this).locals_initializers_stack_,
            non_defaultable_locals,
            (*this).base.zone_,
        );
    }

    #[inline]
    pub unsafe fn DecodeFunctionBody(this: *mut Self) {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c"wasm-decode %p...%p (module+%u, %d bytes)\n".as_ptr(),
                rt::va!(
                    Decoder::start(this as *const Decoder),
                    Decoder::end(this as *const Decoder),
                    Decoder::pc_offset(this as *const Decoder),
                    rt::ptr_diff(Decoder::end(this as *const Decoder), Decoder::start(this as *const Decoder)) as i32
                ),
            );
        }
        // Set up initial function block.
        let kStackDepth: u32 = 0;
        let kInitStackDepth: u32 = 0;
        FastZoneVector_dae2::EnsureMoreCapacity(&raw mut (*this).control_, 1, (*this).base.zone_);
        FastZoneVector_dae2::emplace_back_Zone_ptr_ref_400a(
            &raw mut (*this).control_,
            (*this).base.zone_,
            kControlBlock,
            kStackDepth,
            kInitStackDepth,
            (*this).base.base.pc_,
            kReachable,
        );
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        Self::InitMerge_mutrtcvoid(this, &raw mut (*c).start_merge, 0, std::ptr::null_mut::<rt::c_void>());
        Self::wasm_InitMerge_Lambda_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_e4d85(
            this,
            &raw mut (*c).end_merge,
            FunctionSig::return_count((*this).base.sig_) as u32,
            WasmFullDecoder_c1a8_DecodeFunctionBody_Lambda { this_: this },
        );
        if (*this).current_code_reachable_and_ok_ {}
        if (*(*this).base.current_inst_trace_).first == 0 {
            // Decode the function body.
            while (*this).base.base.pc_ < (*this).base.base.end_ {
                // Most operations only grow the stack by at least one element (unary
                // and binary operations, local.get, constants, ...). Thus check that
                // there is enough space for those operations centrally, and avoid any
                // bounds checks in those operations.
                FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                    &raw mut (*this).stack_,
                    1,
                    (*this).base.zone_,
                );
                let first_byte = *(*this).base.base.pc_;
                let opcode = first_byte as WasmOpcode;
                if (*this).current_code_reachable_and_ok_ {}
                let mut len: i32 = 0;
                // Allowing two of the most common decoding functions to get inlined
                // appears to be the sweet spot.
                // Handling _all_ opcodes via a giant switch-statement has been tried
                // and found to be slower than calling through the handler table.
                if opcode as i32 == kExprLocalGet as i32 {
                    len = Self::DecodeLocalGet(this, opcode);
                } else if opcode as i32 == kExprI32Const as i32 {
                    len = Self::DecodeI32Const(this, opcode);
                } else {
                    let handler = Self::GetOpcodeHandler(this, first_byte);
                    len = rt::known(handler)(this, opcode);
                }
                (*this).base.base.pc_ = (*this).base.base.pc_.offset(len as isize);
            }
        } else {
            // Decode the function body.
            while (*this).base.base.pc_ < (*this).base.base.end_ {
                if (*(*this).base.current_inst_trace_).first == Decoder::pc_offset(this as *const Decoder) {
                    if FlagValues::trace_wasm_decoder.to_bool() {
                        PrintF(
                            c"Emit trace at 0x%x with ID[0x%x]\n".as_ptr(),
                            rt::va!(
                                Decoder::pc_offset(this as *const Decoder),
                                (*(*this).base.current_inst_trace_).second
                            ),
                        );
                    }
                    if (*this).current_code_reachable_and_ok_ {}
                    (*this).base.current_inst_trace_ = (*this).base.current_inst_trace_.add(1);
                }
                // Most operations only grow the stack by at least one element (unary
                // and binary operations, local.get, constants, ...). Thus check that
                // there is enough space for those operations centrally, and avoid any
                // bounds checks in those operations.
                FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                    &raw mut (*this).stack_,
                    1,
                    (*this).base.zone_,
                );
                let first_byte = *(*this).base.base.pc_;
                let opcode = first_byte as WasmOpcode;
                if (*this).current_code_reachable_and_ok_ {}
                let handler = Self::GetOpcodeHandler(this, first_byte);
                let mut len: i32 = rt::known(handler)(this, opcode);
                (*this).base.base.pc_ = (*this).base.base.pc_.offset(len as isize);
            }
        }
        // Even without validation, compilation could fail because of bailouts,
        // e.g., unsupported operations in Liftoff or the decoder for Wasm-in-JS
        // inlining. In those cases, {pc_} did not necessarily advance until {end_}.
        if (*this).base.base.pc_ != (*this).base.base.end_ {
            // `DecodeError` is only available when validating, hence this guard.
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"Beyond end of code".as_ptr(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_DecodeFunctionBody_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
}

impl WasmFullDecoder_c1a8_DecodeFunctionBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> ValueBase_FullValidationTag {
        ValueBase_FullValidationTag::new(
            (*(*this).this_).base.base.pc_,
            FunctionSig::GetReturn((*(*this).this_).base.sig_, i as usize),
        )
    }
}

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn HasCatchAll(this: *const Self, block: *mut ControlBase_b6fb) -> bool {
        any_of_CatchCase_ptr_Lambda(
            (*block).catch_cases.begin(),
            (*block).catch_cases.end(),
            WasmFullDecoder_c1a8_HasCatchAll_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_HasCatchAll_Lambda {
    pub _empty: u8,
}

impl WasmFullDecoder_c1a8_HasCatchAll_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, catch_case: *const CatchCase) -> bool {
        (*catch_case).kind == kCatchAll || (*catch_case).kind == kCatchAllRef
    }
}

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn UnreachableValue(pc: *const u8) -> ValueBase_FullValidationTag {
        ValueBase_FullValidationTag::new(pc, kWasmBottom.base.to_ValueType())
    }

    #[inline]
    pub unsafe fn SetSucceedingCodeDynamicallyUnreachable(this: *mut Self) {
        let current = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if ControlBase_b6fb::reachable(current) {
            (*current).reachability = kSpecOnlyReachable;
            (*this).current_code_reachable_and_ok_ = false;
        }
    }

    // Mark that the current try-catch block might throw.
    // We only generate catch handlers for blocks that might throw.
    #[inline]
    pub unsafe fn MarkMightThrow(this: *mut Self) {
        if !(*this).current_code_reachable_and_ok_ || Self::current_catch(this) == -1 {
            return;
        }
        (*Self::control_at(this, Self::control_depth_of_current_catch(this))).might_throw = true;
    }

    #[inline(always)]
    pub unsafe fn TableAddressType(this: *mut Self, table: *const WasmTable) -> ValueType {
        (if WasmTable::is_table64(table) { kWasmI64 } else { kWasmI32 }).to_ValueType()
    }

    #[inline(always)]
    pub unsafe fn MemoryAddressType(this: *mut Self, memory: *const WasmMemory) -> ValueType {
        (if WasmMemory::is_memory64(memory) { kWasmI64 } else { kWasmI32 }).to_ValueType()
    }

    #[inline(always)]
    pub unsafe fn MakeMemoryAccessImmediate(
        this: *mut Self,
        pc_offset: u32,
        max_alignment: u32,
        kind: MemoryAccessImmediate_Kind,
    ) -> MemoryAccessImmediate {
        let mut v_1 = rt::room!(MemoryAccessImmediate);
        MemoryAccessImmediate::ctor_FullValidationTag(
            &raw mut v_1,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(pc_offset as isize),
            max_alignment,
            (*this).base.enabled_.has_acquire_release(),
            kind,
            Self::validate,
        );
        v_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_TraceLine {
    pub _empty: u8,
}

impl WasmFullDecoder_c1a8_TraceLine {
    #[inline]
    pub unsafe fn new(p1: *mut WasmFullDecoder_c1a8) -> Self { Self { _empty: 0 } }
}

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn DecodeNop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeNopImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeNopImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        1
    }

    #[inline]
    pub unsafe fn DecodeNopForTestingUnsupportedInLiftoff(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeNopForTestingUnsupportedInLiftoffImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeNopForTestingUnsupportedInLiftoffImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || FlagValues::enable_testing_opcode_in_wasm.to_bool()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%x".as_ptr(),
                opcode,
            );
            return 0;
        }
        if (*this).current_code_reachable_and_ok_ {}
        // Return {0} if we failed, to not advance the pc past the end.
        if Decoder::failed(this as *const Decoder) {
            return 0;
        }
        1
    }

    #[inline]
    pub unsafe fn DecodeF32Abs(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32AbsImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32AbsImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32Abs)
    }

    #[inline]
    pub unsafe fn DecodeF32Add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32AddImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32AddImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32Add)
    }

    #[inline]
    pub unsafe fn DecodeF32Ceil(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32CeilImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32CeilImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32Ceil)
    }

    #[inline]
    pub unsafe fn DecodeF32ConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32ConvertF64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32ConvertF64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_d(this, kExprF32ConvertF64)
    }

    #[inline]
    pub unsafe fn DecodeF32CopySign(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32CopySignImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32CopySignImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32CopySign)
    }

    #[inline]
    pub unsafe fn DecodeF32Div(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32DivImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32DivImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32Div)
    }

    #[inline]
    pub unsafe fn DecodeF32Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32EqImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32EqImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ff(this, kExprF32Eq)
    }

    #[inline]
    pub unsafe fn DecodeF32Floor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32FloorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32FloorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32Floor)
    }

    #[inline]
    pub unsafe fn DecodeF32Ge(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32GeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32GeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ff(this, kExprF32Ge)
    }

    #[inline]
    pub unsafe fn DecodeF32Gt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32GtImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32GtImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ff(this, kExprF32Gt)
    }

    #[inline]
    pub unsafe fn DecodeF32Le(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32LeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32LeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ff(this, kExprF32Le)
    }

    #[inline]
    pub unsafe fn DecodeF32Lt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32LtImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32LtImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ff(this, kExprF32Lt)
    }

    #[inline]
    pub unsafe fn DecodeF32Max(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32MaxImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32MaxImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32Max)
    }

    #[inline]
    pub unsafe fn DecodeF32Min(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32MinImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32MinImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32Min)
    }

    #[inline]
    pub unsafe fn DecodeF32Mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32MulImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32MulImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32Mul)
    }

    #[inline]
    pub unsafe fn DecodeF32Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32NeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32NeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ff(this, kExprF32Ne)
    }

    #[inline]
    pub unsafe fn DecodeF32NearestInt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32NearestIntImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32NearestIntImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32NearestInt)
    }

    #[inline]
    pub unsafe fn DecodeF32Neg(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32NegImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32NegImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32Neg)
    }

    #[inline]
    pub unsafe fn DecodeF32ReinterpretI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32ReinterpretI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32ReinterpretI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_i(this, kExprF32ReinterpretI32)
    }

    #[inline]
    pub unsafe fn DecodeF32SConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32SConvertI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32SConvertI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_i(this, kExprF32SConvertI32)
    }

    #[inline]
    pub unsafe fn DecodeF32SConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32SConvertI64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32SConvertI64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_l(this, kExprF32SConvertI64)
    }

    #[inline]
    pub unsafe fn DecodeF32Sqrt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32SqrtImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32SqrtImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32Sqrt)
    }

    #[inline]
    pub unsafe fn DecodeF32Sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32SubImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32SubImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_ff(this, kExprF32Sub)
    }

    #[inline]
    pub unsafe fn DecodeF32Trunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32TruncImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32TruncImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_f(this, kExprF32Trunc)
    }

    #[inline]
    pub unsafe fn DecodeF32UConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32UConvertI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32UConvertI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_i(this, kExprF32UConvertI32)
    }

    #[inline]
    pub unsafe fn DecodeF32UConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32UConvertI64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32UConvertI64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_f_l(this, kExprF32UConvertI64)
    }

    #[inline]
    pub unsafe fn DecodeF64Abs(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64AbsImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64AbsImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64Abs)
    }

    #[inline]
    pub unsafe fn DecodeF64Add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64AddImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64AddImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64Add)
    }

    #[inline]
    pub unsafe fn DecodeF64Ceil(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64CeilImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64CeilImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64Ceil)
    }

    #[inline]
    pub unsafe fn DecodeF64ConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64ConvertF32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64ConvertF32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_f(this, kExprF64ConvertF32)
    }

    #[inline]
    pub unsafe fn DecodeF64CopySign(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64CopySignImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64CopySignImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64CopySign)
    }

    #[inline]
    pub unsafe fn DecodeF64Div(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64DivImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64DivImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64Div)
    }

    #[inline]
    pub unsafe fn DecodeF64Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64EqImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64EqImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_dd(this, kExprF64Eq)
    }

    #[inline]
    pub unsafe fn DecodeF64Floor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64FloorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64FloorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64Floor)
    }

    #[inline]
    pub unsafe fn DecodeF64Ge(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64GeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64GeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_dd(this, kExprF64Ge)
    }

    #[inline]
    pub unsafe fn DecodeF64Gt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64GtImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64GtImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_dd(this, kExprF64Gt)
    }

    #[inline]
    pub unsafe fn DecodeF64Le(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64LeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64LeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_dd(this, kExprF64Le)
    }

    #[inline]
    pub unsafe fn DecodeF64Lt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64LtImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64LtImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_dd(this, kExprF64Lt)
    }

    #[inline]
    pub unsafe fn DecodeF64Max(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64MaxImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64MaxImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64Max)
    }

    #[inline]
    pub unsafe fn DecodeF64Min(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64MinImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64MinImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64Min)
    }

    #[inline]
    pub unsafe fn DecodeF64Mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64MulImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64MulImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64Mul)
    }

    #[inline]
    pub unsafe fn DecodeF64Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64NeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64NeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_dd(this, kExprF64Ne)
    }

    #[inline]
    pub unsafe fn DecodeF64NearestInt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64NearestIntImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64NearestIntImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64NearestInt)
    }

    #[inline]
    pub unsafe fn DecodeF64Neg(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64NegImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64NegImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64Neg)
    }

    #[inline]
    pub unsafe fn DecodeF64ReinterpretI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64ReinterpretI64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64ReinterpretI64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_l(this, kExprF64ReinterpretI64)
    }

    #[inline]
    pub unsafe fn DecodeF64SConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64SConvertI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64SConvertI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_i(this, kExprF64SConvertI32)
    }

    #[inline]
    pub unsafe fn DecodeF64SConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64SConvertI64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64SConvertI64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_l(this, kExprF64SConvertI64)
    }

    #[inline]
    pub unsafe fn DecodeF64Sqrt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64SqrtImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64SqrtImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64Sqrt)
    }

    #[inline]
    pub unsafe fn DecodeF64Sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64SubImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64SubImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_dd(this, kExprF64Sub)
    }

    #[inline]
    pub unsafe fn DecodeF64Trunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64TruncImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64TruncImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_d(this, kExprF64Trunc)
    }

    #[inline]
    pub unsafe fn DecodeF64UConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64UConvertI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64UConvertI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_i(this, kExprF64UConvertI32)
    }

    #[inline]
    pub unsafe fn DecodeF64UConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64UConvertI64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64UConvertI64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_d_l(this, kExprF64UConvertI64)
    }

    #[inline]
    pub unsafe fn DecodeI32And(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32AndImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32AndImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32And)
    }

    #[inline]
    pub unsafe fn DecodeI32Clz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ClzImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ClzImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_i(this, kExprI32Clz)
    }

    #[inline]
    pub unsafe fn DecodeI32ConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ConvertI64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ConvertI64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_l(this, kExprI32ConvertI64)
    }

    #[inline]
    pub unsafe fn DecodeI32Ctz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32CtzImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32CtzImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_i(this, kExprI32Ctz)
    }

    #[inline]
    pub unsafe fn DecodeI32DivS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32DivSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32DivSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32DivS)
    }

    #[inline]
    pub unsafe fn DecodeI32DivU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32DivUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32DivUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32DivU)
    }

    #[inline]
    pub unsafe fn DecodeI32Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32EqImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32EqImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Eq)
    }

    #[inline]
    pub unsafe fn DecodeI32Eqz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32EqzImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32EqzImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_i(this, kExprI32Eqz)
    }

    #[inline]
    pub unsafe fn DecodeI32GeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32GeSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32GeSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32GeS)
    }

    #[inline]
    pub unsafe fn DecodeI32GeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32GeUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32GeUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32GeU)
    }

    #[inline]
    pub unsafe fn DecodeI32GtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32GtSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32GtSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32GtS)
    }

    #[inline]
    pub unsafe fn DecodeI32GtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32GtUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32GtUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32GtU)
    }

    #[inline]
    pub unsafe fn DecodeI32Ior(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32IorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32IorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Ior)
    }

    #[inline]
    pub unsafe fn DecodeI32LeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32LeSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32LeSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32LeS)
    }

    #[inline]
    pub unsafe fn DecodeI32LeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32LeUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32LeUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32LeU)
    }

    #[inline]
    pub unsafe fn DecodeI32LtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32LtSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32LtSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32LtS)
    }

    #[inline]
    pub unsafe fn DecodeI32LtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32LtUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32LtUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32LtU)
    }

    #[inline]
    pub unsafe fn DecodeI32Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32NeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32NeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Ne)
    }

    #[inline]
    pub unsafe fn DecodeI32Popcnt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32PopcntImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32PopcntImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_i(this, kExprI32Popcnt)
    }

    #[inline]
    pub unsafe fn DecodeI32ReinterpretF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ReinterpretF32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ReinterpretF32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_f(this, kExprI32ReinterpretF32)
    }

    #[inline]
    pub unsafe fn DecodeI32RemS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32RemSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32RemSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32RemS)
    }

    #[inline]
    pub unsafe fn DecodeI32RemU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32RemUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32RemUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32RemU)
    }

    #[inline]
    pub unsafe fn DecodeI32Rol(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32RolImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32RolImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Rol)
    }

    #[inline]
    pub unsafe fn DecodeI32Ror(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32RorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32RorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Ror)
    }

    #[inline]
    pub unsafe fn DecodeI32SConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32SConvertF32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32SConvertF32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_f(this, kExprI32SConvertF32)
    }

    #[inline]
    pub unsafe fn DecodeI32SConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32SConvertF64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32SConvertF64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_d(this, kExprI32SConvertF64)
    }

    #[inline]
    pub unsafe fn DecodeI32Shl(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ShlImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ShlImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Shl)
    }

    #[inline]
    pub unsafe fn DecodeI32ShrS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ShrSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ShrSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32ShrS)
    }

    #[inline]
    pub unsafe fn DecodeI32ShrU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ShrUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ShrUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32ShrU)
    }

    #[inline]
    pub unsafe fn DecodeI32UConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32UConvertF32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32UConvertF32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_f(this, kExprI32UConvertF32)
    }

    #[inline]
    pub unsafe fn DecodeI32UConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32UConvertF64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32UConvertF64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_d(this, kExprI32UConvertF64)
    }

    #[inline]
    pub unsafe fn DecodeI32Xor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32XorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32XorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Xor)
    }

    #[inline]
    pub unsafe fn DecodeI64And(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64AndImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64AndImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64And)
    }

    #[inline]
    pub unsafe fn DecodeI64Clz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64ClzImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64ClzImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_l(this, kExprI64Clz)
    }

    #[inline]
    pub unsafe fn DecodeI64Ctz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64CtzImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64CtzImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_l(this, kExprI64Ctz)
    }

    #[inline]
    pub unsafe fn DecodeI64DivS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64DivSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64DivSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64DivS)
    }

    #[inline]
    pub unsafe fn DecodeI64DivU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64DivUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64DivUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64DivU)
    }

    #[inline]
    pub unsafe fn DecodeI64Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64EqImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64EqImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64Eq)
    }

    #[inline]
    pub unsafe fn DecodeI64Eqz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64EqzImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64EqzImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_l(this, kExprI64Eqz)
    }

    #[inline]
    pub unsafe fn DecodeI64GeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64GeSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64GeSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64GeS)
    }

    #[inline]
    pub unsafe fn DecodeI64GeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64GeUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64GeUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64GeU)
    }

    #[inline]
    pub unsafe fn DecodeI64GtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64GtSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64GtSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64GtS)
    }

    #[inline]
    pub unsafe fn DecodeI64GtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64GtUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64GtUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64GtU)
    }

    #[inline]
    pub unsafe fn DecodeI64Ior(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64IorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64IorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Ior)
    }

    #[inline]
    pub unsafe fn DecodeI64LeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64LeSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64LeSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64LeS)
    }

    #[inline]
    pub unsafe fn DecodeI64LeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64LeUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64LeUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64LeU)
    }

    #[inline]
    pub unsafe fn DecodeI64LtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64LtSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64LtSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64LtS)
    }

    #[inline]
    pub unsafe fn DecodeI64LtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64LtUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64LtUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64LtU)
    }

    #[inline]
    pub unsafe fn DecodeI64Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64NeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64NeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ll(this, kExprI64Ne)
    }

    #[inline]
    pub unsafe fn DecodeI64Popcnt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64PopcntImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64PopcntImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_l(this, kExprI64Popcnt)
    }

    #[inline]
    pub unsafe fn DecodeI64ReinterpretF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64ReinterpretF64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64ReinterpretF64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_d(this, kExprI64ReinterpretF64)
    }

    #[inline]
    pub unsafe fn DecodeI64RemS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64RemSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64RemSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64RemS)
    }

    #[inline]
    pub unsafe fn DecodeI64RemU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64RemUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64RemUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64RemU)
    }

    #[inline]
    pub unsafe fn DecodeI64Rol(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64RolImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64RolImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Rol)
    }

    #[inline]
    pub unsafe fn DecodeI64Ror(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64RorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64RorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Ror)
    }

    #[inline]
    pub unsafe fn DecodeI64SConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64SConvertF32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64SConvertF32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_f(this, kExprI64SConvertF32)
    }

    #[inline]
    pub unsafe fn DecodeI64SConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64SConvertF64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64SConvertF64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_d(this, kExprI64SConvertF64)
    }

    #[inline]
    pub unsafe fn DecodeI64SConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64SConvertI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64SConvertI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_i(this, kExprI64SConvertI32)
    }

    #[inline]
    pub unsafe fn DecodeI64Shl(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64ShlImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64ShlImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Shl)
    }

    #[inline]
    pub unsafe fn DecodeI64ShrS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64ShrSImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64ShrSImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64ShrS)
    }

    #[inline]
    pub unsafe fn DecodeI64ShrU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64ShrUImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64ShrUImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64ShrU)
    }

    #[inline]
    pub unsafe fn DecodeI64UConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64UConvertF32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64UConvertF32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_f(this, kExprI64UConvertF32)
    }

    #[inline]
    pub unsafe fn DecodeI64UConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64UConvertF64Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64UConvertF64Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_d(this, kExprI64UConvertF64)
    }

    #[inline]
    pub unsafe fn DecodeI64UConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64UConvertI32Impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64UConvertI32Impl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_i(this, kExprI64UConvertI32)
    }

    #[inline]
    pub unsafe fn DecodeI64Xor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64XorImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64XorImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Xor)
    }

    #[inline]
    pub unsafe fn DecodeI32Add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32AddImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32AddImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Add)
    }

    #[inline]
    pub unsafe fn DecodeI32Mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32MulImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32MulImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Mul)
    }

    #[inline]
    pub unsafe fn DecodeI32Sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32SubImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32SubImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_i_ii(this, kExprI32Sub)
    }

    #[inline]
    pub unsafe fn DecodeI64Add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64AddImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64AddImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Add)
    }

    #[inline]
    pub unsafe fn DecodeI64Mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64MulImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64MulImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Mul)
    }

    #[inline]
    pub unsafe fn DecodeI64Sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64SubImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64SubImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::BuildSimpleOperator_l_ll(this, kExprI64Sub)
    }

    #[inline]
    pub unsafe fn DecodeBlock(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeBlockImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeBlockImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(BlockTypeImmediate);
        BlockTypeImmediate::ctor_FullValidationTag(
            &raw mut imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BlockTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let block = Self::PushControl(this, kControlBlock, &raw const imm);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeRethrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeRethrowImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeRethrowImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_legacy_eh()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-legacy_eh)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_legacy_eh((*this).base.detected_);
        let mut imm = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
        ) {
            return 0;
        }
        let c = Self::control_at(this, imm.depth);
        if !(!Decoder_FullValidationTag::validate
            || (ControlBase_b6fb::is_try_catchall(c) || ControlBase_b6fb::is_try_catch(c)))
        {
            Decoder::error_i8_ptr(this as *mut Decoder, c"rethrow not targeting catch or catch-all".as_ptr());
            return 0;
        }
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        Self::EndControl(this);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeThrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeThrowImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeThrowImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        // Do not update the detected feature set. This instruction is used by both
        // the legacy and new EH proposals, so there is no way to know which
        // one the module is using from this instruction alone.
        let mut imm = rt::room!(TagIndexImmediate);
        TagIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if FunctionSig::return_count((*imm.tag).sig) != 0 {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"tag signature %u has non-void return".as_ptr(),
                imm.base.index,
            );
            return 0;
        }
        let args = Self::PopArgs_FunctionSig_ptr(this, (*imm.tag).ToFunctionSig());
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        Self::EndControl(this);
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeTry(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeTryImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeTryImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_legacy_eh()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-legacy_eh)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_legacy_eh((*this).base.detected_);
        if !(!Decoder_FullValidationTag::validate
            || (!(*(*this).base.detected_).has_exnref() || (*v8_flags.p()).wasm_allow_mixed_eh_for_testing.to_bool()))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"module uses a mix of legacy and new exception handling instructions".as_ptr(),
            );
            return 0;
        }
        let mut imm = rt::room!(BlockTypeImmediate);
        BlockTypeImmediate::ctor_FullValidationTag(
            &raw mut imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BlockTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let try_block = Self::PushControl(this, kControlTry, &raw const imm);
        (*try_block).previous_catch = (*this).current_catch_;
        (*this).current_catch_ = Self::control_depth(this).wrapping_sub(1) as i32;
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeCatch(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeCatchImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeCatchImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_legacy_eh()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-legacy_eh)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_legacy_eh((*this).base.detected_);
        // We must have already seen a "try" opcode, so we don't need to check for
        // mixed legacy / new EH instructions again.
        let mut imm = rt::room!(TagIndexImmediate);
        TagIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if !(!Decoder_FullValidationTag::validate || ControlBase_b6fb::is_try(c)) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"catch does not match a try".as_ptr(),
            );
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || !ControlBase_b6fb::is_try_catchall(c)) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"catch after catch-all for try".as_ptr(),
            );
            return 0;
        }
        Self::FallThrough(this);
        (*c).kind = kControlTryCatch;
        FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, (*c).stack_depth);
        (*c).reachability = ControlBase_b6fb::innerReachability(Self::control_at(this, 1));
        (*this).current_code_reachable_and_ok_ = (!Decoder_FullValidationTag::validate
            || Decoder::ok(this as *const Decoder))
            && ControlBase_b6fb::reachable(c);
        Self::RollbackLocalsInitialization(this, c);
        let sig = (*imm.tag).sig;
        // tags can have return values, so we have to check.
        if FunctionSig::return_count(sig) != 0 {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"tag signature %u has non-void return".as_ptr(),
                imm.base.index,
            );
            return 0;
        }
        FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
            &raw mut (*this).stack_,
            FunctionSig::parameter_count(sig) as i32,
            (*this).base.zone_,
        );
        let range_1 = FunctionSig::parameters(sig);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            Self::Push(this, type_);
        }
        let values = Vector_ValueBase_FullValidationTag::new(
            FastZoneVector_ValueBase_FullValidationTag::begin(&raw const (*this).stack_)
                .offset((*c).stack_depth as isize),
            FunctionSig::parameter_count(sig),
        );
        (*this).current_catch_ = (*c).previous_catch;
        // If there is a throwing instruction in `c`, generate the header for a
        // catch block. Otherwise, the catch block is unreachable.
        if (*c).might_throw {
            if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
                && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                    || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
            {}
        } else {
            Self::SetSucceedingCodeDynamicallyUnreachable(this);
        }
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeDelegate(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeDelegateImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeDelegateImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_legacy_eh()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-legacy_eh)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_legacy_eh((*this).base.detected_);
        // We must have already seen a "try" opcode, so we don't need to check for
        // mixed legacy / new EH instructions again.
        let mut imm = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        // -1 because the current try block is not included in the count.
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
            Self::control_depth(this).wrapping_sub(1) as usize,
        ) {
            return 0;
        }
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if !(!Decoder_FullValidationTag::validate || ControlBase_b6fb::is_incomplete_try(c)) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"delegate does not match a try".as_ptr(),
            );
            return 0;
        }
        // +1 because the current try block is not included in the count.
        let mut target_depth: u32 = imm.depth.wrapping_add(1);
        while target_depth < Self::control_depth(this).wrapping_sub(1)
            && (!ControlBase_b6fb::is_try(Self::control_at(this, target_depth))
                || ControlBase_b6fb::is_try_catch(Self::control_at(this, target_depth))
                || ControlBase_b6fb::is_try_catchall(Self::control_at(this, target_depth)))
        {
            target_depth = target_depth.wrapping_add(1);
        }
        Self::FallThrough(this);
        if (*c).might_throw {
            if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
                && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                    || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
            {}
            // Delegate propagates the `might_throw` status to the delegated-to block.
            if ControlBase_b6fb::reachable(Self::control_at(this, 1))
                && target_depth != Self::control_depth(this).wrapping_sub(1)
            {
                (*Self::control_at(this, target_depth)).might_throw = true;
            }
        }
        (*this).current_catch_ = (*c).previous_catch;
        Self::EndControl(this);
        Self::PopControl(this);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeCatchAll(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeCatchAllImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeCatchAllImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_legacy_eh()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-legacy_eh)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_legacy_eh((*this).base.detected_);
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if !(!Decoder_FullValidationTag::validate || ControlBase_b6fb::is_try(c)) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"catch-all does not match a try".as_ptr(),
            );
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || !ControlBase_b6fb::is_try_catchall(c)) {
            Decoder::error_i8_ptr(this as *mut Decoder, c"catch-all already present for try".as_ptr());
            return 0;
        }
        Self::FallThrough(this);
        (*c).kind = kControlTryCatchAll;
        (*c).reachability = ControlBase_b6fb::innerReachability(Self::control_at(this, 1));
        (*this).current_code_reachable_and_ok_ = (!Decoder_FullValidationTag::validate
            || Decoder::ok(this as *const Decoder))
            && ControlBase_b6fb::reachable(c);
        Self::RollbackLocalsInitialization(this, c);
        (*this).current_catch_ = (*c).previous_catch;
        // If there is a throwing instruction in `c`, generate the header for a
        // catch block. Otherwise, the catch block is unreachable.
        if (*c).might_throw {
            if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
                && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                    || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
            {}
        } else {
            Self::SetSucceedingCodeDynamicallyUnreachable(this);
        }
        FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, (*c).stack_depth);
        1
    }

    #[inline]
    pub unsafe fn DecodeTryTable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeTryTableImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeTryTableImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_exnref((*this).base.detected_);
        if !(!Decoder_FullValidationTag::validate
            || (!(*(*this).base.detected_).has_legacy_eh()
                || (*v8_flags.p()).wasm_allow_mixed_eh_for_testing.to_bool()))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"module uses a mix of legacy and new exception handling instructions".as_ptr(),
            );
            return 0;
        }
        let mut block_imm = rt::room!(BlockTypeImmediate);
        BlockTypeImmediate::ctor_FullValidationTag(
            &raw mut block_imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BlockTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut block_imm,
        ) {
            return 0;
        }
        let try_block = Self::PushControl(this, kControlTryTable, &raw const block_imm);
        let mut try_table_imm = rt::room!(BranchTableImmediate);
        BranchTableImmediate::ctor_FullValidationTag(
            &raw mut try_table_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1).offset(block_imm.length as isize),
            Self::validate,
        );
        if try_table_imm.table_count > 0 {
            (*try_block).previous_catch = (*this).current_catch_;
            (*this).current_catch_ = Self::control_depth(this).wrapping_sub(1) as i32;
        }
        if !WasmDecoder_FullValidationTag::Validate_BranchTableImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(2),
            &raw mut try_table_imm,
        ) {
            return 0;
        }
        let mut try_table_iterator =
            TryTableIterator_FullValidationTag::new(this as *mut Decoder, &raw const try_table_imm);
        (*try_block).catch_cases = Zone::internal_AllocateVector_CatchCase_CatchCase_array_usize_126_34b3c(
            (*this).base.zone_,
            try_table_imm.table_count as usize,
        );
        let mut i: i32 = 0;
        while TryTableIterator_FullValidationTag::has_next(&raw const try_table_iterator) {
            let mut catch_case = TryTableIterator_FullValidationTag::next(&raw mut try_table_iterator);
            if !(!Decoder_FullValidationTag::validate || catch_case.kind <= kLastCatchKind) {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid catch kind in try table".as_ptr(),
                );
                return 0;
            }
            if catch_case.kind == kCatch || catch_case.kind == kCatchRef {
                if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_,
                    &raw mut catch_case.maybe_tag.tag_imm,
                ) {
                    return 0;
                }
                let sig = (*catch_case.maybe_tag.tag_imm.tag).sig;
                if FunctionSig::return_count(sig) != 0 {
                    // tags can have return values, so we have to check.
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"tag signature %u has non-void return".as_ptr(),
                        catch_case.maybe_tag.tag_imm.base.index,
                    );
                    return 0;
                }
            }
            catch_case.br_imm.depth = catch_case.br_imm.depth.wrapping_add(1);
            if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
                this as *mut WasmDecoder_FullValidationTag,
                (*this).base.base.pc_,
                &raw mut catch_case.br_imm,
                FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
            ) {
                return 0;
            }
            let stack_size = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_);
            let mut push_count: u32 = 0;
            if catch_case.kind == kCatch || catch_case.kind == kCatchRef {
                let sig = (*catch_case.maybe_tag.tag_imm.tag).sig;
                FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                    &raw mut (*this).stack_,
                    FunctionSig::parameter_count(sig) as i32,
                    (*this).base.zone_,
                );
                let range_1 = FunctionSig::parameters(sig);
                for type_ in rt::values(range_1.begin(), range_1.end()) {
                    Self::Push(this, type_);
                }
                push_count = push_count.wrapping_add(FunctionSig::parameter_count(sig) as u32);
            }
            if catch_case.kind == kCatchRef || catch_case.kind == kCatchAllRef {
                FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                    &raw mut (*this).stack_,
                    1,
                    (*this).base.zone_,
                );
                Self::Push(this, ValueType::Ref(kWasmExnRef.to_HeapType()));
                push_count = push_count.wrapping_add(1);
            }
            let target = Self::control_at(this, catch_case.br_imm.depth);
            if !(!Decoder_FullValidationTag::validate || push_count == (*ControlBase_b6fb::br_merge(target)).arity) {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"catch kind generates %d operand%s, target block expects %d".as_ptr(),
                    push_count,
                    if push_count != 1 { c"s".as_ptr() } else { rt::EMPTY.as_ptr() },
                    (*ControlBase_b6fb::br_merge(target)).arity,
                );
                return 0;
            }
            if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_0(this, target)) {
                return 0;
            }
            FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, stack_size);
            *(*try_block).catch_cases.op_index(i as usize) = catch_case;
            i = i.wrapping_add(1);
        }
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(block_imm.length)
            .wrapping_add(TryTableIterator_FullValidationTag::length(&raw const try_table_iterator)) as i32
    }

    #[inline]
    pub unsafe fn DecodeThrowRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeThrowRefImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeThrowRefImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_exnref((*this).base.detected_);
        if !(!Decoder_FullValidationTag::validate
            || (!(*(*this).base.detected_).has_legacy_eh()
                || (*v8_flags.p()).wasm_allow_mixed_eh_for_testing.to_bool()))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"module uses a mix of legacy and new exception handling instructions".as_ptr(),
            );
            return 0;
        }
        let value = Self::Pop_IndependentHeapType(this, kWasmExnRef);
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        Self::EndControl(this);
        1
    }

    #[inline]
    pub unsafe fn DecodeBrOnNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeBrOnNullImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeBrOnNullImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_typed_funcref((*this).base.detected_);
        let mut imm = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
        ) {
            return 0;
        }
        let ref_object = Self::Pop(this);
        let c = Self::control_at(this, imm.depth);
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_1(this, c)) {
            return 0;
        }
        let on_1 = ref_object.type_.base.kind();
        match on_1 {
            kBottom | kRef => {
                if on_1 == kBottom {}
                // For a non-nullable value, we won't take the branch, and can leave
                // the stack as it is.
                Self::Push_ValueBase_FullValidationTag(this, ref_object);
            }
            kRefNull => {
                let result = Self::Push(this, ValueType::Ref(ref_object.type_.heap_type()));
                // The result of br_on_null has the same value as the argument (but a
                // non-nullable type).
                if (*this).current_code_reachable_and_ok_ {
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                }
            }
            _ => {
                Self::PopTypeError(this, 0, ref_object, c"object reference".as_ptr());
                return 0;
            }
        }
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeBrOnNonNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeBrOnNonNullImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeBrOnNonNullImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_typed_funcref((*this).base.detected_);
        let mut imm = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
        ) {
            return 0;
        }
        let ref_object = Self::Pop(this);
        if !(!Decoder_FullValidationTag::validate
            || (ref_object.type_.base.is_ref() || ref_object.type_.base.is_bottom()))
        {
            Self::PopTypeError(
                this,
                0,
                ref_object,
                c"subtype of ((ref null any), (ref null extern) or (ref null func))".as_ptr(),
            );
            return 0;
        }
        let c = Self::control_at(this, imm.depth);
        if !(!Decoder_FullValidationTag::validate || (*ControlBase_b6fb::br_merge(c)).arity > 0) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"br_on_non_null must target a branch of arity at least 1".as_ptr(),
            );
            return 0;
        }
        // Typechecking the branch and creating the branch merges requires the
        // non-null value on the stack, so we push it temporarily.
        let value_on_branch = Self::Push(this, ref_object.type_.AsNonNull());
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_1(this, c)) {
            return 0;
        }
        match ref_object.type_.base.kind() {
            kBottom => {}
            kRef => {
                // For a non-nullable value, we always take the branch.
                if (*this).current_code_reachable_and_ok_ {
                    // We know that the following code is not reachable, but according
                    // to the spec it technically is. Set it to spec-only reachable.
                    Self::SetSucceedingCodeDynamicallyUnreachable(this);
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                }
            }
            kRefNull => {
                if (*this).current_code_reachable_and_ok_ {
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                }
            }
            _ => {
                Self::PopTypeError(this, 0, ref_object, c"object reference".as_ptr());
                return 0;
            }
        }
        Self::Drop__ValueBase_FullValidationTag_ref(this, value_on_branch);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeLoop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeLoopImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeLoopImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(BlockTypeImmediate);
        BlockTypeImmediate::ctor_FullValidationTag(
            &raw mut imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BlockTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let block = Self::PushControl(this, kControlLoop, &raw const imm);
        if (*this).current_code_reachable_and_ok_ {}
        // Loops have a merge point at block entry, hence push the merge values
        // (Phis in case of TurboFan) after calling the interface.
        // TODO(clemensb): Can we skip this (and the related PushMergeValues in
        // PopControl) for Liftoff?
        Self::PushMergeValues(this, block, &raw mut (*block).start_merge);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeIf(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeIfImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeIfImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(BlockTypeImmediate);
        BlockTypeImmediate::ctor_FullValidationTag(
            &raw mut imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BlockTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let cond = Self::Pop_IndependentValueType(this, kWasmI32);
        let if_block = Self::PushControl(this, kControlIf, &raw const imm);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeElse(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeElseImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeElseImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if !(!Decoder_FullValidationTag::validate || ControlBase_b6fb::is_if(c)) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"else does not match an if".as_ptr(),
            );
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || ControlBase_b6fb::is_onearmed_if(c)) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"else already present for if".as_ptr(),
            );
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckFallThru(this)) {
            return 0;
        }
        (*c).kind = kControlIfElse;
        if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
            && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
        {}
        if ControlBase_b6fb::reachable(c) {
            (*c).end_merge.reached = true;
        }
        Self::RollbackLocalsInitialization(this, c);
        Self::PushMergeValues(this, c, &raw mut (*c).start_merge);
        (*c).reachability = ControlBase_b6fb::innerReachability(Self::control_at(this, 1));
        (*this).current_code_reachable_and_ok_ = (!Decoder_FullValidationTag::validate
            || Decoder::ok(this as *const Decoder))
            && ControlBase_b6fb::reachable(c);
        1
    }

    #[inline]
    pub unsafe fn DecodeEnd(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeEndImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeEndImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if ControlBase_b6fb::is_incomplete_try(c) {
            // Catch-less try, fall through to the implicit catch-all.
            (*c).kind = kControlTryCatch;
            (*this).current_catch_ = (*c).previous_catch;
        }
        if ControlBase_b6fb::is_try_catch(c) {
            // Emulate catch-all + re-throw.
            Self::FallThrough(this);
            (*c).reachability = ControlBase_b6fb::innerReachability(Self::control_at(this, 1));
            (*this).current_code_reachable_and_ok_ = (!Decoder_FullValidationTag::validate
                || Decoder::ok(this as *const Decoder))
                && ControlBase_b6fb::reachable(c);
            // Cache `c->might_throw` so we can access it safely after `c`'s
            // destructor is called in `PopContol()`.
            let might_throw = (*c).might_throw;
            if might_throw {
                if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
                    && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                        || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
                {}
                if (*this).current_code_reachable_and_ok_ {}
            }
            Self::EndControl(this);
            Self::PopControl(this);
            // We must mark the parent catch block as `might_throw`, since this
            // conceptually rethrows. Note that we do this regardless of whether
            // the code at this point is reachable.
            if might_throw && Self::current_catch(this) != -1 {
                (*Self::control_at(this, Self::control_depth_of_current_catch(this))).might_throw = true;
            }
            return 1;
        }
        if ControlBase_b6fb::is_onearmed_if(c) {
            if !(!Decoder_FullValidationTag::validate || Self::TypeCheckOneArmedIf(this, c)) {
                return 0;
            }
        }
        if ControlBase_b6fb::is_try_table(c) {
            // "Pop" the {current_catch_} index. We did not push it if the block has
            // no handler, so also skip it here in this case.
            if (*c).catch_cases.size() > 0 {
                (*this).current_catch_ = (*c).previous_catch;
            }
            Self::FallThrough(this);
            // Temporarily set the reachability for the catch handlers, and restore
            // it before we actually exit the try block.
            let reachability_at_end = (*c).reachability;
            (*c).reachability = ControlBase_b6fb::innerReachability(Self::control_at(this, 1));
            (*this).current_code_reachable_and_ok_ = (!Decoder_FullValidationTag::validate
                || Decoder::ok(this as *const Decoder))
                && ControlBase_b6fb::reachable(c);
            let range_1: *mut base_Vector_CatchCase_d7e83 = &raw mut (*c).catch_cases;
            for catch_case in rt::each((*range_1).begin(), (*range_1).end()) {
                let stack_size = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_);
                let mut push_count: usize = 0;
                if (*catch_case).kind == kCatch || (*catch_case).kind == kCatchRef {
                    let sig = (*(*catch_case).maybe_tag.tag_imm.tag).sig;
                    FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                        &raw mut (*this).stack_,
                        FunctionSig::parameter_count(sig) as i32,
                        (*this).base.zone_,
                    );
                    let range_2 = FunctionSig::parameters(sig);
                    for type_ in rt::values(range_2.begin(), range_2.end()) {
                        Self::Push(this, type_);
                    }
                    push_count = FunctionSig::parameter_count(sig);
                }
                if (*catch_case).kind == kCatchRef || (*catch_case).kind == kCatchAllRef {
                    FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                        &raw mut (*this).stack_,
                        1,
                        (*this).base.zone_,
                    );
                    Self::Push(this, ValueType::Ref(kWasmExnRef.to_HeapType()));
                    push_count = push_count.wrapping_add(1);
                }
                let values = Vector_ValueBase_FullValidationTag::new(
                    FastZoneVector_ValueBase_FullValidationTag::begin(&raw const (*this).stack_)
                        .offset(FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_) as isize)
                        .offset((push_count as isize).wrapping_neg()),
                    push_count,
                );
                if (*c).might_throw {
                    if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
                        && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                            || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
                    {}
                    if (*this).current_code_reachable_and_ok_ {
                        let target = Self::control_at(this, (*catch_case).br_imm.depth);
                        (*ControlBase_b6fb::br_merge(target)).reached = true;
                    }
                }
                FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, stack_size);
                if (*catch_case).kind == kCatchAll || (*catch_case).kind == kCatchAllRef {
                    break;
                }
            }
            (*c).reachability = reachability_at_end;
            // If there is no catch-all case, we must mark the parent catch block as
            // `might_throw`, since this conceptually rethrows. Note that we do this
            // regardless of whether the code at this point is reachable.
            if (*c).might_throw && !Self::HasCatchAll(this, c) && Self::current_catch(this) != -1 {
                (*Self::control_at(this, Self::control_depth_of_current_catch(this))).might_throw = true;
            }
            Self::EndControl(this);
            Self::PopControl(this);
            return 1;
        }
        if FastZoneVector_dae2::size(&raw const (*this).control_) == 1 {
            // We need to call this first because the interface might set
            // {this->end_}, making the next check pass.
            Self::DoReturn_1_2(this);
            // If at the last (implicit) control, check we are at end.
            if !(!Decoder_FullValidationTag::validate || (*this).base.base.pc_.add(1) == (*this).base.base.end_) {
                WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.add(1),
                    c"trailing code after function end".as_ptr(),
                );
                return 0;
            }
            // The result of the block is the return value.
            FastZoneVector_dae2::pop(&raw mut (*this).control_, 1);
            return 1;
        }
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckFallThru(this)) {
            return 0;
        }
        Self::PopControl(this);
        1
    }

    #[inline]
    pub unsafe fn DecodeSelect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSelectImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSelectImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut parts = Self::Pop_bb03(this, kWasmBottom, kWasmBottom, kWasmI32);
        let tval: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts);
        let fval: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts);
        let cond: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts);
        let mut result_type = (*tval).type_;
        if kWasmBottom.base.op_eq(result_type) {
            result_type = (*fval).type_;
        } else {
            Self::ValidateStackValue(this, 1, *fval, result_type);
        }
        if !(!Decoder_FullValidationTag::validate || !result_type.base.is_ref()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"select without type is only valid for value type inputs".as_ptr(),
            );
            return 0;
        }
        let result = Self::Push(this, result_type);
        if (*this).current_code_reachable_and_ok_ {}
        1
    }

    #[inline]
    pub unsafe fn DecodeSelectWithType(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSelectWithTypeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSelectWithTypeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_reftypes((*this).base.detected_);
        let mut imm = rt::room!(SelectTypeImmediate);
        SelectTypeImmediate::ctor_FullValidationTag(
            &raw mut imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_SelectTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let mut parts = Self::Pop_ValueType_260e(this, imm.type_, imm.type_, kWasmI32);
        let tval: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts);
        let fval: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts);
        let cond: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts);
        let result = Self::Push(this, imm.type_);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeBr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeBrImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeBrImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
        ) {
            return 0;
        }
        let c = Self::control_at(this, imm.depth);
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_0_0(this, c)) {
            return 0;
        }
        if (*this).current_code_reachable_and_ok_ {
            (*ControlBase_b6fb::br_merge(c)).reached = true;
        }
        Self::EndControl(this);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeBrIf(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeBrIfImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeBrIfImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
        ) {
            return 0;
        }
        let cond = Self::Pop_IndependentValueType(this, kWasmI32);
        let c = Self::control_at(this, imm.depth);
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_1(this, c)) {
            return 0;
        }
        if (*this).current_code_reachable_and_ok_ {
            (*ControlBase_b6fb::br_merge(c)).reached = true;
        }
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeBrTable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeBrTableImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeBrTableImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(BranchTableImmediate);
        BranchTableImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        let mut br_table_iterator = BranchTableIterator_FullValidationTag::new(this as *mut Decoder, &raw const imm);
        let key = Self::Pop_IndependentValueType(this, kWasmI32);
        if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
            return 0;
        }
        if !WasmDecoder_FullValidationTag::Validate_BranchTableImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        // Cache the branch targets during the iteration, so that we can set
        // all branch targets as reachable after the {CALL_INTERFACE} call.
        rt::large!(br_targets, SmallZoneVector_bool_32);
        SmallZoneVector_bool_32::ctor(
            br_targets,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
            WasmDecoder_FullValidationTag::zone(this as *const WasmDecoder_FullValidationTag),
        );
        uninitialized_fill_bool_ptr_bool(
            SmallVector_bool_32_ZoneBoolAllocator::begin(br_targets as *mut SmallVector_bool_32_ZoneBoolAllocator),
            SmallVector_bool_32_ZoneBoolAllocator::end(br_targets as *mut SmallVector_bool_32_ZoneBoolAllocator),
            &false,
        );
        let mut arity: u32 = 0;
        while BranchTableIterator_FullValidationTag::has_next(&raw const br_table_iterator) {
            let index = BranchTableIterator_FullValidationTag::cur_index(&raw const br_table_iterator);
            let pos = BranchTableIterator_FullValidationTag::pc(&raw const br_table_iterator);
            let target = BranchTableIterator_FullValidationTag::next(&raw mut br_table_iterator);
            if !(!Decoder_FullValidationTag::validate || target < Self::control_depth(this)) {
                WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr_u32(
                    this as *mut WasmDecoder_FullValidationTag,
                    pos,
                    c"invalid branch depth: %u".as_ptr(),
                    target,
                );
                return 0;
            }
            // Avoid redundant branch target checks.
            if *SmallVector_bool_32_ZoneBoolAllocator::op_index(
                br_targets as *mut SmallVector_bool_32_ZoneBoolAllocator,
                target as usize,
            ) {
                continue;
            }
            *SmallVector_bool_32_ZoneBoolAllocator::op_index(
                br_targets as *mut SmallVector_bool_32_ZoneBoolAllocator,
                target as usize,
            ) = true;
            if Decoder_FullValidationTag::validate {
                if index == 0 {
                    arity = (*ControlBase_b6fb::br_merge(Self::control_at(this, target))).arity;
                } else if !(!Decoder_FullValidationTag::validate
                    || (*ControlBase_b6fb::br_merge(Self::control_at(this, target))).arity == arity)
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        pos,
                        c"br_table: label arity inconsistent with previous arity %d".as_ptr(),
                        arity,
                    );
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate
                    || Self::TypeCheckBranch_0_0(this, Self::control_at(this, target)))
                {
                    return 0;
                }
            }
        }
        // We must get the `length()` before the interface call, see method comment.
        if (*this).current_code_reachable_and_ok_ {
            let mut i: u32 = 0;
            while i < Self::control_depth(this) {
                (*ControlBase_b6fb::br_merge(Self::control_at(this, i))).reached |=
                    *SmallVector_bool_32_ZoneBoolAllocator::op_index(
                        br_targets as *mut SmallVector_bool_32_ZoneBoolAllocator,
                        i as usize,
                    );
                i = i.wrapping_add(1);
            }
        }
        Self::EndControl(this);
        1u32.wrapping_add(BranchTableIterator_FullValidationTag::length(&raw const br_table_iterator)) as i32
    }

    #[inline]
    pub unsafe fn DecodeReturn(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeReturnImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeReturnImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if Self::DoReturn_0_1(this) { 1 } else { 0 }
    }

    #[inline]
    pub unsafe fn DecodeUnreachable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeUnreachableImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeUnreachableImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if (*this).current_code_reachable_and_ok_ {}
        Self::EndControl(this);
        1
    }

    #[inline]
    pub unsafe fn DecodeI32Const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI32ConstImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI32ConstImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(ImmI32Immediate);
        ImmI32Immediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        let value = Self::Push(this, kWasmI32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeI64Const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeI64ConstImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeI64ConstImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(ImmI64Immediate);
        ImmI64Immediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        let value = Self::Push(this, kWasmI64.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeF32Const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF32ConstImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF32ConstImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let imm =
            ImmF32Immediate::new_FullValidationTag(this as *mut Decoder, (*this).base.base.pc_.add(1), Self::validate);
        let value = Self::Push(this, kWasmF32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeF64Const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeF64ConstImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeF64ConstImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let imm =
            ImmF64Immediate::new_FullValidationTag(this as *mut Decoder, (*this).base.base.pc_.add(1), Self::validate);
        let value = Self::Push(this, kWasmF64.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeRefNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeRefNullImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeRefNullImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_reftypes((*this).base.detected_);
        let mut imm = rt::room!(HeapTypeImmediate);
        HeapTypeImmediate::ctor_FullValidationTag(
            &raw mut imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || (!(*this).base.enabled_.has_stringref() || !imm.type_.base.is_string_view()))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                (*this).base.base.pc_.add(1),
                c"cannot create null string view".as_ptr(),
            );
            return 0;
        }
        let type_ = ValueType::RefNull(imm.type_);
        let value = Self::Push(this, type_);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeRefIsNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeRefIsNullImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeRefIsNullImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_reftypes((*this).base.detected_);
        let value = Self::Pop(this);
        let result = Self::Push(this, kWasmI32.to_ValueType());
        match value.type_.base.kind() {
            kRefNull => {
                if (*this).current_code_reachable_and_ok_ {}
                1
            }
            kBottom | kRef => {
                if (*this).current_code_reachable_and_ok_ {}
                if (*this).current_code_reachable_and_ok_ {}
                1
            }
            _ => {
                Self::PopTypeError(this, 0, value, c"reference type".as_ptr());
                0
            }
        }
    }

    #[inline]
    pub unsafe fn DecodeRefFunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeRefFuncImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeRefFuncImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_reftypes((*this).base.detected_);
        let mut imm = rt::room!(IndexImmediate);
        IndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            c"function index".as_ptr(),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateFunction(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let index =
            (*vector_WasmFunction::op_index_const(&raw const (*(*this).base.module_).functions, imm.index as usize))
                .sig_index;
        let type_def: *const TypeDefinition = WasmModule::type_((*this).base.module_, index);
        let mut result_type = ValueType::Ref_ModuleTypeIndex(index, (*type_def).is_shared, ref_type_kind::kFunction);
        // For regular imported functions, we must return an inexact type, because
        // importing checks subtyping, i.e. for function types f1 <: f2, it is
        // legal to provide a function with type f1 when one with type f2 is
        // expected.
        // Imports of kind "exact function" can produce exact references.
        if (*this).base.enabled_.has_custom_descriptors()
            && (imm.index >= (*(*this).base.module_).num_imported_functions
                || (*vector_WasmFunction::op_index_const(
                    &raw const (*(*this).base.module_).functions,
                    imm.index as usize,
                ))
                .exact)
        {
            result_type = result_type.AsExact(kExact);
        }
        let value = Self::Push(this, result_type);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeRefAsNonNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeRefAsNonNullImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeRefAsNonNullImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_typed_funcref((*this).base.detected_);
        let value = Self::Pop(this);
        match value.type_.base.kind() {
            kBottom | kRef => {
                // A non-nullable value can remain as-is.
                Self::Push_ValueBase_FullValidationTag(this, value);
                1
            }
            kRefNull => {
                let result = Self::Push(this, ValueType::Ref(value.type_.heap_type()));
                if (*this).current_code_reachable_and_ok_ {}
                1
            }
            _ => {
                Self::PopTypeError(this, 0, value, c"reference type".as_ptr());
                0
            }
        }
    }

    #[inline(always)]
    pub unsafe fn DecodeLocalGet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeLocalGetImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeLocalGetImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(IndexImmediate);
        IndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            c"local index".as_ptr(),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateLocal(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || Self::is_local_initialized(this, imm.index)) {
            WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                (*this).base.base.pc_,
                c"uninitialized non-defaultable local: %u".as_ptr(),
                imm.index,
            );
            return 0;
        }
        let value = Self::Push(
            this,
            WasmDecoder_FullValidationTag::local_type(this as *const WasmDecoder_FullValidationTag, imm.index),
        );
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeLocalSet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeLocalSetImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeLocalSetImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(IndexImmediate);
        IndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            c"local index".as_ptr(),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateLocal(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let value = Self::Pop_ValueType(
            this,
            WasmDecoder_FullValidationTag::local_type(this as *const WasmDecoder_FullValidationTag, imm.index),
        );
        if (*this).current_code_reachable_and_ok_ {}
        Self::set_local_initialized(this, imm.index);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeLocalTee(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeLocalTeeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeLocalTeeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(IndexImmediate);
        IndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            c"local index".as_ptr(),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateLocal(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let local_type =
            WasmDecoder_FullValidationTag::local_type(this as *const WasmDecoder_FullValidationTag, imm.index);
        let value = Self::Pop_ValueType(this, local_type);
        let result = Self::Push(this, local_type);
        if (*this).current_code_reachable_and_ok_ {}
        Self::set_local_initialized(this, imm.index);
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeDrop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeDropImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeDropImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::Pop(this);
        if (*this).current_code_reachable_and_ok_ {}
        1
    }

    #[inline]
    pub unsafe fn DecodeGlobalGet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeGlobalGetImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeGlobalGetImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(GlobalIndexImmediate);
        GlobalIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_GlobalIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let result = Self::Push(this, (*imm.global).type_);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeGlobalSet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeGlobalSetImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeGlobalSetImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(GlobalIndexImmediate);
        GlobalIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_GlobalIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || (*imm.global).mutability) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"immutable global #%u cannot be assigned".as_ptr(),
                imm.base.index,
            );
            return 0;
        }
        let value = Self::Pop_ValueType(this, (*imm.global).type_);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeTableGet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeTableGetImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeTableGetImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_reftypes((*this).base.detected_);
        let mut imm = rt::room!(TableIndexImmediate);
        TableIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TableIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let index = Self::Pop_ValueType(this, Self::TableAddressType(this, imm.table));
        let result = Self::Push(this, (*imm.table).type_);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeTableSet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeTableSetImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeTableSetImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_reftypes((*this).base.detected_);
        let mut imm = rt::room!(TableIndexImmediate);
        TableIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TableIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let table_address_type = Self::TableAddressType(this, imm.table);
        let mut parts = Self::Pop_ValueType_ValueType(this, table_address_type, (*imm.table).type_);
        let index: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let value: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeLoadMem_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeLoadMemImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeLoadMemImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::DecodeLoadMem(this, GetLoadType(opcode), 1)
    }

    #[inline]
    pub unsafe fn DecodeStoreMem_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeStoreMemImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeStoreMemImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        Self::DecodeStoreMem(this, GetStoreType(opcode), 1)
    }

    #[inline]
    pub unsafe fn DecodeMemoryGrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeMemoryGrowImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeMemoryGrowImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(MemoryIndexImmediate);
        MemoryIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let mem_type = Self::MemoryAddressType(this, imm.memory);
        let value = Self::Pop_ValueType(this, mem_type);
        let result = Self::Push(this, mem_type);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeMemorySize(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeMemorySizeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeMemorySizeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(MemoryIndexImmediate);
        MemoryIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let result_type = Self::MemoryAddressType(this, imm.memory);
        let result = Self::Push(this, result_type);
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeCallFunction(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeCallFunctionImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeCallFunctionImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(CallFunctionImmediate);
        CallFunctionImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_CallFunctionImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let args = Self::PopArgs_FunctionSig_ptr(this, imm.sig);
        let returns = Self::PushReturns(this, imm.sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeCallIndirect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeCallIndirectImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeCallIndirectImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut imm = rt::room!(CallIndirectImmediate);
        CallIndirectImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_CallIndirectImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let index = Self::Pop_ValueType(this, Self::TableAddressType(this, imm.table_imm.table));
        let args = Self::PopArgs_FunctionSig_ptr(this, imm.sig);
        let returns = Self::PushReturns(this, imm.sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        if !(*WasmModule::type_((*this).base.module_, imm.sig_imm.base.index)).is_final {
            // In this case we emit an rtt.canon as part of the indirect call.
            WasmDetectedFeatures::add_gc((*this).base.detected_);
        }
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeReturnCall(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeReturnCallImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeReturnCallImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_return_call((*this).base.detected_);
        let mut imm = rt::room!(CallFunctionImmediate);
        CallFunctionImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_CallFunctionImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || WasmDecoder_FullValidationTag::CanReturnCall(this as *mut WasmDecoder_FullValidationTag, imm.sig))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                this as *mut WasmDecoder_FullValidationTag,
                c"%s: %s".as_ptr(),
                WasmOpcodes::OpcodeName(kExprReturnCall),
                c"tail call type error".as_ptr(),
            );
            return 0;
        }
        let args = Self::PopArgs_FunctionSig_ptr(this, imm.sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::EndControl(this);
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeReturnCallIndirect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeReturnCallIndirectImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeReturnCallIndirectImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_return_call((*this).base.detected_);
        let mut imm = rt::room!(CallIndirectImmediate);
        CallIndirectImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_CallIndirectImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || WasmDecoder_FullValidationTag::CanReturnCall(this as *mut WasmDecoder_FullValidationTag, imm.sig))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                this as *mut WasmDecoder_FullValidationTag,
                c"%s: %s".as_ptr(),
                WasmOpcodes::OpcodeName(kExprReturnCallIndirect),
                c"tail call return types mismatch".as_ptr(),
            );
            return 0;
        }
        let index = Self::Pop_ValueType(this, Self::TableAddressType(this, imm.table_imm.table));
        let args = Self::PopArgs_FunctionSig_ptr(this, imm.sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::EndControl(this);
        if !(*WasmModule::type_((*this).base.module_, imm.sig_imm.base.index)).is_final {
            // In this case we emit an rtt.canon as part of the indirect call.
            WasmDetectedFeatures::add_gc((*this).base.detected_);
        }
        1u32.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeCallRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeCallRefImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeCallRefImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_typed_funcref((*this).base.detected_);
        let mut imm = rt::room!(SigIndexImmediate);
        SigIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_SigIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let func_ref = Self::Pop_ValueType(this, ValueType::RefNull(SigIndexImmediate::heap_type(&raw const imm)));
        let args = Self::PopArgs_FunctionSig_ptr(this, imm.sig);
        let returns = Self::PushReturns(this, imm.sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeReturnCallRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeReturnCallRefImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeReturnCallRefImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_typed_funcref((*this).base.detected_);
        WasmDetectedFeatures::add_return_call((*this).base.detected_);
        let mut imm = rt::room!(SigIndexImmediate);
        SigIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_SigIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || WasmDecoder_FullValidationTag::CanReturnCall(this as *mut WasmDecoder_FullValidationTag, imm.sig))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                this as *mut WasmDecoder_FullValidationTag,
                c"%s: %s".as_ptr(),
                WasmOpcodes::OpcodeName(kExprReturnCallRef),
                c"tail call return types mismatch".as_ptr(),
            );
            return 0;
        }
        let func_ref = Self::Pop_ValueType(this, ValueType::RefNull(SigIndexImmediate::heap_type(&raw const imm)));
        let args = Self::PopArgs_FunctionSig_ptr(this, imm.sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::EndControl(this);
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeRefEq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeRefEqImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeRefEqImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_gc((*this).base.detected_);
        let rhs = Self::Pop(this);
        let lhs = Self::Pop(this);
        if !(!Decoder_FullValidationTag::validate
            || (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                lhs.type_.AsNonShared(),
                kWasmEqRef.base.to_ValueType(),
                (*this).base.module_,
            ) || ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))))
        {
            {
                rt::temp!(t_1, string);
                WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_1859(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_,
                    c"ref.eq[0] expected either eqref or (ref null shared eq), found %s of type %s".as_ptr(),
                    Self::SafeOpcodeNameAt(this, lhs.base.pc()),
                    string::c_str({
                        ValueTypeBase::name(t_1.p(), &raw const lhs.type_.base);
                        t_1.live()
                    }),
                );
            }
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                rhs.type_.AsNonShared(),
                kWasmEqRef.base.to_ValueType(),
                (*this).base.module_,
            ) || ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))))
        {
            {
                rt::temp!(t_2, string);
                WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_1859(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_,
                    c"ref.eq[1] expected either eqref or (ref null shared eq), found %s of type %s".as_ptr(),
                    Self::SafeOpcodeNameAt(this, rhs.base.pc()),
                    string::c_str({
                        ValueTypeBase::name(t_2.p(), &raw const rhs.type_.base);
                        t_2.live()
                    }),
                );
            }
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || (op_eq_SharedFlag_ref(lhs.type_.base.is_shared(), rhs.type_.base.is_shared())
                || ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                (*this).base.base.pc_,
                c"ref.eq: sharedness of both operands must match".as_ptr(),
            );
            return 0;
        }
        let result = Self::Push(this, kWasmI32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        1
    }

    #[inline]
    pub unsafe fn IsSubtypeVec(
        this: *mut Self,
        subtypes: Vector_const_ValueType,
        supertypes: Vector_const_ValueType,
    ) -> bool {
        if subtypes.size() != supertypes.size() {
            return false;
        }
        let mut super_it: *const ValueType = supertypes.begin();
        for subtype in rt::values(subtypes.begin(), subtypes.end()) {
            let is_1 = !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(subtype, *super_it, (*this).base.module_);
            super_it = super_it.add(1);
            if is_1 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn IsEquivalentTypeVec(
        this: *mut Self,
        left: Vector_const_ValueType,
        right: Vector_const_ValueType,
    ) -> bool {
        if left.size() != right.size() {
            return false;
        }
        let mut right_it: *const ValueType = right.begin();
        for left_el in rt::values(left.begin(), left.end()) {
            let is_1 = !EquivalentTypes(left_el, *right_it, (*this).base.module_);
            right_it = right_it.add(1);
            if is_1 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn DecodeContNew(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeContNewImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeContNewImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut imm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        // Pop a function type.
        let func_ref = Self::Pop_ValueType(
            this,
            ValueType::RefNull_ModuleTypeIndex(
                (*imm.cont_type).contfun_typeindex(),
                imm.shared,
                ref_type_kind::kFunction,
            ),
        );
        // Push a continuation type.
        let value = Self::Push(
            this,
            ValueType::Ref(ContIndexImmediate::heap_type(&raw const imm))
                .AsExactIfEnabled((*this).base.enabled_, kExact),
        );
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeContBind(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeContBindImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeContBindImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut orig_cont_imm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut orig_cont_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut orig_cont_imm,
        ) {
            return 0;
        }
        let mut new_cont_imm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut new_cont_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(orig_cont_imm.base.length as isize).add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut new_cont_imm,
        ) {
            return 0;
        }
        let orig_cont_sig = WasmModule::signature((*this).base.module_, (*orig_cont_imm.cont_type).contfun_typeindex());
        let new_cont_sig = WasmModule::signature((*this).base.module_, (*new_cont_imm.cont_type).contfun_typeindex());
        if !(!Decoder_FullValidationTag::validate
            || Self::IsSubtypeVec(this, FunctionSig::returns(orig_cont_sig), FunctionSig::returns(new_cont_sig)))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"expecting returns of %d to match returns of %d".as_ptr(),
                orig_cont_imm.base.index.base.index,
                new_cont_imm.base.index.base.index,
            );
            return 0;
        }
        let delta: i32 = (FunctionSig::parameters(orig_cont_sig).size() as i32)
            .wrapping_sub(FunctionSig::parameters(new_cont_sig).size() as i32);
        if !(!Decoder_FullValidationTag::validate || delta >= 0) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"source cont type %d has fewer parameters than target %d".as_ptr(),
                orig_cont_imm.base.index.base.index,
                new_cont_imm.base.index.base.index,
            );
            return 0;
        }
        let sig_parameters = FunctionSig::parameters(orig_cont_sig);
        let new_sig_parameters = FunctionSig::parameters(new_cont_sig);
        if !(!Decoder_FullValidationTag::validate
            || Self::IsSubtypeVec(this, new_sig_parameters, sig_parameters.op_add(delta as usize)))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"parameters of new continuation %d should be subtypes of parameters of input continuation %d".as_ptr(),
                new_cont_imm.base.index.base.index,
                orig_cont_imm.base.index.base.index,
            );
        }
        let orig_cont =
            Self::Pop_ValueType(this, ValueType::RefNull(ContIndexImmediate::heap_type(&raw const orig_cont_imm)));
        let args = Self::PopSomeArgs(this, orig_cont_sig, delta);
        let new_cont = Self::Push(
            this,
            ValueType::Ref(ContIndexImmediate::heap_type(&raw const new_cont_imm))
                .AsExactIfEnabled((*this).base.enabled_, kExact),
        );
        if (*this).current_code_reachable_and_ok_ {}
        1u32.wrapping_add(orig_cont_imm.base.length).wrapping_add(new_cont_imm.base.length) as i32
    }

    #[inline(always)]
    pub unsafe fn DecodeEffectHandlerTable(
        this: *mut Self,
        cont_imm: ContIndexImmediate,
        handler_table_imm: *mut EffectHandlerTableImmediate,
        handlers: *mut Vector_HandlerCase,
    ) -> i32 {
        let mut handler_iterator =
            EffectHandlerTableIterator_FullValidationTag::new(this as *mut Decoder, handler_table_imm);
        let mut i: i32 = 0;
        while EffectHandlerTableIterator_FullValidationTag::has_next(&raw const handler_iterator) {
            let mut handler = EffectHandlerTableIterator_FullValidationTag::next(&raw mut handler_iterator);
            if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
                this as *mut WasmDecoder_FullValidationTag,
                (*this).base.base.pc_,
                &raw mut handler.tag,
            ) {
                return -1;
            }
            *(*handlers).op_index(i as usize) = handler;
            let stack_size = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_);
            let mut push_count: u32 = 0;
            if handler.kind == kOnSuspend {
                let tag_sig = (*handler.tag.tag).sig;
                FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                    &raw mut (*this).stack_,
                    FunctionSig::parameter_count(tag_sig).wrapping_add(1) as i32,
                    (*this).base.zone_,
                );
                if !(!Decoder_FullValidationTag::validate
                    || WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
                        this as *mut WasmDecoder_FullValidationTag,
                        (*this).base.base.pc_,
                        &raw mut handler.maybe_depth.br,
                        Self::control_depth(this) as usize,
                    ))
                {
                    return -1;
                }
                let target = Self::control_at(this, handler.maybe_depth.br.depth);
                let merge_arity = (*ControlBase_b6fb::br_merge(target)).arity as i32;
                let range_1 = FunctionSig::parameters(tag_sig);
                for type_ in rt::values(range_1.begin(), range_1.end()) {
                    Self::Push(this, type_);
                }
                push_count = push_count.wrapping_add(FunctionSig::parameter_count(tag_sig) as u32);
                // The target block's last return type must be a continuation type
                // index.
                if !(!Decoder_FullValidationTag::validate || merge_arity > 0) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(this as *mut WasmDecoder_FullValidationTag, c"expected (ref null? cont) as last return type of target block for handler %u, no return type found".as_ptr(), EffectHandlerTableIterator_FullValidationTag::cur_index(&raw const handler_iterator).wrapping_sub(1));
                    return -1;
                }
                let val: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(
                    ControlBase_b6fb::br_merge(target),
                    (*ControlBase_b6fb::br_merge(target)).arity.wrapping_sub(1),
                );
                let type_ = (*val).type_;
                if !(!Decoder_FullValidationTag::validate
                    || (type_.base.has_index() && WasmModule::has_cont_type((*this).base.module_, type_.ref_index())))
                {
                    {
                        rt::temp!(t_1, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_const_i8_ptr(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"expected (ref null? cont) as last return type of target block for handler %u, got %s"
                                .as_ptr(),
                            EffectHandlerTableIterator_FullValidationTag::cur_index(&raw const handler_iterator)
                                .wrapping_sub(1),
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*val).type_.base);
                                t_1.live()
                            }),
                        );
                    }
                    return -1;
                }
                let old_cont_returns = FunctionSig::returns(WasmModule::signature(
                    (*this).base.module_,
                    (*cont_imm.cont_type).contfun_typeindex(),
                ));
                let cont_type = WasmModule::cont_type((*this).base.module_, type_.ref_index());
                let sig_index: ModuleTypeIndex = (*cont_type).contfun_typeindex();
                let cont_sig = WasmModule::signature((*this).base.module_, sig_index);
                // The function type [t2*] -> [t*] must be a subtype of the continuation
                // type, where t2* is the return type of the tag, and t* is the return
                // type of the resumed continuation.
                // This is contravariant in the parameters, so the continuation params
                // should be a subtype of the tag returns t2*.
                if !(!Decoder_FullValidationTag::validate
                    || Self::IsSubtypeVec(this, FunctionSig::parameters(cont_sig), FunctionSig::returns(tag_sig)))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Type mismatch between cont parameters and tag returns for handler %u".as_ptr(),
                        EffectHandlerTableIterator_FullValidationTag::cur_index(&raw const handler_iterator)
                            .wrapping_sub(1),
                    );
                    return -1;
                }
                // And the old returns should be a subtype of the new ones.
                if !(!Decoder_FullValidationTag::validate
                    || Self::IsSubtypeVec(this, old_cont_returns, FunctionSig::returns(cont_sig)))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Type mismatch between old and new cont returns for handler %u".as_ptr(),
                        EffectHandlerTableIterator_FullValidationTag::cur_index(&raw const handler_iterator)
                            .wrapping_sub(1),
                    );
                    return -1;
                }
                Self::Push(this, type_);
                push_count = push_count.wrapping_add(1);
                // Finally, type check the branch itself.
                if !(!Decoder_FullValidationTag::validate || push_count == (*ControlBase_b6fb::br_merge(target)).arity)
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"handler generates %d operand%s, target block returns %d".as_ptr(),
                        push_count,
                        if push_count != 1 { c"s".as_ptr() } else { rt::EMPTY.as_ptr() },
                        (*ControlBase_b6fb::br_merge(target)).arity,
                    );
                    return -1;
                }
                if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_0(this, target)) {
                    return -1;
                }
                FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, stack_size);
            } else if handler.kind == kSwitch {
                let tag_sig = (*handler.tag.tag).sig;
                let old_cont_returns = FunctionSig::returns(WasmModule::signature(
                    (*this).base.module_,
                    (*cont_imm.cont_type).contfun_typeindex(),
                ));
                if !(!Decoder_FullValidationTag::validate
                    || Self::IsEquivalentTypeVec(this, FunctionSig::returns(tag_sig), old_cont_returns))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Type mismatch between tag returns and cont returns for switch handler %u".as_ptr(),
                        EffectHandlerTableIterator_FullValidationTag::cur_index(&raw const handler_iterator)
                            .wrapping_sub(1),
                    );
                    return -1;
                }
                if !(!Decoder_FullValidationTag::validate || FunctionSig::parameter_count(tag_sig) == 0) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_usize(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"switch tag %d has %d parameters but should have no parameters".as_ptr(),
                        handler.tag.base.index,
                        FunctionSig::parameter_count(tag_sig),
                    );
                    return 0;
                }
            } else {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_SwitchKind(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid handler kind %d".as_ptr(),
                    handler.kind,
                );
                return -1;
            }
            i = i.wrapping_add(1);
        }
        EffectHandlerTableIterator_FullValidationTag::length(&raw const handler_iterator) as i32
    }

    #[inline]
    pub unsafe fn HandleEffects(this: *mut Self, handlers: Vector_HandlerCase) {
        if (*this).current_code_reachable_and_ok_ {}
        let mut i: i32 = 0;
        while i < handlers.length() {
            if (*handlers.op_index(i as usize)).kind == kOnSuspend {
                let target = Self::control_at(this, (*handlers.op_index(i as usize)).maybe_depth.br.depth);
                let val: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(
                    ControlBase_b6fb::br_merge(target),
                    (*ControlBase_b6fb::br_merge(target)).arity.wrapping_sub(1),
                );
                let type_ = (*val).type_;
                let push_count: i32 = (FunctionSig::parameter_count((*(*handlers.op_index(i as usize)).tag.tag).sig)
                    as i32)
                    .wrapping_add(1);
                FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                    &raw mut (*this).stack_,
                    push_count,
                    (*this).base.zone_,
                );
                let tag_params = Self::PushValueTypes(
                    this,
                    FunctionSig::parameters((*(*handlers.op_index(i as usize)).tag.tag).sig),
                );
                let suspend_cont = Self::Push(this, type_);
                let handler: *const HandlerCase = handlers.op_index(i as usize);
                if (*this).current_code_reachable_and_ok_ {}
                Self::Drop_(this, push_count);
                (*ControlBase_b6fb::br_merge(target)).reached = true;
            }
            i = i.wrapping_add(1);
        }
        if (*this).current_code_reachable_and_ok_ {}
    }

    #[inline]
    pub unsafe fn DecodeResume(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeResumeImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeResumeImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut imm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let cont_ref = Self::Pop_ValueType(this, ValueType::RefNull(ContIndexImmediate::heap_type(&raw const imm)));
        let mut handler_table_imm = rt::room!(EffectHandlerTableImmediate);
        EffectHandlerTableImmediate::ctor_FullValidationTag(
            &raw mut handler_table_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1).offset(imm.base.length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_EffectHandlerTableImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(imm.base.length as isize).add(1),
            &raw mut handler_table_imm,
        ) {
            return 0;
        }
        let mut handlers = Zone::AllocateVector_HandlerCase_HandlerCase_array(
            (*this).base.zone_,
            handler_table_imm.base.table_count as usize,
        );
        let table_length = Self::DecodeEffectHandlerTable(this, imm, &raw mut handler_table_imm, &raw mut handlers);
        if table_length < 0 {
            return 0;
        }
        // Continuations are function-like values; check the args and returns.
        let contFunSig = WasmModule::signature((*this).base.module_, (*imm.cont_type).contfun_typeindex());
        let args = Self::PopArgs_FunctionSig_ptr(this, contFunSig);
        let returns = Self::PushReturns(this, contFunSig);
        if (*this).current_code_reachable_and_ok_ {}
        if (*this).current_code_reachable_and_ok_ {
            Self::MarkMightThrow(this);
            Self::HandleEffects(this, handlers);
        }
        1u32.wrapping_add(imm.base.length).wrapping_add(table_length as u32) as i32
    }

    #[inline]
    pub unsafe fn DecodeResumeThrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeResumeThrowImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeResumeThrowImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut cont_imm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut cont_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut cont_imm,
        ) {
            return 0;
        }
        let cont = Self::Pop_ValueType(this, ValueType::RefNull(ContIndexImmediate::heap_type(&raw const cont_imm)));
        let mut exc_imm = rt::room!(TagIndexImmediate);
        TagIndexImmediate::ctor_FullValidationTag(
            &raw mut exc_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(cont_imm.base.length as isize).add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(cont_imm.base.length as isize).add(1),
            &raw mut exc_imm,
        ) {
            return 0;
        }
        if FunctionSig::return_count((*exc_imm.tag).sig) != 0 {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"tag signature %u has non-void return".as_ptr(),
                exc_imm.base.index,
            );
            return 0;
        }
        let args = Self::PopArgs_FunctionSig_ptr(this, (*exc_imm.tag).ToFunctionSig());
        let mut handler_table_imm = rt::room!(EffectHandlerTableImmediate);
        EffectHandlerTableImmediate::ctor_FullValidationTag(
            &raw mut handler_table_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(cont_imm.base.length as isize).offset(exc_imm.base.length as isize).add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_EffectHandlerTableImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(cont_imm.base.length as isize).offset(exc_imm.base.length as isize).add(1),
            &raw mut handler_table_imm,
        ) {
            return 0;
        }
        let mut handlers = Zone::AllocateVector_HandlerCase_HandlerCase_array(
            (*this).base.zone_,
            handler_table_imm.base.table_count as usize,
        );
        let table_length =
            Self::DecodeEffectHandlerTable(this, cont_imm, &raw mut handler_table_imm, &raw mut handlers);
        if table_length < 0 {
            return 0;
        }
        // The continuation might return, check the return type.
        let contFunSig = WasmModule::signature((*this).base.module_, (*cont_imm.cont_type).contfun_typeindex());
        let returns = Self::PushReturns(this, contFunSig);
        if (*this).current_code_reachable_and_ok_ {}
        if (*this).current_code_reachable_and_ok_ {
            Self::MarkMightThrow(this);
            Self::HandleEffects(this, handlers);
        }
        1u32.wrapping_add(exc_imm.base.length).wrapping_add(cont_imm.base.length).wrapping_add(table_length as u32)
            as i32
    }

    #[inline]
    pub unsafe fn DecodeResumeThrowRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeResumeThrowRefImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeResumeThrowRefImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut cont_imm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut cont_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut cont_imm,
        ) {
            return 0;
        }
        let cont = Self::Pop_ValueType(this, ValueType::RefNull(ContIndexImmediate::heap_type(&raw const cont_imm)));
        let exn = Self::Pop_IndependentHeapType(this, kWasmExnRef);
        let mut handler_table_imm = rt::room!(EffectHandlerTableImmediate);
        EffectHandlerTableImmediate::ctor_FullValidationTag(
            &raw mut handler_table_imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(cont_imm.base.length as isize).add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_EffectHandlerTableImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(cont_imm.base.length as isize).add(1),
            &raw mut handler_table_imm,
        ) {
            return 0;
        }
        let mut handlers = Zone::AllocateVector_HandlerCase_HandlerCase_array(
            (*this).base.zone_,
            handler_table_imm.base.table_count as usize,
        );
        let table_length =
            Self::DecodeEffectHandlerTable(this, cont_imm, &raw mut handler_table_imm, &raw mut handlers);
        if table_length < 0 {
            return 0;
        }
        let contFunSig = WasmModule::signature((*this).base.module_, (*cont_imm.cont_type).contfun_typeindex());
        let returns = Self::PushReturns(this, contFunSig);
        if (*this).current_code_reachable_and_ok_ {}
        if (*this).current_code_reachable_and_ok_ {
            Self::MarkMightThrow(this);
            Self::HandleEffects(this, handlers);
        }
        1u32.wrapping_add(cont_imm.base.length).wrapping_add(table_length as u32) as i32
    }

    #[inline]
    pub unsafe fn DecodeSuspend(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSuspendImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSuspendImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut imm = rt::room!(TagIndexImmediate);
        TagIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut imm,
        ) {
            return 0;
        }
        let sig: *const FunctionSig = (*imm.tag).ToFunctionSig();
        let args = Self::PopArgs_FunctionSig_ptr(this, sig);
        let returns = Self::PushReturns(this, sig);
        if (*this).current_code_reachable_and_ok_ {}
        Self::MarkMightThrow(this);
        1u32.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeSwitch(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSwitchImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSwitchImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wasmfx()) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"Invalid opcode 0x%02x (enable with --wasm-wasmfx)".as_ptr(),
                opcode,
            );
            return 0;
        }
        WasmDetectedFeatures::add_wasmfx((*this).base.detected_);
        let mut contimm = rt::room!(ContIndexImmediate);
        ContIndexImmediate::ctor_FullValidationTag(
            &raw mut contimm,
            this as *mut Decoder,
            (*this).base.base.pc_.add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::ValidateCont(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.add(1),
            &raw mut contimm,
        ) {
            return 0;
        }
        let mut tagimm = rt::room!(TagIndexImmediate);
        TagIndexImmediate::ctor_FullValidationTag(
            &raw mut tagimm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(contimm.base.length as isize).add(1),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_TagIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(contimm.base.length as isize).add(1),
            &raw mut tagimm,
        ) {
            return 0;
        }
        let tag_sig: *const FunctionSig = (*tagimm.tag).ToFunctionSig();
        let cont_sig = WasmModule::signature((*this).base.module_, (*contimm.cont_type).contfun_typeindex());
        if !(!Decoder_FullValidationTag::validate
            || Self::IsSubtypeVec(this, FunctionSig::returns(cont_sig), FunctionSig::returns(tag_sig)))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"return(s) from continuation %d do not match tag %d".as_ptr(),
                contimm.base.index.base.index,
                tagimm.base.index,
            );
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate || FunctionSig::parameter_count(tag_sig) == 0) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_usize(
                this as *mut WasmDecoder_FullValidationTag,
                c"switch tag %d has %d parameters but should have no parameters".as_ptr(),
                tagimm.base.index,
                FunctionSig::parameter_count(tag_sig),
            );
            return 0;
        }
        let cont_args = FunctionSig::parameters(cont_sig);
        if !(!Decoder_FullValidationTag::validate
            || (cont_args.size() >= 1
                && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    *cont_args.back(),
                    kWasmContRef.base.to_ValueType(),
                    (*this).base.module_,
                )))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"expecting a (ref null? cont) as last parameter of type %d".as_ptr(),
                contimm.base.index.base.index,
            );
            return 0;
        }
        let return_type = *cont_args.back();
        if !(!Decoder_FullValidationTag::validate
            || (return_type.base.has_index()
                && WasmModule::has_cont_type((*this).base.module_, return_type.ref_index())))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"expecting a defined cont type as last parameter of type %d".as_ptr(),
                contimm.base.index.base.index,
            );
            return 0;
        }
        let return_cont = WasmModule::cont_type((*this).base.module_, return_type.ref_index());
        let return_sig = WasmModule::signature((*this).base.module_, (*return_cont).contfun_typeindex());
        if !(!Decoder_FullValidationTag::validate
            || Self::IsSubtypeVec(this, FunctionSig::returns(tag_sig), FunctionSig::returns(return_sig)))
        {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                this as *mut WasmDecoder_FullValidationTag,
                c"tag %d's return types should be a subtype of return continuation %d's return types".as_ptr(),
                tagimm.base.index,
                return_type.ref_index().base.index,
            );
            return 0;
        }
        let cont_ref = Self::Pop_ValueType(this, ValueType::RefNull(ContIndexImmediate::heap_type(&raw const contimm)));
        let args = Self::PopSomeArgs(this, cont_sig, (cont_args.size() as i32).wrapping_sub(1));
        let returns = Self::PushParameters(this, return_sig);
        if (*this).current_code_reachable_and_ok_ {}
        if (*this).current_code_reachable_and_ok_ {
            Self::MarkMightThrow(this);
        }
        1u32.wrapping_add(contimm.base.length).wrapping_add(tagimm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeNumeric(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeNumericImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeNumericImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut parts = Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"numeric index".as_ptr(),
        );
        let full_opcode: *mut WasmOpcode = get_0_WasmOpcode_u32(&raw mut parts);
        let opcode_length: *mut u32 = get_1_WasmOpcode_u32(&raw mut parts);
        Self::DecodeNumericOpcode(this, *full_opcode, *opcode_length) as i32
    }

    #[inline]
    pub unsafe fn DecodeSimd(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSimdImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSimdImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_simd((*this).base.detected_);
        if !CheckHardwareSupportsSimd() {
            if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
                FatalNoSecurityImpact(c"Aborting on missing Wasm SIMD support".as_ptr(), rt::va!());
            }
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"Wasm SIMD unsupported".as_ptr(),
            );
            return 0;
        }
        let mut parts = Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"prefixed opcode".as_ptr(),
        );
        let full_opcode: *mut WasmOpcode = get_0_WasmOpcode_u32(&raw mut parts);
        let opcode_length: *mut u32 = get_1_WasmOpcode_u32(&raw mut parts);
        if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
            return 0;
        }
        if WasmOpcodes::IsFP16SimdOpcode(*full_opcode) {
            WasmDetectedFeatures::add_fp16((*this).base.detected_);
        } else if WasmOpcodes::IsRelaxedSimdOpcode(*full_opcode) {
            WasmDetectedFeatures::add_relaxed_simd((*this).base.detected_);
        }
        Self::DecodeSimdOpcode(this, *full_opcode, *opcode_length) as i32
    }

    #[inline]
    pub unsafe fn DecodeAtomic(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeAtomicImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeAtomicImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut parts = Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"atomic index".as_ptr(),
        );
        let full_opcode: *mut WasmOpcode = get_0_WasmOpcode_u32(&raw mut parts);
        let opcode_length: *mut u32 = get_1_WasmOpcode_u32(&raw mut parts);
        Self::DecodeAtomicOpcode(this, *full_opcode, *opcode_length) as i32
    }

    #[inline]
    pub unsafe fn DecodeGC(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeGCImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeGCImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut parts = Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"gc index".as_ptr(),
        );
        let full_opcode: *mut WasmOpcode = get_0_WasmOpcode_u32(&raw mut parts);
        let opcode_length: *mut u32 = get_1_WasmOpcode_u32(&raw mut parts);
        // If we are validating we could have read an illegal opcode. Handle that
        // separately.
        if !(!Decoder_FullValidationTag::validate || *full_opcode as i32 != 0) {
            0
        } else if *full_opcode as i32 >= kExprStringNewUtf8 as i32 {
            if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_stringref()) {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"Invalid opcode 0x%02x (enable with --wasm-stringref)".as_ptr(),
                    opcode,
                );
                return 0;
            }
            WasmDetectedFeatures::add_stringref((*this).base.detected_);
            Self::DecodeStringRefOpcode(this, *full_opcode, *opcode_length)
        } else {
            WasmDetectedFeatures::add_gc((*this).base.detected_);
            Self::DecodeGCOpcode(this, *full_opcode, *opcode_length)
        }
    }

    #[inline]
    pub unsafe fn DecodeSignExtension_i_i(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSignExtension_i_iImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSignExtension_i_iImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_sign_extension_ops((*this).base.detected_);
        Self::BuildSimpleOperator_i_i(this, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSignExtension_l_l(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoder_c1a8_TraceLine::new(decoder);
        Self::DecodeSignExtension_l_lImpl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeSignExtension_l_lImpl(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_c1a8_TraceLine,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_sign_extension_ops((*this).base.detected_);
        Self::BuildSimpleOperator_l_l(this, opcode)
    }

    #[inline]
    pub unsafe fn UnknownOpcodeError(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
            decoder as *mut WasmDecoder_FullValidationTag,
            c"Invalid opcode 0x%x".as_ptr(),
            opcode,
        );
        0
    }

    #[inline]
    pub unsafe fn GetOpcodeHandler(this: *mut Self, opcode: u8) -> Option<unsafe fn(*mut Self, WasmOpcode) -> i32> {
        *array_fn_256::op_index(WasmFullDecoder_c1a8_GetOpcodeHandler_kOpcodeHandlers.p(), opcode as usize)
    }
}

pub static WasmFullDecoder_c1a8_GetOpcodeHandler_kOpcodeHandlers: rt::Const<array_fn_256> =
    rt::Const::new(array_fn_256 {
        __elems_: [
            Some(WasmFullDecoder_c1a8::DecodeUnreachable),
            Some(WasmFullDecoder_c1a8::DecodeNop),
            Some(WasmFullDecoder_c1a8::DecodeBlock),
            Some(WasmFullDecoder_c1a8::DecodeLoop),
            Some(WasmFullDecoder_c1a8::DecodeIf),
            Some(WasmFullDecoder_c1a8::DecodeElse),
            Some(WasmFullDecoder_c1a8::DecodeTry),
            Some(WasmFullDecoder_c1a8::DecodeCatch),
            Some(WasmFullDecoder_c1a8::DecodeThrow),
            Some(WasmFullDecoder_c1a8::DecodeRethrow),
            Some(WasmFullDecoder_c1a8::DecodeThrowRef),
            Some(WasmFullDecoder_c1a8::DecodeEnd),
            Some(WasmFullDecoder_c1a8::DecodeBr),
            Some(WasmFullDecoder_c1a8::DecodeBrIf),
            Some(WasmFullDecoder_c1a8::DecodeBrTable),
            Some(WasmFullDecoder_c1a8::DecodeReturn),
            Some(WasmFullDecoder_c1a8::DecodeCallFunction),
            Some(WasmFullDecoder_c1a8::DecodeCallIndirect),
            Some(WasmFullDecoder_c1a8::DecodeReturnCall),
            Some(WasmFullDecoder_c1a8::DecodeReturnCallIndirect),
            Some(WasmFullDecoder_c1a8::DecodeCallRef),
            Some(WasmFullDecoder_c1a8::DecodeReturnCallRef),
            Some(WasmFullDecoder_c1a8::DecodeNopForTestingUnsupportedInLiftoff),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::DecodeDelegate),
            Some(WasmFullDecoder_c1a8::DecodeCatchAll),
            Some(WasmFullDecoder_c1a8::DecodeDrop),
            Some(WasmFullDecoder_c1a8::DecodeSelect),
            Some(WasmFullDecoder_c1a8::DecodeSelectWithType),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::DecodeTryTable),
            Some(WasmFullDecoder_c1a8::DecodeLocalGet),
            Some(WasmFullDecoder_c1a8::DecodeLocalSet),
            Some(WasmFullDecoder_c1a8::DecodeLocalTee),
            Some(WasmFullDecoder_c1a8::DecodeGlobalGet),
            Some(WasmFullDecoder_c1a8::DecodeGlobalSet),
            Some(WasmFullDecoder_c1a8::DecodeTableGet),
            Some(WasmFullDecoder_c1a8::DecodeTableSet),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
            Some(WasmFullDecoder_c1a8::DecodeMemorySize),
            Some(WasmFullDecoder_c1a8::DecodeMemoryGrow),
            Some(WasmFullDecoder_c1a8::DecodeI32Const),
            Some(WasmFullDecoder_c1a8::DecodeI64Const),
            Some(WasmFullDecoder_c1a8::DecodeF32Const),
            Some(WasmFullDecoder_c1a8::DecodeF64Const),
            Some(WasmFullDecoder_c1a8::DecodeI32Eqz),
            Some(WasmFullDecoder_c1a8::DecodeI32Eq),
            Some(WasmFullDecoder_c1a8::DecodeI32Ne),
            Some(WasmFullDecoder_c1a8::DecodeI32LtS),
            Some(WasmFullDecoder_c1a8::DecodeI32LtU),
            Some(WasmFullDecoder_c1a8::DecodeI32GtS),
            Some(WasmFullDecoder_c1a8::DecodeI32GtU),
            Some(WasmFullDecoder_c1a8::DecodeI32LeS),
            Some(WasmFullDecoder_c1a8::DecodeI32LeU),
            Some(WasmFullDecoder_c1a8::DecodeI32GeS),
            Some(WasmFullDecoder_c1a8::DecodeI32GeU),
            Some(WasmFullDecoder_c1a8::DecodeI64Eqz),
            Some(WasmFullDecoder_c1a8::DecodeI64Eq),
            Some(WasmFullDecoder_c1a8::DecodeI64Ne),
            Some(WasmFullDecoder_c1a8::DecodeI64LtS),
            Some(WasmFullDecoder_c1a8::DecodeI64LtU),
            Some(WasmFullDecoder_c1a8::DecodeI64GtS),
            Some(WasmFullDecoder_c1a8::DecodeI64GtU),
            Some(WasmFullDecoder_c1a8::DecodeI64LeS),
            Some(WasmFullDecoder_c1a8::DecodeI64LeU),
            Some(WasmFullDecoder_c1a8::DecodeI64GeS),
            Some(WasmFullDecoder_c1a8::DecodeI64GeU),
            Some(WasmFullDecoder_c1a8::DecodeF32Eq),
            Some(WasmFullDecoder_c1a8::DecodeF32Ne),
            Some(WasmFullDecoder_c1a8::DecodeF32Lt),
            Some(WasmFullDecoder_c1a8::DecodeF32Gt),
            Some(WasmFullDecoder_c1a8::DecodeF32Le),
            Some(WasmFullDecoder_c1a8::DecodeF32Ge),
            Some(WasmFullDecoder_c1a8::DecodeF64Eq),
            Some(WasmFullDecoder_c1a8::DecodeF64Ne),
            Some(WasmFullDecoder_c1a8::DecodeF64Lt),
            Some(WasmFullDecoder_c1a8::DecodeF64Gt),
            Some(WasmFullDecoder_c1a8::DecodeF64Le),
            Some(WasmFullDecoder_c1a8::DecodeF64Ge),
            Some(WasmFullDecoder_c1a8::DecodeI32Clz),
            Some(WasmFullDecoder_c1a8::DecodeI32Ctz),
            Some(WasmFullDecoder_c1a8::DecodeI32Popcnt),
            Some(WasmFullDecoder_c1a8::DecodeI32Add),
            Some(WasmFullDecoder_c1a8::DecodeI32Sub),
            Some(WasmFullDecoder_c1a8::DecodeI32Mul),
            Some(WasmFullDecoder_c1a8::DecodeI32DivS),
            Some(WasmFullDecoder_c1a8::DecodeI32DivU),
            Some(WasmFullDecoder_c1a8::DecodeI32RemS),
            Some(WasmFullDecoder_c1a8::DecodeI32RemU),
            Some(WasmFullDecoder_c1a8::DecodeI32And),
            Some(WasmFullDecoder_c1a8::DecodeI32Ior),
            Some(WasmFullDecoder_c1a8::DecodeI32Xor),
            Some(WasmFullDecoder_c1a8::DecodeI32Shl),
            Some(WasmFullDecoder_c1a8::DecodeI32ShrS),
            Some(WasmFullDecoder_c1a8::DecodeI32ShrU),
            Some(WasmFullDecoder_c1a8::DecodeI32Rol),
            Some(WasmFullDecoder_c1a8::DecodeI32Ror),
            Some(WasmFullDecoder_c1a8::DecodeI64Clz),
            Some(WasmFullDecoder_c1a8::DecodeI64Ctz),
            Some(WasmFullDecoder_c1a8::DecodeI64Popcnt),
            Some(WasmFullDecoder_c1a8::DecodeI64Add),
            Some(WasmFullDecoder_c1a8::DecodeI64Sub),
            Some(WasmFullDecoder_c1a8::DecodeI64Mul),
            Some(WasmFullDecoder_c1a8::DecodeI64DivS),
            Some(WasmFullDecoder_c1a8::DecodeI64DivU),
            Some(WasmFullDecoder_c1a8::DecodeI64RemS),
            Some(WasmFullDecoder_c1a8::DecodeI64RemU),
            Some(WasmFullDecoder_c1a8::DecodeI64And),
            Some(WasmFullDecoder_c1a8::DecodeI64Ior),
            Some(WasmFullDecoder_c1a8::DecodeI64Xor),
            Some(WasmFullDecoder_c1a8::DecodeI64Shl),
            Some(WasmFullDecoder_c1a8::DecodeI64ShrS),
            Some(WasmFullDecoder_c1a8::DecodeI64ShrU),
            Some(WasmFullDecoder_c1a8::DecodeI64Rol),
            Some(WasmFullDecoder_c1a8::DecodeI64Ror),
            Some(WasmFullDecoder_c1a8::DecodeF32Abs),
            Some(WasmFullDecoder_c1a8::DecodeF32Neg),
            Some(WasmFullDecoder_c1a8::DecodeF32Ceil),
            Some(WasmFullDecoder_c1a8::DecodeF32Floor),
            Some(WasmFullDecoder_c1a8::DecodeF32Trunc),
            Some(WasmFullDecoder_c1a8::DecodeF32NearestInt),
            Some(WasmFullDecoder_c1a8::DecodeF32Sqrt),
            Some(WasmFullDecoder_c1a8::DecodeF32Add),
            Some(WasmFullDecoder_c1a8::DecodeF32Sub),
            Some(WasmFullDecoder_c1a8::DecodeF32Mul),
            Some(WasmFullDecoder_c1a8::DecodeF32Div),
            Some(WasmFullDecoder_c1a8::DecodeF32Min),
            Some(WasmFullDecoder_c1a8::DecodeF32Max),
            Some(WasmFullDecoder_c1a8::DecodeF32CopySign),
            Some(WasmFullDecoder_c1a8::DecodeF64Abs),
            Some(WasmFullDecoder_c1a8::DecodeF64Neg),
            Some(WasmFullDecoder_c1a8::DecodeF64Ceil),
            Some(WasmFullDecoder_c1a8::DecodeF64Floor),
            Some(WasmFullDecoder_c1a8::DecodeF64Trunc),
            Some(WasmFullDecoder_c1a8::DecodeF64NearestInt),
            Some(WasmFullDecoder_c1a8::DecodeF64Sqrt),
            Some(WasmFullDecoder_c1a8::DecodeF64Add),
            Some(WasmFullDecoder_c1a8::DecodeF64Sub),
            Some(WasmFullDecoder_c1a8::DecodeF64Mul),
            Some(WasmFullDecoder_c1a8::DecodeF64Div),
            Some(WasmFullDecoder_c1a8::DecodeF64Min),
            Some(WasmFullDecoder_c1a8::DecodeF64Max),
            Some(WasmFullDecoder_c1a8::DecodeF64CopySign),
            Some(WasmFullDecoder_c1a8::DecodeI32ConvertI64),
            Some(WasmFullDecoder_c1a8::DecodeI32SConvertF32),
            Some(WasmFullDecoder_c1a8::DecodeI32UConvertF32),
            Some(WasmFullDecoder_c1a8::DecodeI32SConvertF64),
            Some(WasmFullDecoder_c1a8::DecodeI32UConvertF64),
            Some(WasmFullDecoder_c1a8::DecodeI64SConvertI32),
            Some(WasmFullDecoder_c1a8::DecodeI64UConvertI32),
            Some(WasmFullDecoder_c1a8::DecodeI64SConvertF32),
            Some(WasmFullDecoder_c1a8::DecodeI64UConvertF32),
            Some(WasmFullDecoder_c1a8::DecodeI64SConvertF64),
            Some(WasmFullDecoder_c1a8::DecodeI64UConvertF64),
            Some(WasmFullDecoder_c1a8::DecodeF32SConvertI32),
            Some(WasmFullDecoder_c1a8::DecodeF32UConvertI32),
            Some(WasmFullDecoder_c1a8::DecodeF32SConvertI64),
            Some(WasmFullDecoder_c1a8::DecodeF32UConvertI64),
            Some(WasmFullDecoder_c1a8::DecodeF32ConvertF64),
            Some(WasmFullDecoder_c1a8::DecodeF64SConvertI32),
            Some(WasmFullDecoder_c1a8::DecodeF64UConvertI32),
            Some(WasmFullDecoder_c1a8::DecodeF64SConvertI64),
            Some(WasmFullDecoder_c1a8::DecodeF64UConvertI64),
            Some(WasmFullDecoder_c1a8::DecodeF64ConvertF32),
            Some(WasmFullDecoder_c1a8::DecodeI32ReinterpretF32),
            Some(WasmFullDecoder_c1a8::DecodeI64ReinterpretF64),
            Some(WasmFullDecoder_c1a8::DecodeF32ReinterpretI32),
            Some(WasmFullDecoder_c1a8::DecodeF64ReinterpretI64),
            Some(WasmFullDecoder_c1a8::DecodeSignExtension_i_i),
            Some(WasmFullDecoder_c1a8::DecodeSignExtension_i_i),
            Some(WasmFullDecoder_c1a8::DecodeSignExtension_l_l),
            Some(WasmFullDecoder_c1a8::DecodeSignExtension_l_l),
            Some(WasmFullDecoder_c1a8::DecodeSignExtension_l_l),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::DecodeRefNull),
            Some(WasmFullDecoder_c1a8::DecodeRefIsNull),
            Some(WasmFullDecoder_c1a8::DecodeRefFunc),
            Some(WasmFullDecoder_c1a8::DecodeRefEq),
            Some(WasmFullDecoder_c1a8::DecodeRefAsNonNull),
            Some(WasmFullDecoder_c1a8::DecodeBrOnNull),
            Some(WasmFullDecoder_c1a8::DecodeBrOnNonNull),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::DecodeContNew),
            Some(WasmFullDecoder_c1a8::DecodeContBind),
            Some(WasmFullDecoder_c1a8::DecodeSuspend),
            Some(WasmFullDecoder_c1a8::DecodeResume),
            Some(WasmFullDecoder_c1a8::DecodeResumeThrow),
            Some(WasmFullDecoder_c1a8::DecodeResumeThrowRef),
            Some(WasmFullDecoder_c1a8::DecodeSwitch),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
            Some(WasmFullDecoder_c1a8::DecodeGC),
            Some(WasmFullDecoder_c1a8::DecodeNumeric),
            Some(WasmFullDecoder_c1a8::DecodeSimd),
            Some(WasmFullDecoder_c1a8::DecodeAtomic),
            Some(WasmFullDecoder_c1a8::UnknownOpcodeError),
        ],
    });

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn EndControl(this: *mut Self) {
        let current = FastZoneVector_dae2::back(&raw mut (*this).control_);
        FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, (*current).stack_depth);
        (*current).reachability = kUnreachable;
        (*this).current_code_reachable_and_ok_ = false;
    }

    #[inline(always)]
    pub unsafe fn wasm_InitMerge_Lambda_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_e4d85(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
        arity: u32,
        get_val: WasmFullDecoder_c1a8_DecodeFunctionBody_Lambda,
    ) {
        (*merge).arity = arity;
        if arity == 1 {
            (*merge).vals.first = WasmFullDecoder_c1a8_DecodeFunctionBody_Lambda::call(&raw const get_val, 0);
        } else if arity > 1 {
            *(*merge).vals.array() = Zone::AllocateArray_d7aa(
                WasmDecoder_FullValidationTag::zone(this as *const WasmDecoder_FullValidationTag),
                arity as usize,
            );
            for i in 0..arity {
                let mut t_2: ValueBase_FullValidationTag =
                    WasmFullDecoder_c1a8_DecodeFunctionBody_Lambda::call(&raw const get_val, i);
                ValueBase_FullValidationTag::wasm_op_assign_ValueBase_FullValidationTag_ref_a9368(
                    (*(*merge).vals.array()).offset(i as isize),
                    &raw mut t_2,
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn wasm_InitMerge_Lambda_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_08c32(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
        arity: u32,
        get_val: WasmFullDecoder_c1a8_PushControl_Lambda_5468,
    ) {
        (*merge).arity = arity;
        if arity == 1 {
            (*merge).vals.first = WasmFullDecoder_c1a8_PushControl_Lambda_5468::call(&raw const get_val, 0);
        } else if arity > 1 {
            *(*merge).vals.array() = Zone::AllocateArray_d7aa(
                WasmDecoder_FullValidationTag::zone(this as *const WasmDecoder_FullValidationTag),
                arity as usize,
            );
            for i in 0..arity {
                let mut t_2: ValueBase_FullValidationTag =
                    WasmFullDecoder_c1a8_PushControl_Lambda_5468::call(&raw const get_val, i);
                ValueBase_FullValidationTag::wasm_op_assign_ValueBase_FullValidationTag_ref_a9368(
                    (*(*merge).vals.array()).offset(i as isize),
                    &raw mut t_2,
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn wasm_InitMerge_Lambda_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_4a43b(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
        arity: u32,
        get_val: WasmFullDecoder_c1a8_PushControl_Lambda_5470,
    ) {
        (*merge).arity = arity;
        if arity == 1 {
            (*merge).vals.first = WasmFullDecoder_c1a8_PushControl_Lambda_5470::call(&raw const get_val, 0);
        } else if arity > 1 {
            *(*merge).vals.array() = Zone::AllocateArray_d7aa(
                WasmDecoder_FullValidationTag::zone(this as *const WasmDecoder_FullValidationTag),
                arity as usize,
            );
            for i in 0..arity {
                ValueBase_FullValidationTag::wasm_op_assign_ValueBase_FullValidationTag_ref_a9368(
                    (*(*merge).vals.array()).offset(i as isize),
                    &mut WasmFullDecoder_c1a8_PushControl_Lambda_5470::call(&raw const get_val, i),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn InitMerge_mutrtcvoid(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
        arity: u32,
        get_val: *mut rt::c_void,
    ) {
        (*merge).arity = arity;
    }

    #[inline(always)]
    pub unsafe fn EnsureStackArguments(this: *mut Self, count: i32) -> i32 {
        let limit = (*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth;
        if FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            >= (count as u32).wrapping_add(limit)
        {
            return 0;
        }
        Self::EnsureStackArguments_Slow(this, count)
    }

    #[inline(never)]
    pub unsafe fn EnsureStackArguments_Slow(this: *mut Self, count: i32) -> i32 {
        let limit = (*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth;
        if !(!Decoder_FullValidationTag::validate
            || ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_)))
        {
            Self::NotEnoughArgumentsError(
                this,
                count,
                FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_).wrapping_sub(limit) as i32,
            );
        }
        // Silently create unreachable values out of thin air underneath the
        // existing stack values. To do so, we have to move existing stack values
        // upwards in the stack, then instantiate the new Values as
        // {UnreachableValue}.
        let current_values =
            FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_).wrapping_sub(limit) as i32;
        let additional_values: i32 = count.wrapping_sub(current_values);
        // Ensure that after this operation there is still room for one more value.
        // Callers might not expect this operation to push values on the stack
        // (because it only does so in exceptional cases).
        FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
            &raw mut (*this).stack_,
            additional_values.wrapping_add(1),
            (*this).base.zone_,
        );
        let unreachable_value = Self::UnreachableValue((*this).base.base.pc_);
        for _ in 0..additional_values {
            FastZoneVector_ValueBase_FullValidationTag::push(&raw mut (*this).stack_, unreachable_value);
        }
        if current_values > 0 {
            // Move the current values up to the end of the stack, and create
            // unreachable values below.
            let stack_base = Self::stack_value(this, current_values.wrapping_add(additional_values) as u32);
            let mut i: i32 = current_values.wrapping_sub(1);
            while i >= 0 {
                ValueBase_FullValidationTag::wasm_op_assign_ValueBase_FullValidationTag_ref_4a35f(
                    stack_base.offset(additional_values.wrapping_add(i) as isize),
                    stack_base.offset(i as isize),
                );
                i = i.wrapping_sub(1);
            }
            for i in 0..additional_values {
                ValueBase_FullValidationTag::wasm_op_assign_ValueBase_FullValidationTag_ref_a9368(
                    stack_base.offset(i as isize),
                    &mut Self::UnreachableValue((*this).base.base.pc_),
                );
            }
        }
        additional_values
    }

    #[inline(always)]
    pub unsafe fn ValidateParameters(this: *mut Self, sig: *const FunctionSig) {
        let num_params = FunctionSig::parameter_count(sig) as i32;
        Self::EnsureStackArguments(this, num_params);
        let param_base: *mut ValueBase_FullValidationTag =
            FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                .offset((num_params as isize).wrapping_neg());
        for i in 0..num_params {
            Self::ValidateStackValue(this, i, *param_base.offset(i as isize), FunctionSig::GetParam(sig, i as usize));
        }
    }

    #[inline(always)]
    pub unsafe fn PopArgs(this: *mut Self, type_: *const StructType) -> NoVector {
        let count = StructTypeBase::field_count(type_ as *const StructTypeBase) as i32;
        Self::EnsureStackArguments(this, count);
        let args_base: *mut ValueBase_FullValidationTag =
            FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                .offset((count as isize).wrapping_neg());
        for i in 0..count {
            Self::ValidateStackValue(
                this,
                i,
                *args_base.offset(i as isize),
                StructType::field(type_, i as u32).Unpacked(),
            );
        }
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, count as u32);
        NoVector::new_43e9(&mut VectorOf_ValueBase_FullValidationTag_ValueBase_FullValidationTag_ptr(
            args_base,
            count as usize,
        ))
    }

    #[inline(always)]
    pub unsafe fn PopSomeArgs(this: *mut Self, sig: *const FunctionSig, count: i32) -> NoVector {
        Self::EnsureStackArguments(this, count);
        let args_base: *mut ValueBase_FullValidationTag =
            FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                .offset((count as isize).wrapping_neg());
        for i in 0..count {
            Self::ValidateStackValue(this, i, *args_base.offset(i as isize), FunctionSig::GetParam(sig, i as usize));
        }
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, count as u32);
        NoVector::new_43e9(&mut VectorOf_ValueBase_FullValidationTag_ValueBase_FullValidationTag_ptr(
            args_base,
            count as usize,
        ))
    }

    #[inline(always)]
    pub unsafe fn PopArgs_FunctionSig_ptr(this: *mut Self, sig: *const FunctionSig) -> NoVector {
        Self::PopSomeArgs(this, sig, FunctionSig::parameter_count(sig) as i32)
    }

    #[inline]
    pub unsafe fn PushControl(
        this: *mut Self,
        kind: ControlKind,
        imm: *const BlockTypeImmediate,
    ) -> *mut ControlBase_b6fb {
        Self::ValidateParameters(this, &raw const (*imm).sig);
        let consumed_values = FunctionSig::parameter_count(&raw const (*imm).sig) as u32;
        let stack_depth = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_);
        let inner_stack_depth: u32 = stack_depth.wrapping_sub(consumed_values);
        let init_stack_depth = Self::locals_initialization_stack_depth(this);
        let reachability = ControlBase_b6fb::innerReachability(FastZoneVector_dae2::back(&raw mut (*this).control_));
        FastZoneVector_dae2::EnsureMoreCapacity(&raw mut (*this).control_, 1, (*this).base.zone_);
        FastZoneVector_dae2::emplace_back_Zone_ptr_ref_8db6(
            &raw mut (*this).control_,
            (*this).base.zone_,
            kind,
            inner_stack_depth,
            init_stack_depth,
            (*this).base.base.pc_,
            reachability,
        );
        let new_block = FastZoneVector_dae2::back(&raw mut (*this).control_);
        let arg_base: *mut ValueBase_FullValidationTag =
            FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                .offset((consumed_values as isize).wrapping_neg());
        // Update the type of input nodes to the more general types expected by the
        // block. In particular, in unreachable code, the input would have bottom
        // type otherwise.
        for i in 0..consumed_values {
            (*arg_base.offset(i as isize)).type_ = BlockTypeImmediate::in_type(imm, i);
        }
        // Initialize start- and end-merges of {c} with values according to the
        // in- and out-types of {c} respectively.
        let pc = (*this).base.base.pc_;
        Self::wasm_InitMerge_Lambda_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_08c32(
            this,
            &raw mut (*new_block).end_merge,
            BlockTypeImmediate::out_arity(imm),
            WasmFullDecoder_c1a8_PushControl_Lambda_5468 { pc, imm },
        );
        Self::wasm_InitMerge_Lambda_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_4a43b(
            this,
            &raw mut (*new_block).start_merge,
            BlockTypeImmediate::in_arity(imm),
            WasmFullDecoder_c1a8_PushControl_Lambda_5470 { arg_base },
        );
        new_block
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_PushControl_Lambda_5468 {
    pub pc: *const u8,
    pub imm: *const BlockTypeImmediate,
}

impl WasmFullDecoder_c1a8_PushControl_Lambda_5468 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> ValueBase_FullValidationTag {
        ValueBase_FullValidationTag::new((*this).pc, BlockTypeImmediate::out_type((*this).imm, i))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_PushControl_Lambda_5470 {
    pub arg_base: *mut ValueBase_FullValidationTag,
}

impl WasmFullDecoder_c1a8_PushControl_Lambda_5470 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> ValueBase_FullValidationTag {
        *(*this).arg_base.offset(i as isize)
    }
}

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn PopControl(this: *mut Self) {
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if (!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder))
            && (FastZoneVector_dae2::size(&raw const (*this).control_) == 1
                || ControlBase_b6fb::reachable(Self::control_at(this, 1)))
        {}
        // - In non-unreachable code, a loop keeps the Values on the stack (avoiding
        //   a control-flow merge in the compiler interface), but updates their type
        //   and error pc to match the loop's end_merge.
        // - In unreachable code, it is not guaranteed that we have Values of the
        //   correct types on the stack, so we have to make sure we do. Their values
        //   do not matter, so we might as well push the (uninitialized) values of
        //   the loop's end merge.
        if !ControlBase_b6fb::is_loop(c) || ControlBase_b6fb::unreachable(c) {
            Self::PushMergeValues(this, c, &raw mut (*c).end_merge);
        } else if (*c).end_merge.arity > 0 {
            let stack_base = Self::stack_value(this, (*c).end_merge.arity);
            let mut i: u32 = 0;
            while i < (*c).end_merge.arity {
                (*stack_base.offset(i as isize)).type_ =
                    (*Merge_ValueBase_FullValidationTag::op_index(&raw mut (*c).end_merge, i)).type_;
                PcForErrors_1::set_pc_for_errors(stack_base.offset(i as isize) as *mut PcForErrors_1, (*c).base.pc());
                i = i.wrapping_add(1);
            }
        }
        Self::RollbackLocalsInitialization(this, c);
        let parent_reached: bool =
            ControlBase_b6fb::reachable(c) || (*c).end_merge.reached || ControlBase_b6fb::is_onearmed_if(c);
        FastZoneVector_dae2::pop(&raw mut (*this).control_, 1);
        // If the parent block was reachable before, but the popped control does not
        // return to here, this block becomes "spec only reachable".
        if !parent_reached {
            Self::SetSucceedingCodeDynamicallyUnreachable(this);
        }
        (*this).current_code_reachable_and_ok_ = (!Decoder_FullValidationTag::validate
            || Decoder::ok(this as *const Decoder))
            && ControlBase_b6fb::reachable(FastZoneVector_dae2::back(&raw mut (*this).control_));
    }

    #[inline]
    pub unsafe fn DecodeLoadMem(this: *mut Self, type_: LoadType, prefix_len: i32) -> i32 {
        let mut imm = Self::MakeMemoryAccessImmediate(
            this,
            prefix_len as u32,
            type_.size_log_2() as u32,
            MemoryAccessImmediate::kNonAtomic,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryAccessImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(prefix_len as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let address_type = Self::MemoryAddressType(this, imm.memory);
        let index = Self::Pop_ValueType(this, address_type);
        let result = Self::Push(this, type_.value_type());
        if !Self::CheckStaticallyOutOfBounds(this, imm.memory, type_.size() as usize, imm.offset) {
            if (*this).current_code_reachable_and_ok_ {}
        }
        (prefix_len as u32).wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeLoadTransformMem(
        this: *mut Self,
        type_: LoadType,
        transform: LoadTransformationKind,
        opcode_length: u32,
    ) -> i32 {
        // Load extends always load 64-bits.
        let max_alignment =
            if transform == load_transformation_kind::kExtend { 3i32 } else { type_.size_log_2() as i32 } as u32;
        let mut imm =
            Self::MakeMemoryAccessImmediate(this, opcode_length, max_alignment, MemoryAccessImmediate::kNonAtomic);
        if !WasmDecoder_FullValidationTag::Validate_MemoryAccessImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let address_type = Self::MemoryAddressType(this, imm.memory);
        let index = Self::Pop_ValueType(this, address_type);
        let result = Self::Push(this, kWasmS128.to_ValueType());
        let op_size = if transform == load_transformation_kind::kExtend { 8i32 } else { type_.size() as i32 } as usize;
        if !Self::CheckStaticallyOutOfBounds(this, imm.memory, op_size, imm.offset) {
            if (*this).current_code_reachable_and_ok_ {}
        }
        opcode_length.wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeLoadLane(this: *mut Self, opcode: WasmOpcode, type_: LoadType, opcode_length: u32) -> i32 {
        let mut mem_imm = Self::MakeMemoryAccessImmediate(
            this,
            opcode_length,
            type_.size_log_2() as u32,
            MemoryAccessImmediate::kNonAtomic,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryAccessImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut mem_imm,
        ) {
            return 0;
        }
        let mut lane_imm = SimdLaneImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize).offset(mem_imm.length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_WasmOpcode(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            opcode,
            &raw mut lane_imm,
        ) {
            return 0;
        }
        let address_type = Self::MemoryAddressType(this, mem_imm.memory);
        let mut parts = Self::Pop_ValueType_IndependentValueType(this, address_type, kWasmS128);
        let index: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let v128: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        let result = Self::Push(this, kWasmS128.to_ValueType());
        if !Self::CheckStaticallyOutOfBounds(this, mem_imm.memory, type_.size() as usize, mem_imm.offset) {
            if (*this).current_code_reachable_and_ok_ {}
        }
        opcode_length.wrapping_add(mem_imm.length).wrapping_add(lane_imm.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeStoreLane(this: *mut Self, opcode: WasmOpcode, type_: StoreType, opcode_length: u32) -> i32 {
        let mut mem_imm =
            Self::MakeMemoryAccessImmediate(this, opcode_length, type_.size_log_2(), MemoryAccessImmediate::kNonAtomic);
        if !WasmDecoder_FullValidationTag::Validate_MemoryAccessImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut mem_imm,
        ) {
            return 0;
        }
        let mut lane_imm = SimdLaneImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize).offset(mem_imm.length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_WasmOpcode(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            opcode,
            &raw mut lane_imm,
        ) {
            return 0;
        }
        let address_type = Self::MemoryAddressType(this, mem_imm.memory);
        let mut parts = Self::Pop_ValueType_IndependentValueType(this, address_type, kWasmS128);
        let index: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let v128: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        if !Self::CheckStaticallyOutOfBounds(this, mem_imm.memory, type_.size() as usize, mem_imm.offset) {
            if (*this).current_code_reachable_and_ok_ {}
        }
        opcode_length.wrapping_add(mem_imm.length).wrapping_add(lane_imm.length) as i32
    }

    #[inline]
    pub unsafe fn CheckStaticallyOutOfBounds(
        this: *mut Self,
        memory: *const WasmMemory,
        size: usize,
        offset: usize,
    ) -> bool {
        let statically_oob: bool = !IsInBounds_usize(offset, size, (*memory).max_memory_size);
        if statically_oob {
            if (*this).current_code_reachable_and_ok_ {}
            Self::SetSucceedingCodeDynamicallyUnreachable(this);
        }
        statically_oob
    }

    #[inline]
    pub unsafe fn DecodeStoreMem(this: *mut Self, store: StoreType, prefix_len: i32) -> i32 {
        let mut imm = Self::MakeMemoryAccessImmediate(
            this,
            prefix_len as u32,
            store.size_log_2(),
            MemoryAccessImmediate::kNonAtomic,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryAccessImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(prefix_len as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let address_type = Self::MemoryAddressType(this, imm.memory);
        let mut parts = Self::Pop_ValueType_ValueType(this, address_type, store.value_type());
        let index: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let value: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        if !Self::CheckStaticallyOutOfBounds(this, imm.memory, store.size() as usize, imm.offset) {
            if (*this).current_code_reachable_and_ok_ {}
        }
        (prefix_len as u32).wrapping_add(imm.length) as i32
    }

    #[inline]
    pub unsafe fn SimdConstOp(this: *mut Self, opcode_length: u32) -> u32 {
        let imm = Simd128Immediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        let result = Self::Push(this, kWasmS128.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length.wrapping_add(kSimd128Size as u32)
    }

    #[inline]
    pub unsafe fn SimdExtractLane(this: *mut Self, opcode: WasmOpcode, type_: ValueType, opcode_length: u32) -> u32 {
        let mut imm = SimdLaneImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_WasmOpcode(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            opcode,
            &raw mut imm,
        ) {
            return 0;
        }
        let input = Self::Pop_IndependentValueType(this, kWasmS128);
        let result = Self::Push(this, type_);
        if (*this).current_code_reachable_and_ok_ {
            EmptyInterfaceBase_PublishTrackingInterface::SimdLaneOp(
                &raw mut (*this).interface_ as *mut EmptyInterfaceBase_PublishTrackingInterface,
                this,
                opcode,
                &raw const imm,
                VectorOf_ValueBase_FullValidationTag(initializer_list_ValueBase_FullValidationTag {
                    __begin_: &[input] as *const [ValueBase_FullValidationTag; 1] as *const ValueBase_FullValidationTag,
                    __size_: 1,
                }),
                result,
            );
        }
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn SimdReplaceLane(this: *mut Self, opcode: WasmOpcode, type_: ValueType, opcode_length: u32) -> u32 {
        let mut imm = SimdLaneImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_WasmOpcode(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            opcode,
            &raw mut imm,
        ) {
            return 0;
        }
        let mut parts = Self::Pop_IndependentValueType_ValueType(this, kWasmS128, type_);
        let v128: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let lane_val: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        let result = Self::Push(this, kWasmS128.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {
            EmptyInterfaceBase_PublishTrackingInterface::SimdLaneOp(
                &raw mut (*this).interface_ as *mut EmptyInterfaceBase_PublishTrackingInterface,
                this,
                opcode,
                &raw const imm,
                VectorOf_ValueBase_FullValidationTag(initializer_list_ValueBase_FullValidationTag {
                    __begin_: &[*v128, *lane_val] as *const [ValueBase_FullValidationTag; 2]
                        as *const ValueBase_FullValidationTag,
                    __size_: 2,
                }),
                result,
            );
        }
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn Simd8x16ShuffleOp(this: *mut Self, opcode_length: u32) -> u32 {
        let mut imm = Simd128Immediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_Simd128Immediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let mut parts = Self::Pop_26c4(this, kWasmS128, kWasmS128);
        let input0: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let input1: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        let result = Self::Push(this, kWasmS128.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length.wrapping_add(16)
    }

    #[inline]
    pub unsafe fn DecodeSimdOpcode(this: *mut Self, opcode: WasmOpcode, opcode_length: u32) -> u32 {
        // opcode_length is the number of bytes that this SIMD-specific opcode takes
        // up in the LEB128 encoded form.
        match opcode {
            kExprF64x2ExtractLane => Self::SimdExtractLane(this, opcode, kWasmF64.to_ValueType(), opcode_length),
            kExprF16x8ExtractLane | kExprF32x4ExtractLane => {
                if opcode == kExprF16x8ExtractLane {
                    if !(*this).base.enabled_.has_fp16() {
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"invalid simd opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                            opcode,
                        );
                        return 0;
                    }
                }
                Self::SimdExtractLane(this, opcode, kWasmF32.to_ValueType(), opcode_length)
            }
            kExprI64x2ExtractLane => Self::SimdExtractLane(this, opcode, kWasmI64.to_ValueType(), opcode_length),
            kExprI32x4ExtractLane
            | kExprI16x8ExtractLaneS
            | kExprI16x8ExtractLaneU
            | kExprI8x16ExtractLaneS
            | kExprI8x16ExtractLaneU => Self::SimdExtractLane(this, opcode, kWasmI32.to_ValueType(), opcode_length),
            kExprF64x2ReplaceLane => Self::SimdReplaceLane(this, opcode, kWasmF64.to_ValueType(), opcode_length),
            kExprF16x8ReplaceLane | kExprF32x4ReplaceLane => {
                if opcode == kExprF16x8ReplaceLane {
                    if !(*this).base.enabled_.has_fp16() {
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"invalid simd opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                            opcode,
                        );
                        return 0;
                    }
                }
                Self::SimdReplaceLane(this, opcode, kWasmF32.to_ValueType(), opcode_length)
            }
            kExprI64x2ReplaceLane => Self::SimdReplaceLane(this, opcode, kWasmI64.to_ValueType(), opcode_length),
            kExprI32x4ReplaceLane | kExprI16x8ReplaceLane | kExprI8x16ReplaceLane => {
                Self::SimdReplaceLane(this, opcode, kWasmI32.to_ValueType(), opcode_length)
            }
            kExprI8x16Shuffle => Self::Simd8x16ShuffleOp(this, opcode_length),
            kExprS128LoadMem => {
                Self::DecodeLoadMem(this, LoadType::new(LoadType::kS128Load), opcode_length as i32) as u32
            }
            kExprS128StoreMem => {
                Self::DecodeStoreMem(this, StoreType::new(StoreType::kS128Store), opcode_length as i32) as u32
            }
            kExprS128Load32Zero => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load),
                load_transformation_kind::kZeroExtend,
                opcode_length,
            ) as u32,
            kExprS128Load64Zero => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI64Load),
                load_transformation_kind::kZeroExtend,
                opcode_length,
            ) as u32,
            kExprS128Load8Splat => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load8S),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load16Splat => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load16S),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load32Splat => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load64Splat => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI64Load),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load8x8S => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load8S),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load8x8U => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load8U),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load16x4S => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load16S),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load16x4U => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI32Load16U),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load32x2S => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI64Load32S),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load32x2U => Self::DecodeLoadTransformMem(
                this,
                LoadType::new(LoadType::kI64Load32U),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load8Lane => {
                Self::DecodeLoadLane(this, opcode, LoadType::new(LoadType::kI32Load8S), opcode_length) as u32
            }
            kExprS128Load16Lane => {
                Self::DecodeLoadLane(this, opcode, LoadType::new(LoadType::kI32Load16S), opcode_length) as u32
            }
            kExprS128Load32Lane => {
                Self::DecodeLoadLane(this, opcode, LoadType::new(LoadType::kI32Load), opcode_length) as u32
            }
            kExprS128Load64Lane => {
                Self::DecodeLoadLane(this, opcode, LoadType::new(LoadType::kI64Load), opcode_length) as u32
            }
            kExprS128Store8Lane => {
                Self::DecodeStoreLane(this, opcode, StoreType::new(StoreType::kI32Store8), opcode_length) as u32
            }
            kExprS128Store16Lane => {
                Self::DecodeStoreLane(this, opcode, StoreType::new(StoreType::kI32Store16), opcode_length) as u32
            }
            kExprS128Store32Lane => {
                Self::DecodeStoreLane(this, opcode, StoreType::new(StoreType::kI32Store), opcode_length) as u32
            }
            kExprS128Store64Lane => {
                Self::DecodeStoreLane(this, opcode, StoreType::new(StoreType::kI64Store), opcode_length) as u32
            }
            kExprS128Const => Self::SimdConstOp(this, opcode_length),
            _ => {
                if matches!(
                    opcode,
                    kExprF16x8Splat
                        | kExprF16x8Abs
                        | kExprF16x8Neg
                        | kExprF16x8Sqrt
                        | kExprF16x8Ceil
                        | kExprF16x8Floor
                        | kExprF16x8Trunc
                        | kExprF16x8NearestInt
                        | kExprF16x8Eq
                        | kExprF16x8Ne
                        | kExprF16x8Lt
                        | kExprF16x8Gt
                        | kExprF16x8Le
                        | kExprF16x8Ge
                        | kExprF16x8Add
                        | kExprF16x8Sub
                        | kExprF16x8Mul
                        | kExprF16x8Div
                        | kExprF16x8Min
                        | kExprF16x8Max
                        | kExprF16x8Pmin
                        | kExprF16x8Pmax
                        | kExprI16x8SConvertF16x8
                        | kExprI16x8UConvertF16x8
                        | kExprF16x8SConvertI16x8
                        | kExprF16x8UConvertI16x8
                        | kExprF16x8DemoteF32x4Zero
                        | kExprF16x8DemoteF64x2Zero
                        | kExprF32x4PromoteLowF16x8
                        | kExprF16x8Qfma
                        | kExprF16x8Qfms
                ) {
                    if !(*this).base.enabled_.has_fp16() {
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"invalid simd opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                            opcode,
                        );
                        return 0;
                    }
                }
                let sig = WasmOpcodes::Signature(opcode);
                if !(!Decoder_FullValidationTag::validate || !sig.is_null()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"invalid simd opcode".as_ptr(),
                    );
                    return 0;
                }
                let args = Self::PopArgs_FunctionSig_ptr(this, sig);
                let results: *mut ValueBase_FullValidationTag = if FunctionSig::return_count(sig) == 0 {
                    std::ptr::null_mut::<ValueBase_FullValidationTag>()
                } else {
                    Self::PushReturns(this, sig)
                };
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length
            }
        }
    }

    // Returns true if type checking will always fail, either because the types
    // are unrelated or because the target_type is one of the null sentinels and
    // conversion to null does not succeed.
    #[inline]
    pub unsafe fn TypeCheckAlwaysFails(
        this: *mut Self,
        obj: ValueBase_FullValidationTag,
        expected_type: HeapType,
        null_succeeds: bool,
    ) -> bool {
        let types_unrelated: bool = !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
            ValueType::Ref(expected_type),
            obj.type_,
            (*this).base.module_,
        ) && !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
            obj.type_,
            ValueType::RefNull(expected_type),
            (*this).base.module_,
        );
        // For "unrelated" types the check can still succeed for the null value on
        // instructions treating null as a successful check.
        // TODO(12868): For string views, this implementation anticipates that
        // https://github.com/WebAssembly/stringref/issues/40 will be resolved
        // by making the views standalone types.
        (types_unrelated
            && (!null_succeeds
                || !obj.type_.base.is_nullable()
                || obj.type_.base.is_string_view()
                || expected_type.base.is_string_view()))
            || ((!null_succeeds || !obj.type_.base.is_nullable()) && expected_type.base.is_none_type())
    }

    // Checks if {obj} is a subtype of type, thus checking will always
    // succeed.
    #[inline]
    pub unsafe fn TypeCheckAlwaysSucceeds(this: *mut Self, obj: ValueBase_FullValidationTag, type_: HeapType) -> bool {
        IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(obj.type_, ValueType::RefNull(type_), (*this).base.module_)
    }

    #[inline]
    pub unsafe fn PopDescriptor(
        this: *mut Self,
        described_index: ModuleTypeIndex,
        expect_desc: bool,
    ) -> ValueBase_FullValidationTag {
        let type_: *const TypeDefinition = WasmModule::type_((*this).base.module_, described_index);
        if TypeDefinition::has_descriptor(type_) {
            if !(!Decoder_FullValidationTag::validate || expect_desc) {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_ModuleTypeIndex(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"non-descriptor allocation used for type %d with descriptor".as_ptr(),
                    described_index,
                );
            }
            let desc_type: ValueType =
                ValueType::RefNull(WasmModule::heap_type((*this).base.module_, (*type_).descriptor)).AsExact(kExact);
            Self::Pop_ValueType(this, desc_type)
        } else {
            if !(!Decoder_FullValidationTag::validate || !expect_desc) {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_ModuleTypeIndex(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"descriptor allocation used for type %d without descriptor".as_ptr(),
                    described_index,
                );
            }
            ValueBase_FullValidationTag::new(std::ptr::null::<u8>(), kWasmVoid.base.to_ValueType())
        }
    }

    #[inline]
    pub unsafe fn DecodeGCOpcode(this: *mut Self, opcode: WasmOpcode, mut opcode_length: u32) -> i32 {
        match opcode {
            kExprStructNew | kExprStructNewDesc => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut imm = rt::room!(StructIndexImmediate);
                StructIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_StructIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let descriptor = Self::PopDescriptor(this, imm.base.index, opcode as i32 == kExprStructNewDesc as i32);
                let args = Self::PopArgs(this, imm.struct_type);
                let value = Self::Push(
                    this,
                    ValueType::Ref(StructIndexImmediate::heap_type(&raw const imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprStructNewDefault | kExprStructNewDefaultDesc => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut imm = rt::room!(StructIndexImmediate);
                StructIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_StructIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if Decoder_FullValidationTag::validate {
                    let mut i: u32 = 0;
                    while i < StructTypeBase::field_count(imm.struct_type as *const StructTypeBase) {
                        let ftype = StructType::field(imm.struct_type, i);
                        if !(!Decoder_FullValidationTag::validate || ftype.base.is_defaultable()) {
                            {
                                rt::temp!(t_1, string);
                                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b015(
                                    this as *mut WasmDecoder_FullValidationTag,
                                    c"%s: struct type %d has field %d of non-defaultable type %s".as_ptr(),
                                    WasmOpcodes::OpcodeName(opcode),
                                    imm.base.index.base.index,
                                    i,
                                    string::c_str({
                                        ValueTypeBase::name(t_1.p(), &raw const ftype.base);
                                        t_1.live()
                                    }),
                                );
                            }
                            return 0;
                        }
                        i = i.wrapping_add(1);
                    }
                }
                let descriptor =
                    Self::PopDescriptor(this, imm.base.index, opcode as i32 == kExprStructNewDefaultDesc as i32);
                let value = Self::Push(
                    this,
                    ValueType::Ref(StructIndexImmediate::heap_type(&raw const imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprStructGet => {
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let field_type = StructType::field(field.struct_imm.struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate || !field_type.base.is_packed()) {
                    {
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_d50c(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"struct.get: Field %d of type %d has type %s. Use struct.get_s or struct.get_u instead."
                                .as_ptr(),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const field_type.base);
                                t_2.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::Pop_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                );
                let value = Self::Push(this, field_type.Unpacked());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(field.length) as i32
            }
            kExprStructGetU | kExprStructGetS => {
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let field_type = StructType::field(field.struct_imm.struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate || field_type.base.is_packed()) {
                    {
                        rt::temp!(t_3, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b015(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Field %d of type %d has type %s. Use struct.get instead.".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_3.p(), &raw const field_type.base);
                                t_3.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::Pop_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                );
                let value = Self::Push(this, field_type.Unpacked());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(field.length) as i32
            }
            kExprStructSet => {
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"struct.set: Field %d of type %d is immutable.".as_ptr(),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let mut parts = Self::Pop_ValueType_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    StructType::field(struct_type, field.field_imm.index).Unpacked(),
                );
                let struct_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
                let field_value: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(field.length) as i32
            }
            kExprArrayNew => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let mut parts_2 = Self::Pop_ValueType_IndependentValueType(
                    this,
                    (*imm.array_type).element_type().Unpacked(),
                    kWasmI32,
                );
                let initial_value: *mut ValueBase_FullValidationTag =
                    get_0_ValueBase_FullValidationTag_2(&raw mut parts_2);
                let length: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_2);
                let value = Self::Push(
                    this,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(&raw const imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprArrayNewDefault => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*imm.array_type).element_type().base.is_defaultable()) {
                    {
                        let mut t_5 = rt::room!(ValueType);
                        rt::temp!(t_4, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b062(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: array type %d has non-defaultable element type %s".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_4.p(), {
                                    t_5 = (*imm.array_type).element_type();
                                    &raw const t_5.base
                                });
                                t_4.live()
                            }),
                        );
                    }
                    return 0;
                }
                let length = Self::Pop_IndependentValueType(this, kWasmI32);
                let value = Self::Push(
                    this,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(&raw const imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprArrayNewData => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut array_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut array_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut array_imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*array_imm.array_type).element_type();
                if element_type.base.is_ref() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.new_data can only be used with numeric-type arrays, found array type #%d instead"
                            .as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let data_index_pc: *const u8 =
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(array_imm.base.length as isize);
                let mut data_segment = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut data_segment,
                    this as *mut Decoder,
                    data_index_pc,
                    c"data segment".as_ptr(),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::ValidateDataSegment(
                    this as *mut WasmDecoder_FullValidationTag,
                    data_index_pc,
                    &raw mut data_segment,
                ) {
                    return 0;
                }
                let mut parts_3 = Self::Pop_26c4(this, kWasmI32, kWasmI32);
                let offset: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_3);
                let length: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_3);
                let array = Self::Push(
                    this,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(&raw const array_imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(array_imm.base.length).wrapping_add(data_segment.length) as i32
            }
            kExprArrayNewElem => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut array_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut array_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut array_imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*array_imm.array_type).element_type();
                if element_type.base.is_numeric() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.new_elem can only be used with reference-type arrays, found array type #%d instead"
                            .as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let elem_index_pc: *const u8 =
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(array_imm.base.length as isize);
                let mut elem_segment = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut elem_segment,
                    this as *mut Decoder,
                    elem_index_pc,
                    c"element segment".as_ptr(),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::ValidateElementSegment(
                    this as *mut WasmDecoder_FullValidationTag,
                    elem_index_pc,
                    &raw mut elem_segment,
                ) {
                    return 0;
                }
                let elem_segment_type = (*vector_WasmElemSegment::op_index(
                    &raw const (*(*this).base.module_).elem_segments,
                    elem_segment.index as usize,
                ))
                .type_;
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    elem_segment_type,
                    element_type,
                    (*this).base.module_,
                ) {
                    {
                        rt::temp!(t_6, string);
                        rt::temp!(t_7, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"array.new_elem: segment type %s is not a subtype of array element type %s".as_ptr(),
                            string::c_str({
                                ValueTypeBase::name(t_6.p(), &raw const elem_segment_type.base);
                                t_6.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_7.p(), &raw const element_type.base);
                                t_7.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_4 = Self::Pop_26c4(this, kWasmI32, kWasmI32);
                let offset: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_4);
                let length: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_4);
                let array = Self::Push(
                    this,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(&raw const array_imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(array_imm.base.length).wrapping_add(elem_segment.length) as i32
            }
            kExprArrayInitData => {
                // TODO(14616): Add check that array sharedness == segment sharedness?
                let mut array_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut array_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut array_imm,
                ) {
                    return 0;
                }
                if !(*array_imm.array_type).base.mutability() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.init_data can only be used with mutable arrays, found array type #%d instead".as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type: ValueType = (*array_imm.array_type).element_type();
                if element_type.base.is_ref() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.init_data can only be used with numeric-type arrays, found array type #%d instead"
                            .as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let data_index_pc: *const u8 =
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(array_imm.base.length as isize);
                let mut data_segment = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut data_segment,
                    this as *mut Decoder,
                    data_index_pc,
                    c"data segment".as_ptr(),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::ValidateDataSegment(
                    this as *mut WasmDecoder_FullValidationTag,
                    data_index_pc,
                    &raw mut data_segment,
                ) {
                    return 0;
                }
                let mut parts_5 = Self::Pop_ValueType_d8a0(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const array_imm)),
                    kWasmI32,
                    kWasmI32,
                    kWasmI32,
                );
                let array: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts_5);
                let array_index: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_4(&raw mut parts_5);
                let data_offset: *mut ValueBase_FullValidationTag =
                    get_2_ValueBase_FullValidationTag_4(&raw mut parts_5);
                let length: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts_5);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(array_imm.base.length).wrapping_add(data_segment.length) as i32
            }
            kExprArrayInitElem => {
                // TODO(14616): Add check that array sharedness == segment sharedness?
                let mut array_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut array_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut array_imm,
                ) {
                    return 0;
                }
                if !(*array_imm.array_type).base.mutability() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.init_elem can only be used with mutable arrays, found array type #%d instead".as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type: ValueType = (*array_imm.array_type).element_type();
                if element_type.base.is_numeric() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.init_elem can only be used with reference-type arrays, found array type #%d instead"
                            .as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let elem_index_pc: *const u8 =
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(array_imm.base.length as isize);
                let mut elem_segment = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut elem_segment,
                    this as *mut Decoder,
                    elem_index_pc,
                    c"element segment".as_ptr(),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::ValidateElementSegment(
                    this as *mut WasmDecoder_FullValidationTag,
                    elem_index_pc,
                    &raw mut elem_segment,
                ) {
                    return 0;
                }
                let segment_type = (*vector_WasmElemSegment::op_index(
                    &raw const (*(*this).base.module_).elem_segments,
                    elem_segment.index as usize,
                ))
                .type_;
                if !(!Decoder_FullValidationTag::validate
                    || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(segment_type, element_type, (*this).base.module_))
                {
                    {
                        rt::temp!(t_8, string);
                        rt::temp!(t_9, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"array.init_elem: segment type %s is not a subtype of array element type %s".as_ptr(),
                            string::c_str({
                                ValueTypeBase::name(t_8.p(), &raw const segment_type.base);
                                t_8.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_9.p(), &raw const element_type.base);
                                t_9.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_6 = Self::Pop_ValueType_d8a0(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const array_imm)),
                    kWasmI32,
                    kWasmI32,
                    kWasmI32,
                );
                let array: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts_6);
                let array_index: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_4(&raw mut parts_6);
                let elem_offset: *mut ValueBase_FullValidationTag =
                    get_2_ValueBase_FullValidationTag_4(&raw mut parts_6);
                let length: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts_6);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(array_imm.base.length).wrapping_add(elem_segment.length) as i32
            }
            kExprArrayGetS | kExprArrayGetU => {
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate || element_type.base.is_packed()) {
                    {
                        rt::temp!(t_10, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b062(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Array type %d has type %s. Use array.get instead.".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_10.p(), &raw const element_type.base);
                                t_10.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_7 = Self::Pop_ValueType_IndependentValueType(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_7);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_7);
                let value = Self::Push(this, element_type.Unpacked());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprArrayGet => {
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate || !element_type.base.is_packed()) {
                    {
                        rt::temp!(t_11, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_const_i8_ptr(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"array.get: Array type %d has type %s. Use array.get_s or array.get_u instead.".as_ptr(),
                            imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_11.p(), &raw const element_type.base);
                                t_11.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_8 = Self::Pop_ValueType_IndependentValueType(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_8);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_8);
                let value = Self::Push(this, element_type.Unpacked());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprArraySet => {
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*imm.array_type).base.mutability()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.set: Array type %d is immutable".as_ptr(),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let mut parts_9 = Self::Pop_ValueType_b48b(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                    (*imm.array_type).element_type().Unpacked(),
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let value: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_9);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprArrayLen => {
                let is_shared: SharedFlag = Self::Peek(this, 0).type_.base.is_shared();
                let array_obj = Self::Pop_IndependentHeapType(
                    this,
                    IndependentHeapType::new_GenericKind(generic_kind::kArray, kNullable, is_shared),
                );
                let value = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprArrayCopy => {
                let mut dst_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut dst_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut dst_imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*dst_imm.array_type).base.mutability()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.copy: immediate destination array type #%d is immutable".as_ptr(),
                        dst_imm.base.index.base.index,
                    );
                    return 0;
                }
                let mut src_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut src_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(dst_imm.base.length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(dst_imm.base.length as isize),
                    &raw mut src_imm,
                ) {
                    return 0;
                }
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    (*src_imm.array_type).element_type(),
                    (*dst_imm.array_type).element_type(),
                    (*this).base.module_,
                ) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(this as *mut WasmDecoder_FullValidationTag, c"array.copy: source array's #%d element type is not a subtype of destination array's #%d element type".as_ptr(), src_imm.base.index.base.index, dst_imm.base.index.base.index);
                    return 0;
                }
                let mut parts_10 = Self::Pop_ValueType_ade2(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const dst_imm)),
                    kWasmI32,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const src_imm)),
                    kWasmI32,
                    kWasmI32,
                );
                let dst: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_5(&raw mut parts_10);
                let dst_index: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_5(&raw mut parts_10);
                let src: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_5(&raw mut parts_10);
                let src_index: *mut ValueBase_FullValidationTag =
                    get_3_ValueBase_FullValidationTag_5(&raw mut parts_10);
                let length: *mut ValueBase_FullValidationTag = get_4_ValueBase_FullValidationTag_5(&raw mut parts_10);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(dst_imm.base.length).wrapping_add(src_imm.base.length) as i32
            }
            kExprArrayFill => {
                let mut array_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut array_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut array_imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*array_imm.array_type).base.mutability()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.init: Array type #%d is immutable".as_ptr(),
                        array_imm.base.index.base.index,
                    );
                    return 0;
                }
                let mut parts_11 = Self::Pop_ValueType_5db9(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const array_imm)),
                    kWasmI32,
                    (*array_imm.array_type).element_type().Unpacked(),
                    kWasmI32,
                );
                let array: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let offset: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let value: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let length: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts_11);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(array_imm.base.length) as i32
            }
            kExprArrayNewFixed => {
                WasmDetectedFeatures::add_gc_allocation((*this).base.detected_);
                let mut array_imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut array_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut array_imm,
                ) {
                    return 0;
                }
                let mut length_imm = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut length_imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(array_imm.base.length as isize),
                    c"array.new_fixed length".as_ptr(),
                    Self::validate,
                );
                let elem_count = length_imm.index;
                if !(!Decoder_FullValidationTag::validate || elem_count as usize <= kV8MaxWasmArrayNewFixedLength) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_usize(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Requested length %u for array.new_fixed too large, maximum is %zu".as_ptr(),
                        length_imm.index,
                        kV8MaxWasmArrayNewFixedLength,
                    );
                    return 0;
                }
                let element_type: ValueType = (*array_imm.array_type).element_type();
                let mut element_types = rt::room!(vector_ValueType);
                vector_ValueType::ctor_usize(&raw mut element_types, elem_count as usize, &element_type.Unpacked());
                let _element_types = rt::guard(&raw mut element_types);
                let element_sig =
                    FunctionSig::new(0, elem_count as usize, vector_ValueType::data(&raw mut element_types));
                let elements = Self::PopArgs_FunctionSig_ptr(this, &raw const element_sig);
                let result = Self::Push(
                    this,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(&raw const array_imm))
                        .AsExactIfEnabled((*this).base.enabled_, kExact),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(array_imm.base.length).wrapping_add(length_imm.length) as i32
            }
            kExprRefI31 => {
                let input = Self::Pop_IndependentValueType(this, kWasmI32);
                let value = Self::Push(this, ValueType::Ref(kWasmI31Ref.to_HeapType()));
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprRefI31Shared => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let input = Self::Pop_IndependentValueType(this, kWasmI32);
                let value = Self::Push(
                    this,
                    IndependentHeapType::new_GenericKind(
                        generic_kind::kI31,
                        kNonNullable,
                        SharedFlag::base_new_bool_ref_758fd(true),
                    )
                    .base
                    .to_ValueType(),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprI31GetS => {
                let is_shared: SharedFlag = Self::Peek(this, 0).type_.base.is_shared();
                let i31 = Self::Pop_IndependentHeapType(
                    this,
                    IndependentHeapType::new_GenericKind(generic_kind::kI31, kNullable, is_shared),
                );
                let value = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprI31GetU => {
                let is_shared: SharedFlag = Self::Peek(this, 0).type_.base.is_shared();
                let i31 = Self::Pop_IndependentHeapType(
                    this,
                    IndependentHeapType::new_GenericKind(generic_kind::kI31, kNullable, is_shared),
                );
                let value = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprRefGetDesc => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_custom_descriptors()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-custom_descriptors)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_custom_descriptors((*this).base.detected_);
                // We may need to generalize this to any TypeIndex in the future, but
                // for now only structs can have descriptors.
                let mut imm = rt::room!(StructIndexImmediate);
                StructIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_StructIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let type_: *const TypeDefinition = WasmModule::type_((*this).base.module_, imm.base.index);
                if !(!Decoder_FullValidationTag::validate || TypeDefinition::has_descriptor(type_)) {
                    {
                        let mut t_13 = rt::room!(HeapType);
                        rt::temp!(t_12, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_a3e3(
                            this as *mut WasmDecoder_FullValidationTag,
                            (*this).base.base.pc_.offset(opcode_length as isize),
                            c"Invalid type for ref.get_desc: type %s has no custom descriptor".as_ptr(),
                            string::c_str({
                                HeapType::name(t_12.p(), {
                                    t_13 = StructIndexImmediate::heap_type(&raw const imm);
                                    &raw const t_13
                                });
                                t_12.live()
                            }),
                        );
                    }
                    return 0;
                }
                let ref_ =
                    Self::Pop_ValueType(this, ValueType::RefNull(StructIndexImmediate::heap_type(&raw const imm)));
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                // "none" and "bottom" are subtypes of "exact $t", and to maintain
                // subsumption, the result must not be less specific when the input is
                // more specific, so here we must treat them both as if they were exact.
                // See example at:
                // https://github.com/WebAssembly/custom-descriptors/issues/48
                let mut result_exactness: Exactness = ref_.type_.base.exactness();
                if ref_.type_.base.is_none_or_bottom() {
                    result_exactness = kExact;
                } else {
                    // Exactness is only propagated if the actual type on the stack
                    // is equivalent to the type immediate.
                    if !EquivalentIndices(ref_.type_.ref_index(), imm.base.index, (*this).base.module_) {
                        result_exactness = kAnySubtype;
                    }
                }
                let desc = Self::Push(
                    this,
                    ValueType::Ref(WasmModule::heap_type((*this).base.module_, (*type_).descriptor))
                        .AsExact(result_exactness),
                );
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprRefCastDescEq | kExprRefCastDescEqNull => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_custom_descriptors()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-custom_descriptors)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_custom_descriptors((*this).base.detected_);
                let mut imm = rt::room!(HeapTypeImmediate);
                HeapTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    (*this).base.enabled_,
                    (*this).base.detected_,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || imm.type_.base.has_index()) {
                    {
                        rt::temp!(t_14, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_a3e3(
                            this as *mut WasmDecoder_FullValidationTag,
                            (*this).base.base.pc_.offset(opcode_length as isize),
                            c"ref.cast_desc_eq: immediate type must have an index, but was %s".as_ptr(),
                            string::c_str({
                                HeapType::name(t_14.p(), &raw const imm.type_);
                                t_14.live()
                            }),
                        );
                    }
                    return 0;
                }
                let expected_desc_index = (*WasmModule::type_((*this).base.module_, imm.type_.ref_index())).descriptor;
                if !(!Decoder_FullValidationTag::validate || expected_desc_index.base.valid()) {
                    {
                        rt::temp!(t_15, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_a3e3(
                            this as *mut WasmDecoder_FullValidationTag,
                            (*this).base.base.pc_.offset(opcode_length as isize),
                            c"ref.cast_desc_eq: immediate type %s must have a descriptor".as_ptr(),
                            string::c_str({
                                HeapType::name(t_15.p(), &raw const imm.type_);
                                t_15.live()
                            }),
                        );
                    }
                    return 0;
                }
                let expected_desc_type: ValueType =
                    ValueType::RefNull(WasmModule::heap_type((*this).base.module_, expected_desc_index))
                        .AsExact(imm.type_.base.exactness());
                let desc = Self::Pop_ValueType(this, expected_desc_type);
                let expected_obj_type = ValueType::Generic(generic_kind::kAny, kNullable, imm.type_.base.is_shared());
                let obj = Self::Pop_ValueType(this, expected_obj_type);
                let null_succeeds: bool = opcode as i32 == kExprRefCastDescEqNull as i32;
                let target_type =
                    ValueType::RefMaybeNull(imm.type_, if null_succeeds { kNullable } else { kNonNullable });
                let value = Self::Push(this, target_type);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.length) as i32
            }
            kExprRefCast | kExprRefCastNull => {
                let mut imm = rt::room!(HeapTypeImmediate);
                HeapTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    (*this).base.enabled_,
                    (*this).base.detected_,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                opcode_length = opcode_length.wrapping_add(imm.length);
                let obj = Self::Pop(this);
                let target_type = imm.type_;
                if !(!Decoder_FullValidationTag::validate
                    || ((obj.type_.base.is_ref() && IsSameTypeHierarchy(obj.type_.heap_type(), target_type))
                        || obj.type_.base.is_bottom()))
                {
                    {
                        rt::temp!(t_16, string);
                        let mut t_18 = rt::room!(ValueType);
                        rt::temp!(t_17, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_9482(
                            this as *mut WasmDecoder_FullValidationTag,
                            obj.base.pc(),
                            c"Invalid types for %s: %s of type %s has to be in the same reference type hierarchy as %s"
                                .as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            Self::SafeOpcodeNameAt(this, obj.base.pc()),
                            string::c_str({
                                ValueTypeBase::name(t_16.p(), &raw const obj.type_.base);
                                t_16.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_17.p(), {
                                    t_18 = ValueType::Ref(target_type);
                                    &raw const t_18.base
                                });
                                t_17.live()
                            }),
                        );
                    }
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || !target_type.base.is_string_view()) {
                    // TODO(12868): This reflects the current state of discussion at
                    // https://github.com/WebAssembly/stringref/issues/40
                    // It is suboptimal because it allows classifying a stringview_wtf16
                    // as a stringref. This would be solved by making the views types
                    // that aren't subtypes of anyref, which is one of the possible
                    // resolutions of that discussion.
                    WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_a3e3(
                        this as *mut WasmDecoder_FullValidationTag,
                        (*this).base.base.pc_,
                        c"Invalid type for %s: string views are not classifiable".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                    );
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate
                    || !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ValueType::Ref(target_type),
                        kWasmContRef.base.to_ValueType(),
                        (*this).base.module_,
                    ))
                {
                    {
                        rt::temp!(t_19, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"Invalid type for %s: may not cast %s to continuation type".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            string::c_str({
                                HeapType::name(t_19.p(), &raw const target_type);
                                t_19.live()
                            }),
                        );
                    }
                    return 0;
                }
                let null_succeeds: bool = opcode as i32 == kExprRefCastNull as i32;
                let value = Self::Push(
                    this,
                    ValueType::RefMaybeNull(target_type, if null_succeeds { kNullable } else { kNonNullable }),
                );
                if (*this).current_code_reachable_and_ok_ {
                    // This logic ensures that code generation can assume that functions
                    // can only be cast to function types, and data objects to data types.
                    if Self::TypeCheckAlwaysSucceeds(this, obj, target_type) {
                        if obj.type_.base.is_nullable() && !null_succeeds {}
                    } else if Self::TypeCheckAlwaysFails(this, obj, target_type, null_succeeds) {
                        // Unrelated types. The only way this will not trap is if the object
                        // is null.
                        if !(obj.type_.base.is_nullable() && null_succeeds) {
                            // We know that the following code is not reachable, but according
                            // to the spec it technically is. Set it to spec-only reachable.
                            Self::SetSucceedingCodeDynamicallyUnreachable(this);
                        }
                    } else if target_type.base.has_index() {
                    }
                }
                opcode_length as i32
            }
            kExprRefTestNull | kExprRefTest => {
                let mut imm = rt::room!(HeapTypeImmediate);
                HeapTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    (*this).base.enabled_,
                    (*this).base.detected_,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                opcode_length = opcode_length.wrapping_add(imm.length);
                let obj = Self::Pop(this);
                let target_type = imm.type_;
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if !(!Decoder_FullValidationTag::validate
                    || ((obj.type_.base.is_ref() && IsSameTypeHierarchy(obj.type_.heap_type(), target_type))
                        || obj.type_.base.is_bottom()))
                {
                    {
                        rt::temp!(t_20, string);
                        let mut t_22 = rt::room!(ValueType);
                        rt::temp!(t_21, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_9482(
                            this as *mut WasmDecoder_FullValidationTag,
                            obj.base.pc(),
                            c"Invalid types for %s: %s of type %s has to be in the same reference type hierarchy as %s"
                                .as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            Self::SafeOpcodeNameAt(this, obj.base.pc()),
                            string::c_str({
                                ValueTypeBase::name(t_20.p(), &raw const obj.type_.base);
                                t_20.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_21.p(), {
                                    t_22 = ValueType::Ref(target_type);
                                    &raw const t_22.base
                                });
                                t_21.live()
                            }),
                        );
                    }
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || !target_type.base.is_string_view()) {
                    // TODO(12868): This reflects the current state of discussion at
                    // https://github.com/WebAssembly/stringref/issues/40
                    // It is suboptimal because it allows classifying a stringview_wtf16
                    // as a stringref. This would be solved by making the views types
                    // that aren't subtypes of anyref, which is one of the possible
                    // resolutions of that discussion.
                    WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_a3e3(
                        this as *mut WasmDecoder_FullValidationTag,
                        (*this).base.base.pc_,
                        c"Invalid type for %s: string views are not classifiable".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                    );
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate
                    || !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ValueType::Ref(target_type),
                        kWasmContRef.base.to_ValueType(),
                        (*this).base.module_,
                    ))
                {
                    {
                        rt::temp!(t_23, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"Invalid type for %s: may not cast %s to continuation type".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            string::c_str({
                                HeapType::name(t_23.p(), &raw const target_type);
                                t_23.live()
                            }),
                        );
                    }
                    return 0;
                }
                let null_succeeds: bool = opcode as i32 == kExprRefTestNull as i32;
                if (*this).current_code_reachable_and_ok_ {
                    // This logic ensures that code generation can assume that functions
                    // can only be cast to function types, and data objects to data types.
                    if Self::TypeCheckAlwaysSucceeds(this, obj, target_type) {
                        // Type checking can still fail for null.
                        if obj.type_.base.is_nullable() && !null_succeeds {}
                    } else if !Self::TypeCheckAlwaysFails(this, obj, target_type, null_succeeds) {
                        if target_type.base.has_index() {}
                    }
                }
                opcode_length as i32
            }
            kExprRefCastNop => {
                // Temporary non-standard instruction, for performance experiments.
                if !(!Decoder_FullValidationTag::validate || (*v8_flags.p()).wasm_ref_cast_nop.to_bool()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0xfb4c (enable with --wasm-ref-cast-nop)".as_ptr(),
                    );
                    return 0;
                }
                let mut imm = rt::room!(HeapTypeImmediate);
                HeapTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    (*this).base.enabled_,
                    (*this).base.detected_,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                opcode_length = opcode_length.wrapping_add(imm.length);
                let target_type = imm.type_;
                let obj = Self::Pop(this);
                if !(!Decoder_FullValidationTag::validate
                    || ((obj.type_.base.is_ref() && IsSameTypeHierarchy(obj.type_.heap_type(), target_type))
                        || obj.type_.base.is_bottom()))
                {
                    {
                        rt::temp!(t_24, string);
                        let mut t_26 = rt::room!(ValueType);
                        rt::temp!(t_25, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_9482(
                            this as *mut WasmDecoder_FullValidationTag,
                            obj.base.pc(),
                            c"Invalid types for %s: %s of type %s has to be in the same reference type hierarchy as %s"
                                .as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            Self::SafeOpcodeNameAt(this, obj.base.pc()),
                            string::c_str({
                                ValueTypeBase::name(t_24.p(), &raw const obj.type_.base);
                                t_24.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_25.p(), {
                                    t_26 = ValueType::Ref(target_type);
                                    &raw const t_26.base
                                });
                                t_25.live()
                            }),
                        );
                    }
                    return 0;
                }
                let value = Self::Push(this, ValueType::Ref(target_type));
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprBrOnCast | kExprBrOnCastFail => Self::ParseBrOnCast(this, opcode, opcode_length),
            kExprBrOnCastDescEq | kExprBrOnCastDescEqFail => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_custom_descriptors()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-custom_descriptors)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_custom_descriptors((*this).base.detected_);
                Self::ParseBrOnCast(this, opcode, opcode_length)
            }
            kExprAnyConvertExtern => {
                let is_shared: SharedFlag = Self::Peek(this, 0).type_.base.is_shared();
                let extern_val = Self::Pop_IndependentHeapType(
                    this,
                    IndependentHeapType::new_GenericKind(generic_kind::kExtern, kNullable, is_shared),
                );
                let intern_type: ValueType = IndependentHeapType::new_GenericKind(
                    generic_kind::kAny,
                    extern_val.type_.base.is_nullable(),
                    is_shared,
                )
                .base
                .to_ValueType();
                let intern_val = Self::Push(this, intern_type);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprExternConvertAny => {
                let is_shared: SharedFlag = Self::Peek(this, 0).type_.base.is_shared();
                let val = Self::Pop_IndependentHeapType(
                    this,
                    IndependentHeapType::new_GenericKind(generic_kind::kAny, kNullable, is_shared),
                );
                let extern_type: ValueType = IndependentHeapType::new_GenericKind(
                    generic_kind::kExtern,
                    val.type_.base.is_nullable(),
                    is_shared,
                )
                .base
                .to_ValueType();
                let extern_val = Self::Push(this, extern_type);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            _ => {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid gc opcode: %x".as_ptr(),
                    opcode,
                );
                0
            }
        }
    }
}

pub type WasmFullDecoder_c1a8_WasmArrayAccess = i32;
pub mod wasm_full_decoder_c1a8_wasm_array_access {
    pub const kRead: i32 = 0;
    pub const kWrite: i32 = 1;
}

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn ParseBrOnCast(this: *mut Self, opcode: WasmOpcode, mut pc_offset: u32) -> i32 {
        let flags_imm = BrOnCastImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(pc_offset as isize),
            Self::validate,
        );
        pc_offset = pc_offset.wrapping_add(flags_imm.length);
        let flags = flags_imm.flags;
        let mut branch_depth = rt::room!(BranchDepthImmediate);
        BranchDepthImmediate::ctor_FullValidationTag(
            &raw mut branch_depth,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(pc_offset as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_BranchDepthImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(pc_offset as isize),
            &raw mut branch_depth,
            FastZoneVector_dae2::size(&raw const (*this).control_) as usize,
        ) {
            return 0;
        }
        pc_offset = pc_offset.wrapping_add(branch_depth.length);
        let mut src_imm = rt::room!(HeapTypeImmediate);
        HeapTypeImmediate::ctor_FullValidationTag(
            &raw mut src_imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(pc_offset as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(pc_offset as isize),
            &raw mut src_imm,
        ) {
            return 0;
        }
        pc_offset = pc_offset.wrapping_add(src_imm.length);
        let src_type = ValueType::RefMaybeNull(src_imm.type_, if flags.src_is_null { kNullable } else { kNonNullable });
        let target_imm_pc: *const u8 = (*this).base.base.pc_.offset(pc_offset as isize);
        let mut target_imm = rt::room!(HeapTypeImmediate);
        HeapTypeImmediate::ctor_FullValidationTag(
            &raw mut target_imm,
            (*this).base.enabled_,
            (*this).base.detected_,
            this as *mut Decoder,
            target_imm_pc,
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_HeapTypeImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            target_imm_pc,
            &raw mut target_imm,
        ) {
            return 0;
        }
        pc_offset = pc_offset.wrapping_add(target_imm.length);
        let null_succeeds = flags.res_is_null;
        let target_type =
            ValueType::RefMaybeNull(target_imm.type_, if null_succeeds { kNullable } else { kNonNullable });
        if (*this).base.enabled_.has_stringref() {
            if !(!Decoder_FullValidationTag::validate
                || ((!src_type.base.is_string_view() || !src_type.base.is_nullable())
                    && (!target_type.base.is_string_view() || !target_type.base.is_nullable())))
            {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"nullable string views don't exist".as_ptr(),
                );
                return 0;
            }
        }
        if (*this).base.enabled_.has_custom_descriptors() {
            // Custom descriptors relaxes the requirement that the target type be a
            // subtype of the source type for all br_on_cast variants.
            if !(!Decoder_FullValidationTag::validate || IsSameTypeHierarchy(target_imm.type_, src_imm.type_)) {
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_2ad7(this as *mut WasmDecoder_FullValidationTag, c"invalid types for %s: source type %s and target type %s must be in the same reference type hierarchy".as_ptr(), WasmOpcodes::OpcodeName(opcode), string::c_str({
                        ValueTypeBase::name(t_1.p(), &raw const src_type.base);
                        t_1.live()
                    }), string::c_str({
                        ValueTypeBase::name(t_2.p(), &raw const target_type.base);
                        t_2.live()
                    }));
                }
                return 0;
            }
        } else if !(!Decoder_FullValidationTag::validate
            || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(target_type, src_type, (*this).base.module_))
        {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_2ad7(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid types for %s: %s is not a subtype of %s".as_ptr(),
                    WasmOpcodes::OpcodeName(opcode),
                    string::c_str({
                        ValueTypeBase::name(t_3.p(), &raw const target_type.base);
                        t_3.live()
                    }),
                    string::c_str({
                        ValueTypeBase::name(t_4.p(), &raw const src_type.base);
                        t_4.live()
                    }),
                );
            }
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                src_type,
                kWasmContRef.base.to_ValueType(),
                (*this).base.module_,
            ))
        {
            {
                rt::temp!(t_5, string);
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"Invalid type for %s: may not cast %s continuation type".as_ptr(),
                    WasmOpcodes::OpcodeName(opcode),
                    string::c_str({
                        ValueTypeBase::name(t_5.p(), &raw const src_type.base);
                        t_5.live()
                    }),
                );
            }
            return 0;
        }
        if !(!Decoder_FullValidationTag::validate
            || !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                target_type,
                kWasmContRef.base.to_ValueType(),
                (*this).base.module_,
            ))
        {
            {
                rt::temp!(t_6, string);
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_66ee(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"Invalid type for %s: may not cast %s to continuation type".as_ptr(),
                    WasmOpcodes::OpcodeName(opcode),
                    string::c_str({
                        ValueTypeBase::name(t_6.p(), &raw const src_type.base);
                        t_6.live()
                    }),
                );
            }
            return 0;
        }
        let mut descriptor = ValueBase_FullValidationTag::new(std::ptr::null::<u8>(), kWasmVoid.base.to_ValueType());
        if opcode as i32 == kExprBrOnCastDescEq as i32 || opcode as i32 == kExprBrOnCastDescEqFail as i32 {
            if !(!Decoder_FullValidationTag::validate || target_imm.type_.base.has_index()) {
                {
                    rt::temp!(t_7, string);
                    WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_1859(
                        this as *mut WasmDecoder_FullValidationTag,
                        target_imm_pc,
                        c"%s: target type must have an index, but was %s".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        string::c_str({
                            HeapType::name(t_7.p(), &raw const target_imm.type_);
                            t_7.live()
                        }),
                    );
                }
                return 0;
            }
            let target_desc_index = (*WasmModule::type_((*this).base.module_, target_imm.type_.ref_index())).descriptor;
            if !(!Decoder_FullValidationTag::validate || target_desc_index.base.valid()) {
                {
                    rt::temp!(t_8, string);
                    WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_1859(
                        this as *mut WasmDecoder_FullValidationTag,
                        target_imm_pc,
                        c"%s: target type %s must have a descriptor".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        string::c_str({
                            HeapType::name(t_8.p(), &raw const target_imm.type_);
                            t_8.live()
                        }),
                    );
                }
                return 0;
            }
            let desc_type: ValueType =
                ValueType::RefNull(WasmModule::heap_type((*this).base.module_, target_desc_index))
                    .AsExact(target_type.base.exactness());
            descriptor = Self::Pop_ValueType(this, desc_type);
        }
        let obj = Self::Pop_ValueType(this, src_type);
        let c = Self::control_at(this, branch_depth.depth);
        if (*ControlBase_b6fb::br_merge(c)).arity == 0 {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                c"%s must target a branch of arity at least 1".as_ptr(),
                WasmOpcodes::OpcodeName(opcode),
            );
            return 0;
        }
        if opcode as i32 == kExprBrOnCast as i32 || opcode as i32 == kExprBrOnCastDescEq as i32 {
            let value_on_branch = Self::Push(this, target_type);
            if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_1(this, c)) {
                return 0;
            }
            if (*this).current_code_reachable_and_ok_ && opcode as i32 == kExprBrOnCastDescEq as i32 {
                (*ControlBase_b6fb::br_merge(c)).reached = true;
            } else if (*this).current_code_reachable_and_ok_ {
                // This logic ensures that code generation can assume that functions
                // can only be cast to function types, and data objects to data types.
                if Self::TypeCheckAlwaysSucceeds(this, obj, target_type.heap_type()) {
                    // The branch will still not be taken on null if not
                    // {null_succeeds}.
                    if !(obj.type_.base.is_nullable() && !null_succeeds) {
                        // We know that the following code is not reachable, but according
                        // to the spec it technically is. Set it to spec-only reachable.
                        Self::SetSucceedingCodeDynamicallyUnreachable(this);
                    }
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                } else if !Self::TypeCheckAlwaysFails(this, obj, target_type.heap_type(), null_succeeds) {
                    if target_imm.type_.base.has_index() {}
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                }
            }
            Self::Drop__ValueBase_FullValidationTag_ref(this, value_on_branch);
            Self::Push_ValueBase_FullValidationTag(this, obj);
            let fallthrough_nullable: bool = flags.src_is_null && !flags.res_is_null;
            (*Self::stack_value(this, 1)).type_ = ValueType::RefMaybeNull(
                src_type.heap_type(),
                if fallthrough_nullable { kNullable } else { kNonNullable },
            );
            if (*this).current_code_reachable_and_ok_ {}
            pc_offset as i32
        } else {
            // The branch type is set based on the source type immediate (independent
            // of the actual stack value). If the target type is nullable, the branch
            // type is non-nullable.
            Self::Push(this, if flags.res_is_null { src_type.AsNonNull() } else { src_type });
            if (*this).current_code_reachable_and_ok_ {}
            if !(!Decoder_FullValidationTag::validate || Self::TypeCheckBranch_1_1(this, c)) {
                return 0;
            }
            let result_on_fallthrough = Self::CreateValue(this, target_type);
            if (*this).current_code_reachable_and_ok_ && opcode as i32 == kExprBrOnCastDescEqFail as i32 {
                (*ControlBase_b6fb::br_merge(c)).reached = true;
            } else if (*this).current_code_reachable_and_ok_ {
                // This logic ensures that code generation can assume that functions
                // can only be cast between compatible types.
                if Self::TypeCheckAlwaysFails(this, obj, target_type.heap_type(), null_succeeds) {
                    // We know that the following code is not reachable, but according
                    // to the spec it technically is. Set it to spec-only reachable.
                    Self::SetSucceedingCodeDynamicallyUnreachable(this);
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                } else if Self::TypeCheckAlwaysSucceeds(this, obj, target_type.heap_type()) {
                    // The branch can still be taken on null.
                    if obj.type_.base.is_nullable() && !null_succeeds {
                        (*ControlBase_b6fb::br_merge(c)).reached = true;
                    }
                } else {
                    if target_imm.type_.base.has_index() {}
                    (*ControlBase_b6fb::br_merge(c)).reached = true;
                }
            }
            // Make sure the correct value is on the stack state on fallthrough.
            Self::Drop__ValueBase_FullValidationTag_ref(this, &raw const obj);
            Self::Push_ValueBase_FullValidationTag(this, result_on_fallthrough);
            pc_offset as i32
        }
    }

    #[inline]
    pub unsafe fn DecodeStringNewWtf8(this: *mut Self, variant: Utf8Variant, opcode_length: u32) -> i32 {
        let null_on_invalid: bool = variant == utf8_variant::kUtf8NoTrap;
        let mut imm = rt::room!(MemoryIndexImmediate);
        MemoryIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let addr_type = Self::MemoryAddressType(this, imm.memory);
        let mut parts = Self::Pop_ValueType_IndependentValueType(this, addr_type, kWasmI32);
        let offset: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let size: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        let result = Self::Push(
            this,
            ValueType::RefMaybeNull(
                kWasmStringRef.to_HeapType(),
                if null_on_invalid { kNullable } else { kNonNullable },
            ),
        );
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeStringMeasureWtf8(this: *mut Self, variant: Utf8Variant, opcode_length: u32) -> i32 {
        let str_ = Self::Pop_IndependentHeapType(this, kWasmStringRef);
        let result = Self::Push(this, kWasmI32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length as i32
    }

    #[inline]
    pub unsafe fn DecodeStringEncodeWtf8(this: *mut Self, variant: Utf8Variant, opcode_length: u32) -> i32 {
        let mut imm = rt::room!(MemoryIndexImmediate);
        MemoryIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let addr_type = Self::MemoryAddressType(this, imm.memory);
        let mut parts = Self::Pop_IndependentHeapType_ValueType(this, kWasmStringRef, addr_type);
        let str_: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let addr: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        let result = Self::Push(this, kWasmI32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeStringViewWtf8Encode(this: *mut Self, variant: Utf8Variant, opcode_length: u32) -> i32 {
        let mut imm = rt::room!(MemoryIndexImmediate);
        MemoryIndexImmediate::ctor_FullValidationTag(
            &raw mut imm,
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            Self::validate,
        );
        if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return 0;
        }
        let addr_type = Self::MemoryAddressType(this, imm.memory);
        let mut parts = Self::Pop_0d19(this, kWasmStringViewWtf8, addr_type, kWasmI32, kWasmI32);
        let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts);
        let addr: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts);
        let pos: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_4(&raw mut parts);
        let bytes: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts);
        let next_pos = Self::Push(this, kWasmI32.to_ValueType());
        let bytes_out = Self::Push(this, kWasmI32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length.wrapping_add(imm.base.length) as i32
    }

    #[inline]
    pub unsafe fn DecodeStringNewWtf8Array(this: *mut Self, variant: Utf8Variant, opcode_length: u32) -> i32 {
        let end = Self::Pop_i32(this, 2, kWasmI32.to_ValueType());
        let start = Self::Pop_i32(this, 1, kWasmI32.to_ValueType());
        let array =
            Self::PopPackedArray(this, 0, kWasmI8.to_ValueType(), wasm_full_decoder_c1a8_wasm_array_access::kRead);
        let null_on_invalid: bool = variant == utf8_variant::kUtf8NoTrap;
        let result = Self::Push(
            this,
            ValueType::RefMaybeNull(
                kWasmStringRef.to_HeapType(),
                if null_on_invalid { kNullable } else { kNonNullable },
            ),
        );
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length as i32
    }

    #[inline]
    pub unsafe fn DecodeStringEncodeWtf8Array(this: *mut Self, variant: Utf8Variant, opcode_length: u32) -> i32 {
        let start = Self::Pop_i32(this, 2, kWasmI32.to_ValueType());
        let array =
            Self::PopPackedArray(this, 1, kWasmI8.to_ValueType(), wasm_full_decoder_c1a8_wasm_array_access::kWrite);
        let str_ = Self::Pop_i32(this, 0, kWasmStringRef.base.to_ValueType());
        let result = Self::Push(this, kWasmI32.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {}
        opcode_length as i32
    }

    #[inline]
    pub unsafe fn DecodeStringRefOpcode(this: *mut Self, opcode: WasmOpcode, opcode_length: u32) -> i32 {
        // Fast check for out-of-range opcodes (only allow 0xfbXX).
        // This might help the big switch below.
        if !(!Decoder_FullValidationTag::validate || opcode as i32 >> 8 == kGCPrefix as i32) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"invalid stringref opcode: %x".as_ptr(),
                opcode,
            );
            return 0;
        }
        match opcode {
            kExprStringNewUtf8 => Self::DecodeStringNewWtf8(this, utf8_variant::kUtf8, opcode_length),
            kExprStringNewUtf8Try => Self::DecodeStringNewWtf8(this, utf8_variant::kUtf8NoTrap, opcode_length),
            kExprStringNewLossyUtf8 => Self::DecodeStringNewWtf8(this, utf8_variant::kLossyUtf8, opcode_length),
            kExprStringNewWtf8 => Self::DecodeStringNewWtf8(this, utf8_variant::kWtf8, opcode_length),
            kExprStringNewWtf16 => {
                let mut imm = rt::room!(MemoryIndexImmediate);
                MemoryIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let addr_type = Self::MemoryAddressType(this, imm.memory);
                let mut parts = Self::Pop_ValueType_IndependentValueType(this, addr_type, kWasmI32);
                let offset: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
                let size: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprStringConst => {
                let mut imm = rt::room!(StringConstImmediate);
                StringConstImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_StringConstImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.length) as i32
            }
            kExprStringMeasureUtf8 => Self::DecodeStringMeasureWtf8(this, utf8_variant::kUtf8, opcode_length),
            kExprStringMeasureWtf8 => Self::DecodeStringMeasureWtf8(this, utf8_variant::kWtf8, opcode_length),
            kExprStringMeasureWtf16 => {
                let str_ = Self::Pop_IndependentHeapType(this, kWasmStringRef);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringEncodeUtf8 => Self::DecodeStringEncodeWtf8(this, utf8_variant::kUtf8, opcode_length),
            kExprStringEncodeLossyUtf8 => Self::DecodeStringEncodeWtf8(this, utf8_variant::kLossyUtf8, opcode_length),
            kExprStringEncodeWtf8 => Self::DecodeStringEncodeWtf8(this, utf8_variant::kWtf8, opcode_length),
            kExprStringEncodeWtf16 => {
                let mut imm = rt::room!(MemoryIndexImmediate);
                MemoryIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let addr_type = Self::MemoryAddressType(this, imm.memory);
                let mut parts_2 = Self::Pop_IndependentHeapType_ValueType(this, kWasmStringRef, addr_type);
                let str_: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_2);
                let addr: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_2);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprStringConcat => {
                let mut parts_3 = Self::Pop_c7a3(this, kWasmStringRef, kWasmStringRef);
                let head: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_3);
                let tail: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_3);
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringEq => {
                let mut parts_4 = Self::Pop_c7a3(this, kWasmStringRef, kWasmStringRef);
                let a: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_4);
                let b: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_4);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringIsUSVSequence => {
                let str_ = Self::Pop_IndependentHeapType(this, kWasmStringRef);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringAsWtf8 => {
                let str_ = Self::Pop_IndependentHeapType(this, kWasmStringRef);
                let result = Self::Push(this, kWasmStringViewWtf8.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewWtf8Advance => {
                let mut parts_5 = Self::Pop_f019(this, kWasmStringViewWtf8, kWasmI32, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_5);
                let pos: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_5);
                let bytes: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_5);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewWtf8EncodeUtf8 => Self::DecodeStringViewWtf8Encode(this, utf8_variant::kUtf8, opcode_length),
            kExprStringViewWtf8EncodeLossyUtf8 => {
                Self::DecodeStringViewWtf8Encode(this, utf8_variant::kLossyUtf8, opcode_length)
            }
            kExprStringViewWtf8EncodeWtf8 => Self::DecodeStringViewWtf8Encode(this, utf8_variant::kWtf8, opcode_length),
            kExprStringViewWtf8Slice => {
                let mut parts_6 = Self::Pop_f019(this, kWasmStringViewWtf8, kWasmI32, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_6);
                let start: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_6);
                let end: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_6);
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringAsWtf16 => {
                let str_ = Self::Pop_IndependentHeapType(this, kWasmStringRef);
                let result = Self::Push(this, kWasmStringViewWtf16.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewWtf16Length => {
                let view = Self::Pop_IndependentHeapType(this, kWasmStringViewWtf16);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewWtf16GetCodeunit => {
                let mut parts_7 = Self::Pop_152e(this, kWasmStringViewWtf16, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_7);
                let pos: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_7);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewWtf16Encode => {
                let mut imm = rt::room!(MemoryIndexImmediate);
                MemoryIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let addr_type = Self::MemoryAddressType(this, imm.memory);
                let mut parts_8 = Self::Pop_0d19(this, kWasmStringViewWtf16, addr_type, kWasmI32, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let addr: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let pos: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let codeunits: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.base.length) as i32
            }
            kExprStringViewWtf16Slice => {
                let mut parts_9 = Self::Pop_f019(this, kWasmStringViewWtf16, kWasmI32, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let start: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let end: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringAsIter => {
                let str_ = Self::Pop_IndependentHeapType(this, kWasmStringRef);
                let result = Self::Push(this, kWasmStringViewIter.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewIterNext => {
                let view = Self::Pop_IndependentHeapType(this, kWasmStringViewIter);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewIterAdvance => {
                let mut parts_10 = Self::Pop_152e(this, kWasmStringViewIter, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_10);
                let codepoints: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_2(&raw mut parts_10);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewIterRewind => {
                let mut parts_11 = Self::Pop_152e(this, kWasmStringViewIter, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_11);
                let codepoints: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_2(&raw mut parts_11);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringViewIterSlice => {
                let mut parts_12 = Self::Pop_152e(this, kWasmStringViewIter, kWasmI32);
                let view: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_12);
                let codepoints: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_2(&raw mut parts_12);
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringNewUtf8Array => Self::DecodeStringNewWtf8Array(this, utf8_variant::kUtf8, opcode_length),
            kExprStringNewUtf8ArrayTry => {
                Self::DecodeStringNewWtf8Array(this, utf8_variant::kUtf8NoTrap, opcode_length)
            }
            kExprStringNewLossyUtf8Array => {
                Self::DecodeStringNewWtf8Array(this, utf8_variant::kLossyUtf8, opcode_length)
            }
            kExprStringNewWtf8Array => Self::DecodeStringNewWtf8Array(this, utf8_variant::kWtf8, opcode_length),
            kExprStringNewWtf16Array => {
                let end = Self::Pop_i32(this, 2, kWasmI32.to_ValueType());
                let start = Self::Pop_i32(this, 1, kWasmI32.to_ValueType());
                let array = Self::PopPackedArray(
                    this,
                    0,
                    kWasmI16.to_ValueType(),
                    wasm_full_decoder_c1a8_wasm_array_access::kRead,
                );
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringEncodeUtf8Array => Self::DecodeStringEncodeWtf8Array(this, utf8_variant::kUtf8, opcode_length),
            kExprStringEncodeLossyUtf8Array => {
                Self::DecodeStringEncodeWtf8Array(this, utf8_variant::kLossyUtf8, opcode_length)
            }
            kExprStringEncodeWtf8Array => Self::DecodeStringEncodeWtf8Array(this, utf8_variant::kWtf8, opcode_length),
            kExprStringEncodeWtf16Array => {
                let start = Self::Pop_i32(this, 2, kWasmI32.to_ValueType());
                let array = Self::PopPackedArray(
                    this,
                    1,
                    kWasmI16.to_ValueType(),
                    wasm_full_decoder_c1a8_wasm_array_access::kWrite,
                );
                let str_ = Self::Pop_i32(this, 0, kWasmStringRef.base.to_ValueType());
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringCompare => {
                let mut parts_13 = Self::Pop_c7a3(this, kWasmStringRef, kWasmStringRef);
                let lhs: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_13);
                let rhs: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_13);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringFromCodePoint => {
                let code_point = Self::Pop_IndependentValueType(this, kWasmI32);
                let result = Self::Push(this, kWasmRefString.base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            kExprStringHash => {
                let string = Self::Pop_IndependentHeapType(this, kWasmStringRef);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length as i32
            }
            _ => {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid stringref opcode: %x".as_ptr(),
                    opcode,
                );
                0
            }
        }
    }

    #[inline]
    pub unsafe fn DecodeAtomicOpcode(this: *mut Self, opcode: WasmOpcode, opcode_length: u32) -> u32 {
        // Fast check for out-of-range opcodes (only allow 0xfeXX).
        if !(!Decoder_FullValidationTag::validate || opcode as i32 >> 8 == kAtomicPrefix as i32) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"invalid atomic opcode: 0x%x".as_ptr(),
                opcode,
            );
            return 0;
        }
        let mut memtype = MachineType::new();
        match opcode {
            kExprI32AtomicStore => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicStore => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicStore8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicStore16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicStore8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicStore16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicStore32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprAtomicNotify => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicWait => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicWait => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicLoad => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicLoad => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicLoad8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicLoad16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicLoad8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicLoad16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicLoad32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicAdd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicAdd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicAdd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicAdd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI64AtomicAdd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicAdd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicAdd32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicSub => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicSub => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicSub8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicSub16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicSub8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicSub16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicSub32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicAnd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicAnd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicAnd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicAnd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicAnd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicAnd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicAnd32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicOr => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicOr => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicOr8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicOr16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicOr8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicOr16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicOr32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicXor => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicXor => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicXor8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicXor16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicXor8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicXor16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicXor32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicExchange32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI32AtomicCompareExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprI64AtomicCompareExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint64();
            }
            kExprI32AtomicCompareExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI32AtomicCompareExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicCompareExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint8();
            }
            kExprI64AtomicCompareExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint16();
            }
            kExprI64AtomicCompareExchange32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                memtype = MachineType::Uint32();
            }
            kExprAtomicFence => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                if memory_order.order == atomic_memory_order::kAcqRel {
                    if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_acquire_release()) {
                        WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr(
                            this as *mut WasmDecoder_FullValidationTag,
                            (*this).base.base.pc_.offset(opcode_length as isize),
                            c"invalid memory ordering: acquire-release requires --wasm-acquire-release flag".as_ptr(),
                        );
                        return 0;
                    }
                }
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length);
            }
            kExprPause => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length;
            }
            kExprStructAtomicGetS | kExprStructAtomicGetU => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let field_type = StructType::field(field.struct_imm.struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate || field_type.base.is_packed()) {
                    {
                        rt::temp!(t_1, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b015(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Field %d of type %d has type %s. Use struct.atomic.get instead.".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const field_type.base);
                                t_1.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::Pop_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                );
                let value = Self::Push(this, field_type.Unpacked());
                if *SharedFlag::to_bool_ref(&struct_obj.type_.base.is_shared()) {
                    if (*this).current_code_reachable_and_ok_ {}
                } else if (*this).current_code_reachable_and_ok_ {
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(field.length);
            }
            kExprStructAtomicGet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let field_type = StructType::field(field.struct_imm.struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(field_type)
                        || kWasmI64.op_eq(field_type)
                        || (field_type.base.is_ref()
                            && (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                field_type,
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ) || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                field_type,
                                kWasmSharedAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            )))))
                {
                    {
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_d50c(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"struct.atomic.get: Field %d of type %d has invalid type %s ".as_ptr(),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const field_type.base);
                                t_2.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::Pop_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                );
                let value = Self::Push(this, field_type.Unpacked());
                if *SharedFlag::to_bool_ref(&struct_obj.type_.base.is_shared()) {
                    if (*this).current_code_reachable_and_ok_ {}
                } else if (*this).current_code_reachable_and_ok_ {
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(field.length);
            }
            kExprStructAtomicSet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"struct.atomic.set: Field %d of type %d is immutable.".as_ptr(),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI8.op_eq(field_type)
                        || kWasmI16.op_eq(field_type)
                        || kWasmI32.op_eq(field_type)
                        || kWasmI64.op_eq(field_type)
                        || (field_type.base.is_ref()
                            && (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                field_type,
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ) || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                field_type,
                                kWasmSharedAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            )))))
                {
                    {
                        rt::temp!(t_3, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_d50c(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"struct.atomic.set: Field %d of type %d has invalid type %s ".as_ptr(),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_3.p(), &raw const field_type.base);
                                t_3.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts = Self::Pop_ValueType_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    field_type.Unpacked(),
                );
                let struct_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
                let field_value: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
                if *SharedFlag::to_bool_ref(&(*struct_obj).type_.base.is_shared()) {
                    if (*this).current_code_reachable_and_ok_ {}
                } else if (*this).current_code_reachable_and_ok_ {
                }
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::length);
            }
            kExprStructAtomicAdd
            | kExprStructAtomicSub
            | kExprStructAtomicAnd
            | kExprStructAtomicOr
            | kExprStructAtomicXor
            | kExprStructAtomicExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_2106(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"%s: Field %d of type %d is immutable.".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(field_type)
                        || kWasmI64.op_eq(field_type)
                        || (opcode as i32 == kExprStructAtomicExchange as i32
                            && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                field_type.AsNonShared(),
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ))))
                {
                    {
                        rt::temp!(t_4, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b015(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Field %d of type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_4.p(), &raw const field_type.base);
                                t_4.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_2 = Self::Pop_ValueType_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    field_type.Unpacked(),
                );
                let struct_obj: *mut ValueBase_FullValidationTag =
                    get_0_ValueBase_FullValidationTag_2(&raw mut parts_2);
                let field_value: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_2(&raw mut parts_2);
                let result = Self::Push(this, field_type.Unpacked());
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::length);
            }
            kExprStructAtomicCompareExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_2106(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"%s: Field %d of type %d is immutable.".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(field_type)
                        || kWasmI64.op_eq(field_type)
                        || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            field_type.AsNonShared(),
                            kWasmEqRef.base.to_ValueType(),
                            (*this).base.module_,
                        )))
                {
                    {
                        rt::temp!(t_5, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b015(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Field %d of type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_5.p(), &raw const field_type.base);
                                t_5.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_3 = Self::Pop_ValueType_ValueType_ValueType(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    field_type.Unpacked(),
                    field_type.Unpacked(),
                );
                let struct_obj: *mut ValueBase_FullValidationTag =
                    get_0_ValueBase_FullValidationTag_3(&raw mut parts_3);
                let expected_value: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_3(&raw mut parts_3);
                let new_value: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_3);
                let result = Self::Push(this, field_type.Unpacked());
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::length);
            }
            kExprStructWait => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut field = rt::room!(FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    &raw mut field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(field_type)
                        || kWasmI64.op_eq(field_type)
                        || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            field_type.AsNonShared(),
                            kWasmEqRef.base.to_ValueType(),
                            (*this).base.module_,
                        )))
                {
                    {
                        rt::temp!(t_6, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_43ef(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Field %d of type %d must be of type i32, i64, or subtype of eqref, found %s instead"
                                .as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            field.struct_imm.base.index,
                            field.field_imm.index,
                            string::c_str({
                                ValueTypeBase::name(t_6.p(), &raw const field_type.base);
                                t_6.live()
                            }),
                        );
                    }
                    return 0;
                }
                let expected_type: ValueType = if field_type.base.is_ref() {
                    (*if *SharedFlag::to_bool_ref(&field_type.base.is_shared()) {
                        kWasmSharedEqRef_.p()
                    } else {
                        kWasmEqRef_.p()
                    })
                    .base
                    .to_ValueType()
                } else {
                    field_type
                };
                let mut parts_4 = Self::Pop_ValueType_f755(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    kWasmWaitqueueRef,
                    expected_type,
                    kWasmI64,
                );
                let struct_obj: *mut ValueBase_FullValidationTag =
                    get_0_ValueBase_FullValidationTag_4(&raw mut parts_4);
                let waitqueue: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts_4);
                let expected_value: *mut ValueBase_FullValidationTag =
                    get_2_ValueBase_FullValidationTag_4(&raw mut parts_4);
                let timeout_ns: *mut ValueBase_FullValidationTag =
                    get_3_ValueBase_FullValidationTag_4(&raw mut parts_4);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(field.length);
            }
            kExprArrayWait => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(element_type)
                        || kWasmI64.op_eq(element_type)
                        || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            element_type.AsNonShared(),
                            kWasmEqRef.base.to_ValueType(),
                            (*this).base.module_,
                        )))
                {
                    {
                        rt::temp!(t_7, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b062(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Array type %d must have element type i32, i64, or subtype of eqref, found %s instead"
                                .as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_7.p(), &raw const element_type.base);
                                t_7.live()
                            }),
                        );
                    }
                    return 0;
                }
                let expected_type: ValueType = if element_type.base.is_ref() {
                    (*if *SharedFlag::to_bool_ref(&element_type.base.is_shared()) {
                        kWasmSharedEqRef_.p()
                    } else {
                        kWasmEqRef_.p()
                    })
                    .base
                    .to_ValueType()
                } else {
                    element_type
                };
                let mut parts_5 = Self::Pop_ValueType_81ca(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmWaitqueueRef,
                    kWasmI32,
                    expected_type,
                    kWasmI64,
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_5(&raw mut parts_5);
                let waitqueue: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_5(&raw mut parts_5);
                let index: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_5(&raw mut parts_5);
                let expected_value: *mut ValueBase_FullValidationTag =
                    get_3_ValueBase_FullValidationTag_5(&raw mut parts_5);
                let timeout_ns: *mut ValueBase_FullValidationTag =
                    get_4_ValueBase_FullValidationTag_5(&raw mut parts_5);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(imm.base.length);
            }
            kExprWaitqueueNotify => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut parts_6 = Self::Pop_152e(this, kWasmWaitqueueRef, kWasmI32);
                let waitqueue: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_6);
                let max_waiters: *mut ValueBase_FullValidationTag =
                    get_1_ValueBase_FullValidationTag_2(&raw mut parts_6);
                let result = Self::Push(this, kWasmI32.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length;
            }
            kExprWaitqueueNew => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let result = Self::Push(this, kWasmWaitqueueRef.AsNonNull().base.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length;
            }
            kExprPublish => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let value = Self::Peek(this, 0);
                if !(!Decoder_FullValidationTag::validate
                    || (value.type_.base.is_ref() || kWasmBottom.base.op_eq(value.type_)))
                {
                    Self::PopTypeError(this, 0, value, c"reference type".as_ptr());
                    return 0;
                }
                // No-op for unshared types.
                if !*SharedFlag::to_bool_ref(&value.type_.base.is_shared()) {
                    return opcode_length;
                }
                // No-op for references to anything that cannot be a struct or array.
                let kind: RefTypeKind = value.type_.base.ref_type_kind();
                if kind == ref_type_kind::kStruct
                    || kind == ref_type_kind::kArray
                    || value.type_.base.is_reference_to(generic_kind::kEq)
                    || value.type_.base.is_reference_to(generic_kind::kAny)
                {
                    if (*this).current_code_reachable_and_ok_ {
                        PublishTrackingInterface::Publish(&raw mut (*this).interface_, this, &raw const value);
                    }
                }
                return opcode_length;
            }
            kExprArrayAtomicGet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(element_type)
                        || kWasmI64.op_eq(element_type)
                        || (element_type.base.is_ref()
                            && (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                element_type,
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ) || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                element_type,
                                kWasmSharedAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            )))))
                {
                    {
                        let mut t_9 = rt::room!(ValueType);
                        rt::temp!(t_8, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_const_i8_ptr(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"array.atomic.get: Array %d has invalid element type %s ".as_ptr(),
                            imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_8.p(), {
                                    t_9 = (*imm.array_type).element_type();
                                    &raw const t_9.base
                                });
                                t_8.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_7 = Self::Pop_ValueType_IndependentValueType(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_7);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_7);
                let value = Self::Push(this, element_type.Unpacked());
                if *SharedFlag::to_bool_ref(&(*array_obj).type_.base.is_shared()) {
                    if (*this).current_code_reachable_and_ok_ {}
                } else if (*this).current_code_reachable_and_ok_ {
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(imm.base.length);
            }
            kExprArrayAtomicGetS | kExprArrayAtomicGetU => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate || element_type.base.is_packed()) {
                    {
                        rt::temp!(t_10, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_b062(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Array type %d has type %s. Use array.atomic.get instead.".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            imm.base.index.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_10.p(), &raw const element_type.base);
                                t_10.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_8 = Self::Pop_ValueType_IndependentValueType(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_8);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_8);
                let value = Self::Push(this, element_type.Unpacked());
                if *SharedFlag::to_bool_ref(&(*array_obj).type_.base.is_shared()) {
                    if (*this).current_code_reachable_and_ok_ {}
                } else if (*this).current_code_reachable_and_ok_ {
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(imm.base.length);
            }
            kExprArrayAtomicSet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*imm.array_type).base.mutability()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"array.atomic.set: Array type %d is immutable".as_ptr(),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI8.op_eq(element_type)
                        || kWasmI16.op_eq(element_type)
                        || kWasmI32.op_eq(element_type)
                        || kWasmI64.op_eq(element_type)
                        || (element_type.base.is_ref()
                            && (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                element_type,
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ) || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                element_type,
                                kWasmSharedAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            )))))
                {
                    {
                        rt::temp!(t_11, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_649a(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"array.atomic.set: Array type %d has invalid type %s ".as_ptr(),
                            imm.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_11.p(), &raw const element_type.base);
                                t_11.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_9 = Self::Pop_ValueType_b48b(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                    element_type.Unpacked(),
                );
                let array_obj: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_9);
                let value: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_9);
                if *SharedFlag::to_bool_ref(&ArrayIndexImmediate::heap_type(&raw const imm).base.is_shared()) {
                    if (*this).current_code_reachable_and_ok_ {}
                } else if (*this).current_code_reachable_and_ok_ {
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(imm.base.length);
            }
            kExprArrayAtomicAdd
            | kExprArrayAtomicSub
            | kExprArrayAtomicAnd
            | kExprArrayAtomicOr
            | kExprArrayAtomicXor
            | kExprArrayAtomicExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*imm.array_type).base.mutability()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"%s: Array type %d is immutable".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(element_type)
                        || kWasmI64.op_eq(element_type)
                        || (opcode as i32 == kExprArrayAtomicExchange as i32
                            && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                element_type.AsNonShared(),
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ))))
                {
                    {
                        rt::temp!(t_12, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_7e22(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Array type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            imm.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_12.p(), &raw const element_type.base);
                                t_12.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_10 = Self::Pop_ValueType_b48b(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                    element_type,
                );
                let array_obj: *mut ValueBase_FullValidationTag =
                    get_0_ValueBase_FullValidationTag_3(&raw mut parts_10);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_10);
                let value: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_10);
                let result = Self::Push(this, element_type);
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(imm.base.length);
            }
            kExprArrayAtomicCompareExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let mut memory_order = rt::room!(MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    &raw mut memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = rt::room!(ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_ArrayIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*imm.array_type).base.mutability()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_const_i8_ptr_u32(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"%s: Array type %d is immutable".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type: ValueType = (*imm.array_type).element_type();
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(element_type)
                        || kWasmI64.op_eq(element_type)
                        || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            element_type.AsNonShared(),
                            kWasmEqRef.base.to_ValueType(),
                            (*this).base.module_,
                        )))
                {
                    {
                        rt::temp!(t_13, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_7e22(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"%s: Array type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            imm.base.index,
                            string::c_str({
                                ValueTypeBase::name(t_13.p(), &raw const element_type.base);
                                t_13.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_11 = Self::Pop_ValueType_d999(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(&raw const imm)),
                    kWasmI32,
                    element_type,
                    element_type,
                );
                let array_obj: *mut ValueBase_FullValidationTag =
                    get_0_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let index: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let expected_value: *mut ValueBase_FullValidationTag =
                    get_2_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let new_value: *mut ValueBase_FullValidationTag =
                    get_3_ValueBase_FullValidationTag_4(&raw mut parts_11);
                let result = Self::Push(this, element_type);
                if (*this).current_code_reachable_and_ok_ {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(imm.base.length);
            }
            _ => {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid atomic opcode: 0x%x".as_ptr(),
                    opcode,
                );
                return 0;
            }
        }
        let element_size_log2 = ElementSizeLog2Of(memtype.representation()) as u32;
        let kind: MemoryAccessImmediate_Kind = if WasmOpcodes::IsAtomicRmwOpcode(opcode) {
            MemoryAccessImmediate::kAtomicRMW
        } else {
            MemoryAccessImmediate::kAtomic
        };
        let mut imm = Self::MakeMemoryAccessImmediate(this, opcode_length, element_size_log2, kind);
        if !WasmDecoder_FullValidationTag::Validate_MemoryAccessImmediate_ref(
            this as *mut WasmDecoder_FullValidationTag,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return false as u32;
        }
        if !(!Decoder_FullValidationTag::validate || imm.alignment == element_size_log2) {
            WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_bbd7(
                this as *mut WasmDecoder_FullValidationTag,
                (*this).base.base.pc_,
                c"invalid alignment for atomic operation; expected alignment is %u, actual alignment is %u".as_ptr(),
                element_size_log2,
                imm.alignment,
            );
        }
        let sig = WasmOpcodes::SignatureForAtomicOp(opcode, WasmMemory::is_memory64(imm.memory));
        let args = Self::PopArgs_FunctionSig_ptr(this, sig);
        let result: *mut ValueBase_FullValidationTag = if FunctionSig::return_count(sig) != 0 {
            Self::Push(this, FunctionSig::GetReturn(sig, 0))
        } else {
            std::ptr::null_mut::<ValueBase_FullValidationTag>()
        };
        if !Self::CheckStaticallyOutOfBounds(this, imm.memory, memtype.MemSize() as usize, imm.offset) {
            if (*this).current_code_reachable_and_ok_ {}
        }
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn DecodeNumericOpcode(this: *mut Self, opcode: WasmOpcode, opcode_length: u32) -> u32 {
        // Fast check for out-of-range opcodes (only allow 0xfcXX).
        // This avoids a dynamic check in signature lookup, and might also help the
        // big switch below.
        if !(!Decoder_FullValidationTag::validate || opcode as i32 >> 8 == kNumericPrefix as i32) {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                this as *mut WasmDecoder_FullValidationTag,
                c"invalid numeric opcode: 0x%x".as_ptr(),
                opcode,
            );
            return 0;
        }
        let sig = WasmOpcodes::Signature(opcode);
        match opcode {
            kExprI32SConvertSatF32
            | kExprI32UConvertSatF32
            | kExprI32SConvertSatF64
            | kExprI32UConvertSatF64
            | kExprI64SConvertSatF32
            | kExprI64UConvertSatF32
            | kExprI64SConvertSatF64
            | kExprI64UConvertSatF64 => {
                Self::BuildSimpleOperator(this, opcode, sig);
                WasmDetectedFeatures::add_non_trapping_float_to_int((*this).base.detected_);
                opcode_length
            }
            kExprMemoryInit => {
                let mut imm = rt::room!(MemoryInitImmediate);
                MemoryInitImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_MemoryInitImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let mem_type = Self::MemoryAddressType(this, imm.memory.memory);
                let mut parts = Self::Pop_ValueType_4960(this, mem_type, kWasmI32, kWasmI32);
                let dst: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts);
                let offset: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts);
                let size: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts);
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.length)
            }
            kExprDataDrop => {
                let mut imm = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    c"data segment index".as_ptr(),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::ValidateDataSegment(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length.wrapping_add(imm.length)
            }
            kExprMemoryCopy => {
                let mut imm = rt::room!(MemoryCopyImmediate);
                MemoryCopyImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_MemoryCopyImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let dst_type = Self::MemoryAddressType(this, imm.memory_dst.memory);
                let src_type = Self::MemoryAddressType(this, imm.memory_src.memory);
                // size_type = min(dst_type, src_type), where kI32 < kI64.
                let size_type: ValueType = if kWasmI32.op_eq(dst_type) { kWasmI32.to_ValueType() } else { src_type };
                let mut parts_2 = Self::Pop_ValueType_ValueType_ValueType(this, dst_type, src_type, size_type);
                let dst: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_2);
                let src: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_2);
                let size: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_2);
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_bulk_memory((*this).base.detected_);
                opcode_length.wrapping_add(imm.length)
            }
            kExprMemoryFill => {
                let mut imm = rt::room!(MemoryIndexImmediate);
                MemoryIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_MemoryIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let mem_type = Self::MemoryAddressType(this, imm.memory);
                let mut parts_3 = Self::Pop_ValueType_b48b(this, mem_type, kWasmI32, mem_type);
                let dst: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_3);
                let value: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_3);
                let size: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_3);
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_bulk_memory((*this).base.detected_);
                opcode_length.wrapping_add(imm.base.length)
            }
            kExprTableInit => {
                let mut imm = rt::room!(TableInitImmediate);
                TableInitImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_TableInitImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let table_address_type = Self::TableAddressType(this, imm.table.table);
                let mut parts_4 = Self::Pop_ValueType_4960(this, table_address_type, kWasmI32, kWasmI32);
                let dst: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_4);
                let src: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_4);
                let size: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_4);
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_bulk_memory((*this).base.detected_);
                opcode_length.wrapping_add(imm.length)
            }
            kExprElemDrop => {
                let mut imm = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    c"element segment index".as_ptr(),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::ValidateElementSegment(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_bulk_memory((*this).base.detected_);
                opcode_length.wrapping_add(imm.length)
            }
            kExprTableCopy => {
                let mut imm = rt::room!(TableCopyImmediate);
                TableCopyImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_TableCopyImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let dst_type = Self::TableAddressType(this, imm.table_dst.table);
                let src_type = Self::TableAddressType(this, imm.table_src.table);
                // size_type = min(dst_type, src_type), where kI32 < kI64.
                let size_type: ValueType = if kWasmI32.op_eq(dst_type) { kWasmI32.to_ValueType() } else { src_type };
                let mut parts_5 = Self::Pop_ValueType_ValueType_ValueType(this, dst_type, src_type, size_type);
                let dst: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_5);
                let src: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_5);
                let size: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_5);
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_bulk_memory((*this).base.detected_);
                opcode_length.wrapping_add(imm.length)
            }
            kExprTableGrow => {
                let mut imm = rt::room!(TableIndexImmediate);
                TableIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_TableIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let table_address_type = Self::TableAddressType(this, imm.table);
                let mut parts_6 = Self::Pop_ValueType_ValueType(this, (*imm.table).type_, table_address_type);
                let value: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_6);
                let delta: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_6);
                let result = Self::Push(this, table_address_type);
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_reftypes((*this).base.detected_);
                opcode_length.wrapping_add(imm.base.length)
            }
            kExprTableSize => {
                let mut imm = rt::room!(TableIndexImmediate);
                TableIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_TableIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let result = Self::Push(this, Self::TableAddressType(this, imm.table));
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_reftypes((*this).base.detected_);
                opcode_length.wrapping_add(imm.base.length)
            }
            kExprTableFill => {
                let mut imm = rt::room!(TableIndexImmediate);
                TableIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    Self::validate,
                );
                if !WasmDecoder_FullValidationTag::Validate_TableIndexImmediate_ref(
                    this as *mut WasmDecoder_FullValidationTag,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    &raw mut imm,
                ) {
                    return 0;
                }
                let table_address_type = Self::TableAddressType(this, imm.table);
                let mut parts_7 = Self::Pop_ValueType_ValueType_ValueType(
                    this,
                    table_address_type,
                    (*imm.table).type_,
                    table_address_type,
                );
                let start: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_3(&raw mut parts_7);
                let value: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_3(&raw mut parts_7);
                let count: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_3(&raw mut parts_7);
                if (*this).current_code_reachable_and_ok_ {}
                WasmDetectedFeatures::add_reftypes((*this).base.detected_);
                opcode_length.wrapping_add(imm.base.length)
            }
            kExprF32LoadMemF16 => {
                if !(*this).base.enabled_.has_fp16() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"invalid numeric opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                Self::DecodeLoadMem(this, LoadType::new(LoadType::kF32LoadF16), opcode_length as i32) as u32
            }
            kExprF32StoreMemF16 => {
                if !(*this).base.enabled_.has_fp16() {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"invalid numeric opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                Self::DecodeStoreMem(this, StoreType::new(StoreType::kF32StoreF16), opcode_length as i32) as u32
            }
            kExprI64Add128 => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wide_arithmetic()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-wide_arithmetic)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_wide_arithmetic((*this).base.detected_);
                let mut parts_8 = Self::Pop_abbc(this, kWasmI64, kWasmI64, kWasmI64, kWasmI64);
                let a_lo: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let a_hi: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let b_lo: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let b_hi: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts_8);
                let result_l = Self::Push(this, kWasmI64.to_ValueType());
                let result_h = Self::Push(this, kWasmI64.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length
            }
            kExprI64MulWideS | kExprI64MulWideU => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wide_arithmetic()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-wide_arithmetic)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_wide_arithmetic((*this).base.detected_);
                let mut parts_9 = Self::Pop_26c4(this, kWasmI64, kWasmI64);
                let a: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts_9);
                let b: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts_9);
                let result_l = Self::Push(this, kWasmI64.to_ValueType());
                let result_h = Self::Push(this, kWasmI64.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length
            }
            kExprI64Sub128 => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_wide_arithmetic()) {
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"Invalid opcode 0x%02x (enable with --wasm-wide_arithmetic)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_wide_arithmetic((*this).base.detected_);
                let mut parts_10 = Self::Pop_abbc(this, kWasmI64, kWasmI64, kWasmI64, kWasmI64);
                let a_lo: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_4(&raw mut parts_10);
                let a_hi: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_4(&raw mut parts_10);
                let b_lo: *mut ValueBase_FullValidationTag = get_2_ValueBase_FullValidationTag_4(&raw mut parts_10);
                let b_hi: *mut ValueBase_FullValidationTag = get_3_ValueBase_FullValidationTag_4(&raw mut parts_10);
                let result_l = Self::Push(this, kWasmI64.to_ValueType());
                let result_h = Self::Push(this, kWasmI64.to_ValueType());
                if (*this).current_code_reachable_and_ok_ {}
                opcode_length
            }
            _ => {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_WasmOpcode(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"invalid numeric opcode: 0x%x".as_ptr(),
                    opcode,
                );
                0
            }
        }
    }

    #[inline(always)]
    pub unsafe fn CreateValue(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        ValueBase_FullValidationTag::new((*this).base.base.pc_, type_)
    }

    #[inline(always)]
    pub unsafe fn Push_ValueBase_FullValidationTag(
        this: *mut Self,
        value: ValueBase_FullValidationTag,
    ) -> *mut ValueBase_FullValidationTag {
        // {stack_.EnsureMoreCapacity} should have been called before, either in the
        // central decoding loop, or individually if more than one element is
        // pushed.
        FastZoneVector_ValueBase_FullValidationTag::push(&raw mut (*this).stack_, value);
        FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_)
    }

    #[inline(always)]
    pub unsafe fn Push(this: *mut Self, type_: ValueType) -> *mut ValueBase_FullValidationTag {
        Self::Push_ValueBase_FullValidationTag(this, Self::CreateValue(this, type_))
    }

    #[inline]
    pub unsafe fn PushMergeValues(
        this: *mut Self,
        c: *mut ControlBase_b6fb,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) {
        FastZoneVector_ValueBase_FullValidationTag::shrink_to(&raw mut (*this).stack_, (*c).stack_depth);
        if (*merge).arity == 1 {
            // {stack_.EnsureMoreCapacity} should have been called before in the
            // central decoding loop.
            Self::Push_ValueBase_FullValidationTag(this, (*merge).vals.first);
        } else {
            FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
                &raw mut (*this).stack_,
                (*merge).arity as i32,
                (*this).base.zone_,
            );
            let mut i: u32 = 0;
            while i < (*merge).arity {
                Self::Push_ValueBase_FullValidationTag(this, *(*(*merge).vals.array()).offset(i as isize));
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn PushValueTypes(this: *mut Self, types: Vector_const_ValueType) -> *mut ValueBase_FullValidationTag {
        let count: usize = types.size();
        FastZoneVector_ValueBase_FullValidationTag::EnsureMoreCapacity(
            &raw mut (*this).stack_,
            count as i32,
            (*this).base.zone_,
        );
        for i in 0..count {
            Self::Push(this, *types.op_index(i));
        }
        FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
            .offset((count as isize).wrapping_neg())
    }

    #[inline]
    pub unsafe fn PushParameters(this: *mut Self, sig: *const FunctionSig) -> *mut ValueBase_FullValidationTag {
        Self::PushValueTypes(this, FunctionSig::parameters(sig))
    }

    #[inline]
    pub unsafe fn PushReturns(this: *mut Self, sig: *const FunctionSig) -> *mut ValueBase_FullValidationTag {
        Self::PushValueTypes(this, FunctionSig::returns(sig))
    }

    #[inline(never)]
    pub unsafe fn PopTypeError(this: *mut Self, index: i32, val: ValueBase_FullValidationTag, expected: *const i8) {
        {
            rt::temp!(t_1, string);
            WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_98db(
                this as *mut WasmDecoder_FullValidationTag,
                val.base.pc(),
                c"%s[%d] expected %s, found %s of type %s".as_ptr(),
                Self::SafeOpcodeNameAt(this, (*this).base.base.pc_),
                index,
                expected,
                Self::SafeOpcodeNameAt(this, val.base.pc()),
                string::c_str({
                    ValueTypeBase::name(t_1.p(), &raw const val.type_.base);
                    t_1.live()
                }),
            );
        }
    }

    #[inline(never)]
    pub unsafe fn PopTypeError_ValueType(
        this: *mut Self,
        index: i32,
        val: ValueBase_FullValidationTag,
        expected: ValueType,
    ) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"type ".as_ptr(), {
                ValueTypeBase::name(t_2.p(), &raw const expected.base);
                t_2.live()
            });
            Self::PopTypeError(this, index, val, string::c_str(t_1.live()));
        }
    }

    #[inline(never)]
    pub unsafe fn NotEnoughArgumentsError(this: *mut Self, needed: i32, actual: i32) {
        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_ed8b(
            this as *mut WasmDecoder_FullValidationTag,
            c"not enough arguments on the stack for %s (need %d, got %d)".as_ptr(),
            Self::SafeOpcodeNameAt(this, (*this).base.base.pc_),
            needed,
            actual,
        );
    }

    #[inline(always)]
    pub unsafe fn Pop_i32(this: *mut Self, index: i32, expected: ValueType) -> ValueBase_FullValidationTag {
        let value = Self::Pop(this);
        Self::ValidateStackValue(this, index, value, expected);
        value
    }

    #[inline(always)]
    pub unsafe fn ValidateStackValue(
        this: *mut Self,
        index: i32,
        value: ValueBase_FullValidationTag,
        expected: ValueType,
    ) {
        if !(!Decoder_FullValidationTag::validate
            || (IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(value.type_, expected, (*this).base.module_)
                || kWasmBottom.base.op_eq(value.type_)
                || kWasmBottom.base.op_eq(expected)))
        {
            Self::PopTypeError_ValueType(this, index, value, expected);
        }
    }

    #[inline(always)]
    pub unsafe fn Pop(this: *mut Self) -> ValueBase_FullValidationTag {
        let limit = (*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth;
        if Self::stack_size(this) <= limit {
            // Popping past the current control start in reachable code.
            if !(!Decoder_FullValidationTag::validate
                || ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_)))
            {
                Self::NotEnoughArgumentsError(this, 1, 0);
            }
            return Self::UnreachableValue((*this).base.base.pc_);
        }
        let top_of_stack = *FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_);
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, 1);
        top_of_stack
    }

    #[inline(always)]
    pub unsafe fn Peek_i32(
        this: *mut Self,
        depth: i32,
        index: i32,
        expected: ValueType,
    ) -> ValueBase_FullValidationTag {
        let value = Self::Peek(this, depth);
        Self::ValidateStackValue(this, index, value, expected);
        value
    }

    #[inline(always)]
    pub unsafe fn Peek(this: *mut Self, depth: i32) -> ValueBase_FullValidationTag {
        let limit = (*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth;
        if FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            <= limit.wrapping_add(depth as u32)
        {
            // Peeking past the current control start in reachable code.
            if !(!Decoder_FullValidationTag::validate
                || (0 == kFunctionBody as i32
                    && ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))))
            {
                Self::NotEnoughArgumentsError(
                    this,
                    depth.wrapping_add(1),
                    FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_).wrapping_sub(limit)
                        as i32,
                );
            }
            return Self::UnreachableValue((*this).base.base.pc_);
        }
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
            .offset((depth as isize).wrapping_neg())
            .sub(1)
    }

    // Pop multiple values at once; faster than multiple individual {Pop}s.
    // Returns an array of the popped values if there are multiple, or the popped
    // value itself if a single type is passed.
    #[inline(always)]
    pub unsafe fn Pop_bb03(
        this: *mut Self,
        expected_types: IndependentHeapType,
        expected_types_2: IndependentHeapType,
        expected_types_3: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_3 {
        let kCount: i32 = 3;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_bb03_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_3 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_bb03_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_bb03_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_bb03_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_c7a3(
        this: *mut Self,
        expected_types: IndependentHeapType,
        expected_types_2: IndependentHeapType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_c7a3_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_c7a3_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_c7a3_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.base.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_f019(
        this: *mut Self,
        expected_types: IndependentHeapType,
        expected_types_2: IndependentValueType,
        expected_types_3: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_3 {
        let kCount: i32 = 3;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_f019_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_3 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_f019_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_f019_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_f019_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_152e(
        this: *mut Self,
        expected_types: IndependentHeapType,
        expected_types_2: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_152e_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_152e_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_152e_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_0d19(
        this: *mut Self,
        expected_types: IndependentHeapType,
        expected_types_2: ValueType,
        expected_types_3: IndependentValueType,
        expected_types_4: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_4 {
        let kCount: i32 = 4;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_0d19_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_4 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_0d19_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_0d19_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_2),
                WasmFullDecoder_c1a8_Pop_0d19_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_0d19_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_4.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_IndependentHeapType_ValueType(
        this: *mut Self,
        expected_types: IndependentHeapType,
        expected_types_2: ValueType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg =
            WasmFullDecoder_c1a8_Pop_IndependentHeapType_ValueType_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_IndependentHeapType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_IndependentHeapType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2,
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_IndependentHeapType(
        this: *mut Self,
        expected_types: IndependentHeapType,
    ) -> ValueBase_FullValidationTag {
        let kCount: i32 = 1;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_IndependentHeapType_Lambda { this_: this, i: 0 };
        WasmFullDecoder_c1a8_Pop_IndependentHeapType_Lambda::call(
            &raw mut ValidateAndGetNextArg,
            expected_types.base.to_ValueType(),
        )
    }

    #[inline(always)]
    pub unsafe fn Pop_abbc(
        this: *mut Self,
        expected_types: IndependentValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: IndependentValueType,
        expected_types_4: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_4 {
        let kCount: i32 = 4;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_abbc_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_4 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_abbc_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_abbc_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_abbc_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_abbc_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_4.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_26c4(
        this: *mut Self,
        expected_types: IndependentValueType,
        expected_types_2: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_26c4_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_26c4_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_26c4_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_IndependentValueType_ValueType(
        this: *mut Self,
        expected_types: IndependentValueType,
        expected_types_2: ValueType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg =
            WasmFullDecoder_c1a8_Pop_IndependentValueType_ValueType_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_IndependentValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_IndependentValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2,
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_IndependentValueType(
        this: *mut Self,
        expected_types: IndependentValueType,
    ) -> ValueBase_FullValidationTag {
        let kCount: i32 = 1;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_IndependentValueType_Lambda { this_: this, i: 0 };
        WasmFullDecoder_c1a8_Pop_IndependentValueType_Lambda::call(
            &raw mut ValidateAndGetNextArg,
            expected_types.to_ValueType(),
        )
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_81ca(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentHeapType,
        expected_types_3: IndependentValueType,
        expected_types_4: ValueType,
        expected_types_5: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_5 {
        let kCount: i32 = 5;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_5 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_4),
                WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_5.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_f755(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentHeapType,
        expected_types_3: ValueType,
        expected_types_4: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_4 {
        let kCount: i32 = 4;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_4 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.base.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_3),
                WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_4.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_d8a0(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: IndependentValueType,
        expected_types_4: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_4 {
        let kCount: i32 = 4;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_4 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_4.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_4960(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_3 {
        let kCount: i32 = 3;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_4960_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_3 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_4960_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_4960_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_4960_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_ade2(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: ValueType,
        expected_types_4: IndependentValueType,
        expected_types_5: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_5 {
        let kCount: i32 = 5;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_5 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_3),
                WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_4.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_5.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_5db9(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: ValueType,
        expected_types_4: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_4 {
        let kCount: i32 = 4;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_4 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_3),
                WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_4.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_d999(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: ValueType,
        expected_types_4: ValueType,
    ) -> array_ValueBase_FullValidationTag_4 {
        let kCount: i32 = 4;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_4 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_3),
                WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_4),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_b48b(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
        expected_types_3: ValueType,
    ) -> array_ValueBase_FullValidationTag_3 {
        let kCount: i32 = 3;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_b48b_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_3 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_b48b_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_b48b_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_b48b_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_3),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_IndependentValueType(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg =
            WasmFullDecoder_c1a8_Pop_ValueType_IndependentValueType_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_IndependentValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types,
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_IndependentValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_260e(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: ValueType,
        expected_types_3: IndependentValueType,
    ) -> array_ValueBase_FullValidationTag_3 {
        let kCount: i32 = 3;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_260e_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_3 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_260e_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types),
                WasmFullDecoder_c1a8_Pop_ValueType_260e_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types_2),
                WasmFullDecoder_c1a8_Pop_ValueType_260e_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3.to_ValueType(),
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_ValueType_ValueType(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: ValueType,
        expected_types_3: ValueType,
    ) -> array_ValueBase_FullValidationTag_3 {
        let kCount: i32 = 3;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg =
            WasmFullDecoder_c1a8_Pop_ValueType_ValueType_ValueType_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_3 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_ValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types,
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_ValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2,
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_ValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_3,
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType_ValueType(
        this: *mut Self,
        expected_types: ValueType,
        expected_types_2: ValueType,
    ) -> array_ValueBase_FullValidationTag_2 {
        let kCount: i32 = 2;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_ValueType_Lambda { this_: this, i: 0 };
        array_ValueBase_FullValidationTag_2 {
            __elems_: [
                WasmFullDecoder_c1a8_Pop_ValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types,
                ),
                WasmFullDecoder_c1a8_Pop_ValueType_ValueType_Lambda::call(
                    &raw mut ValidateAndGetNextArg,
                    expected_types_2,
                ),
            ],
        }
    }

    #[inline(always)]
    pub unsafe fn Pop_ValueType(this: *mut Self, expected_types: ValueType) -> ValueBase_FullValidationTag {
        let kCount: i32 = 1;
        Self::EnsureStackArguments(this, kCount);
        // Note: Popping from the {FastZoneVector} does not invalidate the old (now
        // out-of-range) elements.
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, kCount as u32);
        let mut ValidateAndGetNextArg = WasmFullDecoder_c1a8_Pop_ValueType_Lambda { this_: this, i: 0 };
        WasmFullDecoder_c1a8_Pop_ValueType_Lambda::call(&raw mut ValidateAndGetNextArg, expected_types)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_152e_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_abbc_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_IndependentValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_IndependentValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_ValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_26c4_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_bb03_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_IndependentHeapType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_IndependentValueType_ValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_f019_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_0d19_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_IndependentHeapType_ValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_260e_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_ValueType_ValueType_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_c7a3_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_b48b_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFullDecoder_c1a8_Pop_ValueType_4960_Lambda {
    pub this_: *mut WasmFullDecoder_c1a8,
    pub i: i32,
}

impl WasmFullDecoder_c1a8_Pop_IndependentHeapType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_c7a3_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_bb03_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_152e_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_f019_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_IndependentHeapType_ValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_0d19_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_IndependentValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_26c4_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_abbc_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_IndependentValueType_ValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_81ca_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_f755_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_IndependentValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_4960_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_d8a0_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_b48b_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_5db9_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_ade2_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_d999_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_ValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_260e_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8_Pop_ValueType_ValueType_ValueType_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self, type_: ValueType) -> ValueBase_FullValidationTag {
        WasmFullDecoder_c1a8::ValidateStackValue(
            (*this).this_,
            (*this).i,
            *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_)
                .offset((*this).i as isize),
            type_,
        );
        *FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*(*this).this_).stack_).offset({
            let v_1 = (*this).i;
            (*this).i = v_1.wrapping_add(1);
            v_1
        } as isize)
    }
}

impl WasmFullDecoder_c1a8 {
    #[inline]
    pub unsafe fn PopPackedArray(
        this: *mut Self,
        operand_index: u32,
        expected_element_type: ValueType,
        access: WasmFullDecoder_c1a8_WasmArrayAccess,
    ) -> ValueBase_FullValidationTag {
        let array = Self::Pop(this);
        if array.type_.base.is_bottom() {
            return array;
        }
        // Inputs of type "none" are okay due to implicit upcasting. The stringref
        // spec doesn't say this explicitly yet, but it's consistent with the rest
        // of Wasm. (Of course such inputs will trap at runtime.) See:
        // https://github.com/WebAssembly/stringref/issues/66
        if array.type_.base.is_reference_to(generic_kind::kNone) {
            return array;
        }
        if !Decoder_FullValidationTag::validate || array.type_.base.has_index() {
            let ref_index: ModuleTypeIndex = array.type_.ref_index();
            if !Decoder_FullValidationTag::validate || WasmModule::has_array((*this).base.module_, ref_index) {
                let array_type = WasmModule::array_type((*this).base.module_, ref_index);
                if !Decoder_FullValidationTag::validate
                    || ((*array_type).element_type().op_eq(expected_element_type)
                        && (access == wasm_full_decoder_c1a8_wasm_array_access::kRead
                            || (*array_type).base.mutability()))
                {
                    return array;
                }
            }
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            string::ctor_0(t_3.p(), c"array of ".as_ptr(), rt::zeroed!(allocator_i8));
                            t_3.live()
                        },
                        if access == wasm_full_decoder_c1a8_wasm_array_access::kWrite {
                            c"mutable ".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                    );
                    t_2.live()
                },
                {
                    ValueTypeBase::name(t_4.p(), &raw const expected_element_type.base);
                    t_4.live()
                },
            );
            Self::PopTypeError(this, operand_index as i32, array, string::c_str(t_1.live()));
        }
        array
    }

    #[inline(always)]
    pub unsafe fn Drop_(this: *mut Self, mut count: i32) {
        let limit = (*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth;
        if FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            < limit.wrapping_add(count as u32)
        {
            // Pop what we can.
            count = count
                .min(FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_).wrapping_sub(limit)
                    as i32);
        }
        FastZoneVector_ValueBase_FullValidationTag::pop(&raw mut (*this).stack_, count as u32);
    }

    #[inline(always)]
    pub unsafe fn Drop__ValueBase_FullValidationTag_ref(this: *mut Self, p1: *const ValueBase_FullValidationTag) {
        Self::Drop_(this, 1);
    }

    // - If the current code is reachable, check if the current stack values are
    //   compatible with {merge} based on their number and types. If
    //   {strict_count}, check that #(stack elements) == {merge->arity}, otherwise
    //   #(stack elements) >= {merge->arity}.
    // - If the current code is unreachable, check if any values that may exist on
    //   top of the stack are compatible with {merge}. If {push_branch_values},
    //   push back to the stack values based on the type of {merge} (this is
    //   needed for conditional branches due to their typing rules, and
    //   fallthroughs so that the outer control finds the expected values on the
    //   stack). TODO(manoskouk): We expect the unreachable-code behavior to
    //   change, either due to relaxation of dead code verification, or the
    //   introduction of subtyping.
    #[inline(always)]
    pub unsafe fn TypeCheckStackAgainstMerge_0_0_0_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0 {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1 && actual >= arity {
            if (*FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_))
                .type_
                .op_eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::TypeCheckStackAgainstMerge_Slow_0_0_0_0(this, merge)
    }

    #[inline(always)]
    pub unsafe fn TypeCheckStackAgainstMerge_0_0_1_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0 {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1 && actual >= arity {
            if (*FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_))
                .type_
                .op_eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::TypeCheckStackAgainstMerge_Slow_0_0_1_0(this, merge)
    }

    #[inline(always)]
    pub unsafe fn TypeCheckStackAgainstMerge_0_1_0_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0 {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1 && actual >= arity {
            if (*FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_))
                .type_
                .op_eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::TypeCheckStackAgainstMerge_Slow_0_1_0_0(this, merge)
    }

    #[inline(always)]
    pub unsafe fn TypeCheckStackAgainstMerge_0_1_0_1(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0 {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1 && actual >= arity {
            if (*FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_))
                .type_
                .op_eq((*merge).vals.first.type_)
            {
                PcForErrors_1::set_pc_for_errors(
                    FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_) as *mut PcForErrors_1,
                    (*this).base.base.pc_,
                );
                return true;
            }
        }
        Self::TypeCheckStackAgainstMerge_Slow_0_1_0_1(this, merge)
    }

    #[inline(always)]
    pub unsafe fn TypeCheckStackAgainstMerge_1_0_2_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0 && actual == 0 {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1 && actual == arity {
            if (*FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_))
                .type_
                .op_eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::TypeCheckStackAgainstMerge_Slow_1_0_2_0(this, merge)
    }

    #[inline(always)]
    pub unsafe fn TypeCheckStackAgainstMerge_1_1_2_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0 && actual == 0 {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1 && actual == arity {
            if (*FastZoneVector_ValueBase_FullValidationTag::back(&raw mut (*this).stack_))
                .type_
                .op_eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::TypeCheckStackAgainstMerge_Slow_1_1_2_0(this, merge)
    }

    // Slow path for {TypeCheckStackAgainstMerge}.
    #[inline(never)]
    pub unsafe fn TypeCheckStackAgainstMerge_Slow_0_0_0_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"branch".as_ptr();
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if 0 == kConstantExpression as i32
            || !ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))
        {
            if actual < arity {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values: *mut ValueBase_FullValidationTag =
                FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                    .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val: *mut ValueBase_FullValidationTag = stack_values.offset(i as isize);
                let old: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(merge, i);
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*val).type_, (*old).type_, (*this).base.module_) {
                    {
                        rt::temp!(t_1, string);
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_4a62(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*old).type_.base);
                                t_1.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::Peek_i32(this, depth, i, (*Merge_ValueBase_FullValidationTag::op_index(merge, i as u32)).type_);
            i = i.wrapping_sub(1);
            depth = depth.wrapping_add(1);
        }
        !Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn TypeCheckStackAgainstMerge_Slow_0_0_1_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"return".as_ptr();
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if 0 == kConstantExpression as i32
            || !ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))
        {
            if actual < arity {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values: *mut ValueBase_FullValidationTag =
                FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                    .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val: *mut ValueBase_FullValidationTag = stack_values.offset(i as isize);
                let old: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(merge, i);
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*val).type_, (*old).type_, (*this).base.module_) {
                    {
                        rt::temp!(t_1, string);
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_4a62(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*old).type_.base);
                                t_1.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::Peek_i32(this, depth, i, (*Merge_ValueBase_FullValidationTag::op_index(merge, i as u32)).type_);
            i = i.wrapping_sub(1);
            depth = depth.wrapping_add(1);
        }
        !Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn TypeCheckStackAgainstMerge_Slow_0_1_0_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"branch".as_ptr();
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if 0 == kConstantExpression as i32
            || !ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))
        {
            if actual < arity {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values: *mut ValueBase_FullValidationTag =
                FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                    .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val: *mut ValueBase_FullValidationTag = stack_values.offset(i as isize);
                let old: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(merge, i);
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*val).type_, (*old).type_, (*this).base.module_) {
                    {
                        rt::temp!(t_1, string);
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_4a62(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*old).type_.base);
                                t_1.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::Peek_i32(this, depth, i, (*Merge_ValueBase_FullValidationTag::op_index(merge, i as u32)).type_);
            i = i.wrapping_sub(1);
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = Self::EnsureStackArguments(this, arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack_.EnsureMoreCapacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = Self::stack_value(this, arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if kWasmBottom.base.op_eq((*stack_base.offset(i as isize)).type_) {
                    (*stack_base.offset(i as isize)).type_ =
                        (*Merge_ValueBase_FullValidationTag::op_index(merge, i)).type_;
                }
                i = i.wrapping_add(1);
            }
        }
        !Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn TypeCheckStackAgainstMerge_Slow_0_1_0_1(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"branch".as_ptr();
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if 0 == kConstantExpression as i32
            || !ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))
        {
            if actual < arity {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values: *mut ValueBase_FullValidationTag =
                FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                    .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val: *mut ValueBase_FullValidationTag = stack_values.offset(i as isize);
                let old: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(merge, i);
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*val).type_, (*old).type_, (*this).base.module_) {
                    {
                        rt::temp!(t_1, string);
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_4a62(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*old).type_.base);
                                t_1.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
                // Upcast type on the stack to the target type of the label.
                (*val).type_ = (*old).type_;
                PcForErrors_1::set_pc_for_errors(val as *mut PcForErrors_1, (*this).base.base.pc_);
            }
            return true;
        }
        // Unreachable code validation starts here.
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::Peek_i32(this, depth, i, (*Merge_ValueBase_FullValidationTag::op_index(merge, i as u32)).type_);
            i = i.wrapping_sub(1);
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = Self::EnsureStackArguments(this, arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack_.EnsureMoreCapacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = Self::stack_value(this, arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if kWasmBottom.base.op_eq((*stack_base.offset(i as isize)).type_) {
                    (*stack_base.offset(i as isize)).type_ =
                        (*Merge_ValueBase_FullValidationTag::op_index(merge, i)).type_;
                    PcForErrors_1::set_pc_for_errors(
                        stack_base.offset(i as isize) as *mut PcForErrors_1,
                        (*this).base.base.pc_,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        !Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn TypeCheckStackAgainstMerge_Slow_1_0_2_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"fallthru".as_ptr();
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if 0 == kConstantExpression as i32
            || !ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))
        {
            if actual != arity {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values: *mut ValueBase_FullValidationTag =
                FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                    .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val: *mut ValueBase_FullValidationTag = stack_values.offset(i as isize);
                let old: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(merge, i);
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*val).type_, (*old).type_, (*this).base.module_) {
                    {
                        rt::temp!(t_1, string);
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_4a62(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*old).type_.base);
                                t_1.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if actual > arity {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                this as *mut WasmDecoder_FullValidationTag,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::Peek_i32(this, depth, i, (*Merge_ValueBase_FullValidationTag::op_index(merge, i as u32)).type_);
            i = i.wrapping_sub(1);
            depth = depth.wrapping_add(1);
        }
        !Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn TypeCheckStackAgainstMerge_Slow_1_1_2_0(
        this: *mut Self,
        merge: *mut Merge_ValueBase_FullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"fallthru".as_ptr();
        let arity = (*merge).arity;
        let actual: u32 = FastZoneVector_ValueBase_FullValidationTag::size(&raw const (*this).stack_)
            .wrapping_sub((*FastZoneVector_dae2::back(&raw mut (*this).control_)).stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if 0 == kConstantExpression as i32
            || !ControlBase_b6fb::unreachable(FastZoneVector_dae2::back(&raw mut (*this).control_))
        {
            if actual != arity {
                WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                    this as *mut WasmDecoder_FullValidationTag,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values: *mut ValueBase_FullValidationTag =
                FastZoneVector_ValueBase_FullValidationTag::end(&raw const (*this).stack_)
                    .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val: *mut ValueBase_FullValidationTag = stack_values.offset(i as isize);
                let old: *mut ValueBase_FullValidationTag = Merge_ValueBase_FullValidationTag::op_index(merge, i);
                if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*val).type_, (*old).type_, (*this).base.module_) {
                    {
                        rt::temp!(t_1, string);
                        rt::temp!(t_2, string);
                        WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_4a62(
                            this as *mut WasmDecoder_FullValidationTag,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            string::c_str({
                                ValueTypeBase::name(t_1.p(), &raw const (*old).type_.base);
                                t_1.live()
                            }),
                            string::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if actual > arity {
            WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_7013(
                this as *mut WasmDecoder_FullValidationTag,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::Peek_i32(this, depth, i, (*Merge_ValueBase_FullValidationTag::op_index(merge, i as u32)).type_);
            i = i.wrapping_sub(1);
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = Self::EnsureStackArguments(this, arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack_.EnsureMoreCapacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = Self::stack_value(this, arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if kWasmBottom.base.op_eq((*stack_base.offset(i as isize)).type_) {
                    (*stack_base.offset(i as isize)).type_ =
                        (*Merge_ValueBase_FullValidationTag::op_index(merge, i)).type_;
                }
                i = i.wrapping_add(1);
            }
        }
        !Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)
    }

    #[inline]
    pub unsafe fn DoReturn_0_1(this: *mut Self) -> bool {
        if !(!Decoder_FullValidationTag::validate
            || Self::TypeCheckStackAgainstMerge_0_0_1_0(
                this,
                &raw mut (*FastZoneVector_dae2::front(&raw mut (*this).control_)).end_merge,
            ))
        {
            return false;
        }
        if (*this).current_code_reachable_and_ok_ {}
        Self::EndControl(this);
        true
    }

    #[inline]
    pub unsafe fn DoReturn_1_2(this: *mut Self) -> bool {
        if !(!Decoder_FullValidationTag::validate
            || Self::TypeCheckStackAgainstMerge_1_0_2_0(
                this,
                &raw mut (*FastZoneVector_dae2::front(&raw mut (*this).control_)).end_merge,
            ))
        {
            return false;
        }
        if (*this).current_code_reachable_and_ok_ {}
        Self::EndControl(this);
        true
    }

    #[inline]
    pub unsafe fn FallThrough(this: *mut Self) {
        let c = FastZoneVector_dae2::back(&raw mut (*this).control_);
        if !(!Decoder_FullValidationTag::validate || Self::TypeCheckFallThru(this)) {
            return;
        }
        if (*this).current_code_reachable_and_ok_ {}
        if ControlBase_b6fb::reachable(c) {
            (*c).end_merge.reached = true;
        }
    }

    #[inline]
    pub unsafe fn TypeCheckOneArmedIf(this: *mut Self, c: *mut ControlBase_b6fb) -> bool {
        if (*c).end_merge.arity != (*c).start_merge.arity {
            WasmDecoder_FullValidationTag::DecodeError_const_u8_ptr_const_i8_ptr(
                this as *mut WasmDecoder_FullValidationTag,
                (*c).base.pc(),
                c"start-arity and end-arity of one-armed if must match".as_ptr(),
            );
            return false;
        }
        let mut i: u32 = 0;
        while i < (*c).start_merge.arity {
            let start: *mut ValueBase_FullValidationTag =
                Merge_ValueBase_FullValidationTag::op_index(&raw mut (*c).start_merge, i);
            let end: *mut ValueBase_FullValidationTag =
                Merge_ValueBase_FullValidationTag::op_index(&raw mut (*c).end_merge, i);
            if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr((*start).type_, (*end).type_, (*this).base.module_) {
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    WasmDecoder_FullValidationTag::DecodeError_const_i8_ptr_u32_ed15(
                        this as *mut WasmDecoder_FullValidationTag,
                        c"type error in merge[%u] (expected %s, got %s)".as_ptr(),
                        i,
                        string::c_str({
                            ValueTypeBase::name(t_1.p(), &raw const (*end).type_.base);
                            t_1.live()
                        }),
                        string::c_str({
                            ValueTypeBase::name(t_2.p(), &raw const (*start).type_.base);
                            t_2.live()
                        }),
                    );
                }
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    #[inline]
    pub unsafe fn TypeCheckFallThru(this: *mut Self) -> bool {
        Self::TypeCheckStackAgainstMerge_1_1_2_0(
            this,
            &raw mut (*FastZoneVector_dae2::back(&raw mut (*this).control_)).end_merge,
        )
    }

    // If the current code is reachable, check if the current stack values are
    // compatible with a jump to {c}, based on their number and types.
    // Otherwise, we have a polymorphic stack: check if any values that may exist
    // on top of the stack are compatible with {c}. If {push_branch_values},
    // push back to the stack values based on the type of {c} (this is needed for
    // conditional branches due to their typing rules, and fallthroughs so that
    // the outer control finds enough values on the stack).
    #[inline]
    pub unsafe fn TypeCheckBranch_0_0(this: *mut Self, c: *mut ControlBase_b6fb) -> bool {
        Self::TypeCheckStackAgainstMerge_0_0_0_0(this, ControlBase_b6fb::br_merge(c))
    }

    #[inline]
    pub unsafe fn TypeCheckBranch_1_0(this: *mut Self, c: *mut ControlBase_b6fb) -> bool {
        Self::TypeCheckStackAgainstMerge_0_1_0_0(this, ControlBase_b6fb::br_merge(c))
    }

    #[inline]
    pub unsafe fn TypeCheckBranch_1_1(this: *mut Self, c: *mut ControlBase_b6fb) -> bool {
        Self::TypeCheckStackAgainstMerge_0_1_0_1(this, ControlBase_b6fb::br_merge(c))
    }

    #[inline]
    pub unsafe fn onFirstError(this: *mut Self) {
        (*this).base.base.end_ = (*this).base.base.pc_;
        (*this).current_code_reachable_and_ok_ = false;
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c" !%s\n".as_ptr(), rt::va!(string::c_str(WasmError::message(&raw const (*this).base.base.error_))));
        }
        // Cannot use CALL_INTERFACE_* macros because we emitted an error.
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator(this: *mut Self, opcode: WasmOpcode, sig: *const FunctionSig) -> i32 {
        if FunctionSig::parameter_count(sig) == 1 {
            Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
                this,
                opcode,
                FunctionSig::GetReturn(sig, 0),
                FunctionSig::GetParam(sig, 0),
            )
        } else {
            let ret_: ValueType = if FunctionSig::return_count(sig) == 0 {
                kWasmVoid.base.to_ValueType()
            } else {
                FunctionSig::GetReturn(sig, 0)
            };
            Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
                this,
                opcode,
                ret_,
                FunctionSig::GetParam(sig, 0),
                FunctionSig::GetParam(sig, 1),
            )
        }
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
        this: *mut Self,
        opcode: WasmOpcode,
        return_type: ValueType,
        arg_type: ValueType,
    ) -> i32 {
        let val = Self::Pop_ValueType(this, arg_type);
        let ret_ = Self::Push(this, return_type);
        if (*this).current_code_reachable_and_ok_ {}
        1
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
        this: *mut Self,
        opcode: WasmOpcode,
        return_type: ValueType,
        lhs_type: ValueType,
        rhs_type: ValueType,
    ) -> i32 {
        let mut parts = Self::Pop_ValueType_ValueType(this, lhs_type, rhs_type);
        let lval: *mut ValueBase_FullValidationTag = get_0_ValueBase_FullValidationTag_2(&raw mut parts);
        let rval: *mut ValueBase_FullValidationTag = get_1_ValueBase_FullValidationTag_2(&raw mut parts);
        let ret_: *mut ValueBase_FullValidationTag = if kWasmVoid.base.op_eq(return_type) {
            std::ptr::null_mut::<ValueBase_FullValidationTag>()
        } else {
            Self::Push(this, return_type)
        };
        if (*this).current_code_reachable_and_ok_ {}
        1
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_d_d(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF64.to_ValueType(),
            kWasmF64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_d_dd(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmF64.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmF64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_d_f(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF64.to_ValueType(),
            kWasmF32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_d_i(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF64.to_ValueType(),
            kWasmI32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_d_l(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF64.to_ValueType(),
            kWasmI64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_f_d(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_f_f(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF32.to_ValueType(),
            kWasmF32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_f_ff(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmF32.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_f_i(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF32.to_ValueType(),
            kWasmI32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_f_l(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmF32.to_ValueType(),
            kWasmI64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_d(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmF64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_dd(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmF64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_f(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmF32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_ff(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_i(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmI32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_ii(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_l(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_i_ll(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmI64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_l_d(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI64.to_ValueType(),
            kWasmF64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_l_f(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_l_i(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI64.to_ValueType(),
            kWasmI32.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_l_l(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType(
            this,
            opcode,
            kWasmI64.to_ValueType(),
            kWasmI64.to_ValueType(),
        )
    }

    #[inline]
    pub unsafe fn BuildSimpleOperator_l_ll(this: *mut Self, opcode: WasmOpcode) -> i32 {
        Self::BuildSimpleOperator_WasmOpcode_ValueType_ValueType_ValueType(
            this,
            opcode,
            kWasmI64.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmI64.to_ValueType(),
        )
    }

    pub const validate: Decoder_FullValidationTag = Decoder_FullValidationTag { _empty: 0 };
}
