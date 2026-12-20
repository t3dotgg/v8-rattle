// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder-impl.h

use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::array::{__Cr_array_fn_256_99ded, get_548};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::FatalNoSecurityImpact;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::VectorOf_265;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{ElementSizeLog2Of, MachineType};
use crate::src::codegen::signature::Signature;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag};
use crate::src::wasm::function_body_decoder::{CheckHardwareSupportsSimd, FunctionBody, load_transformation_kind};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, FastZoneVector, FieldImmediate, MemoryAccessImmediate, MemoryAccessImmediate_Kind,
    MemoryOrderImmediate, SimdLaneImmediate, StructIndexImmediate, ValueBase_FullValidationTag, WasmDecoder,
    WasmFullDecoder, WasmFullDecoder_DecodeFunctionBody_Lambda, WasmFullDecoder_TraceLine, WasmFullDecoder_vtable,
    kControlBlock, kReachable, wasm_ControlBase_6524d, wasm_Merge_Union_1366_53d41, wasm_validate_95d5a,
};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    LoadType, StoreType, ValueType, ValueTypeBase, generic_kind, kWasmAnyRef, kWasmBottom, kWasmEqRef, kWasmEqRef_,
    kWasmF32, kWasmF64, kWasmI16, kWasmI32, kWasmI64, kWasmI8, kWasmS128, kWasmSharedAnyRef, kWasmSharedEqRef_,
    kWasmWaitqueueRef, ref_type_kind,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmMemory, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kAtomicPrefix, kExprArrayAtomicAdd, kExprArrayAtomicAnd, kExprArrayAtomicCompareExchange,
    kExprArrayAtomicExchange, kExprArrayAtomicGet, kExprArrayAtomicGetS, kExprArrayAtomicGetU, kExprArrayAtomicOr,
    kExprArrayAtomicSet, kExprArrayAtomicSub, kExprArrayAtomicXor, kExprArrayWait, kExprAtomicFence, kExprAtomicNotify,
    kExprF16x8Abs, kExprF16x8Add, kExprF16x8Ceil, kExprF16x8DemoteF32x4Zero, kExprF16x8DemoteF64x2Zero, kExprF16x8Div,
    kExprF16x8Eq, kExprF16x8ExtractLane, kExprF16x8Floor, kExprF16x8Ge, kExprF16x8Gt, kExprF16x8Le, kExprF16x8Lt,
    kExprF16x8Max, kExprF16x8Min, kExprF16x8Mul, kExprF16x8Ne, kExprF16x8NearestInt, kExprF16x8Neg, kExprF16x8Pmax,
    kExprF16x8Pmin, kExprF16x8Qfma, kExprF16x8Qfms, kExprF16x8ReplaceLane, kExprF16x8SConvertI16x8, kExprF16x8Splat,
    kExprF16x8Sqrt, kExprF16x8Sub, kExprF16x8Trunc, kExprF16x8UConvertI16x8, kExprF32x4ExtractLane,
    kExprF32x4PromoteLowF16x8, kExprF32x4ReplaceLane, kExprF64x2ExtractLane, kExprF64x2ReplaceLane,
    kExprI16x8ExtractLaneS, kExprI16x8ExtractLaneU, kExprI16x8ReplaceLane, kExprI16x8SConvertF16x8,
    kExprI16x8UConvertF16x8, kExprI32AtomicAdd, kExprI32AtomicAdd16U, kExprI32AtomicAdd8U, kExprI32AtomicAnd,
    kExprI32AtomicAnd16U, kExprI32AtomicAnd8U, kExprI32AtomicCompareExchange, kExprI32AtomicCompareExchange16U,
    kExprI32AtomicCompareExchange8U, kExprI32AtomicExchange, kExprI32AtomicExchange16U, kExprI32AtomicExchange8U,
    kExprI32AtomicLoad, kExprI32AtomicLoad16U, kExprI32AtomicLoad8U, kExprI32AtomicOr, kExprI32AtomicOr16U,
    kExprI32AtomicOr8U, kExprI32AtomicStore, kExprI32AtomicStore16U, kExprI32AtomicStore8U, kExprI32AtomicSub,
    kExprI32AtomicSub16U, kExprI32AtomicSub8U, kExprI32AtomicWait, kExprI32AtomicXor, kExprI32AtomicXor16U,
    kExprI32AtomicXor8U, kExprI32Const, kExprI32x4ExtractLane, kExprI32x4ReplaceLane, kExprI64AtomicAdd,
    kExprI64AtomicAdd16U, kExprI64AtomicAdd32U, kExprI64AtomicAdd8U, kExprI64AtomicAnd, kExprI64AtomicAnd16U,
    kExprI64AtomicAnd32U, kExprI64AtomicAnd8U, kExprI64AtomicCompareExchange, kExprI64AtomicCompareExchange16U,
    kExprI64AtomicCompareExchange32U, kExprI64AtomicCompareExchange8U, kExprI64AtomicExchange,
    kExprI64AtomicExchange16U, kExprI64AtomicExchange32U, kExprI64AtomicExchange8U, kExprI64AtomicLoad,
    kExprI64AtomicLoad16U, kExprI64AtomicLoad32U, kExprI64AtomicLoad8U, kExprI64AtomicOr, kExprI64AtomicOr16U,
    kExprI64AtomicOr32U, kExprI64AtomicOr8U, kExprI64AtomicStore, kExprI64AtomicStore16U, kExprI64AtomicStore32U,
    kExprI64AtomicStore8U, kExprI64AtomicSub, kExprI64AtomicSub16U, kExprI64AtomicSub32U, kExprI64AtomicSub8U,
    kExprI64AtomicWait, kExprI64AtomicXor, kExprI64AtomicXor16U, kExprI64AtomicXor32U, kExprI64AtomicXor8U,
    kExprI64x2ExtractLane, kExprI64x2ReplaceLane, kExprI8x16ExtractLaneS, kExprI8x16ExtractLaneU,
    kExprI8x16ReplaceLane, kExprI8x16Shuffle, kExprLocalGet, kExprPause, kExprPublish, kExprS128Const,
    kExprS128Load16Lane, kExprS128Load16Splat, kExprS128Load16x4S, kExprS128Load16x4U, kExprS128Load32Lane,
    kExprS128Load32Splat, kExprS128Load32Zero, kExprS128Load32x2S, kExprS128Load32x2U, kExprS128Load64Lane,
    kExprS128Load64Splat, kExprS128Load64Zero, kExprS128Load8Lane, kExprS128Load8Splat, kExprS128Load8x8S,
    kExprS128Load8x8U, kExprS128LoadMem, kExprS128Store16Lane, kExprS128Store32Lane, kExprS128Store64Lane,
    kExprS128Store8Lane, kExprS128StoreMem, kExprStructAtomicAdd, kExprStructAtomicAnd,
    kExprStructAtomicCompareExchange, kExprStructAtomicExchange, kExprStructAtomicGet, kExprStructAtomicGetS,
    kExprStructAtomicGetU, kExprStructAtomicOr, kExprStructAtomicSet, kExprStructAtomicSub, kExprStructAtomicXor,
    kExprStructWait, kExprWaitqueueNew, kExprWaitqueueNotify,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_subtyping::IsSubtypeOf_ValueType_ValueType_WasmModule_ptr;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    EmptyInterfaceBase_PublishTrackingInterface, PublishTrackingInterface,
};

impl rt::Destroy for WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>) {
        <WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::wasm_dtor_a053c(this)
    }
}

pub static WasmFullDecoder_c1a8_VTABLE: rt::Const<(
    rt::VTable<WasmFullDecoder_vtable<Decoder_FullValidationTag, PublishTrackingInterface>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmFullDecoder_vtable::<
        Decoder_FullValidationTag,
        PublishTrackingInterface,
        0,
        ValueBase_FullValidationTag,
        wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
    > {
        destroy: <WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::wasm_dtor_a053c,
        delete: |p0| unsafe {
            <WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::wasm_dtor_a053c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        onFirstError: <WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::wasm_onFirstError_b9073,
        _of: std::marker::PhantomData,
    },
},));

impl WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface> {
    #[inline]
    pub unsafe fn wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_cda61(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        enabled: WasmEnabledFeatures,
        detected: *mut WasmDetectedFeatures,
        body: *const FunctionBody,
    ) {
        <WasmDecoder<Decoder_FullValidationTag>>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_75e10(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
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
        (*this).stack_ = FastZoneVector::<ValueBase_FullValidationTag>::wasm_new_i32_Zone_ptr_75d19(16, zone);
        (*this).locals_initializers_stack_ = FastZoneVector::<u32>::new();
        (*this).control_ =
            FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::wasm_new_i32_Zone_ptr_75d19(
                16, zone,
            );
        (*this).current_code_reachable_and_ok_ = true;
        (*this).has_nondefaultable_locals_ = true;
        (*this).current_catch_ = -1;
    }

    #[inline]
    pub unsafe fn wasm_dtor_a053c(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmFullDecoder_c1a8_VTABLE.0.0.slots as *const rt::Table;
        FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::Reset(
            &raw mut (*this).control_,
            (*this).base.zone_,
        );
        FastZoneVector::<ValueBase_FullValidationTag>::Reset(&raw mut (*this).stack_, (*this).base.zone_);
        FastZoneVector::<u32>::Reset(&raw mut (*this).locals_initializers_stack_, (*this).base.zone_);
        <WasmDecoder<Decoder_FullValidationTag>>::wasm_dtor_d87e2(this as *mut WasmDecoder<Decoder_FullValidationTag>);
    }

    #[inline]
    pub unsafe fn wasm_Decode_92239(this: *mut Self) {
        (*this).locals_offset_ = Decoder::pc_offset(this as *const Decoder);
        let locals_length = <WasmDecoder<Decoder_FullValidationTag>>::wasm_DecodeLocals_u8_ptr_7ae77(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
            Decoder::pc(this as *const Decoder),
        );
        if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
            Self::TraceFailed(this);
            return;
        }
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        let mut non_defaultable: i32 = 0;
        let params_count = Signature::<ValueType>::parameter_count((*this).base.sig_) as u32;
        let mut index = params_count;
        while index
            < <WasmDecoder<Decoder_FullValidationTag>>::num_locals(
                this as *const WasmDecoder<Decoder_FullValidationTag>,
            )
        {
            if !<WasmDecoder<Decoder_FullValidationTag>>::local_type(
                this as *const WasmDecoder<Decoder_FullValidationTag>,
                index,
            )
            .base
            .is_defaultable()
            {
                non_defaultable = non_defaultable.wrapping_add(1);
            }
            // We need this because reference locals are initialized with null, and
            // later we run a lowering step for null based on {detected_}.
            if <WasmDecoder<Decoder_FullValidationTag>>::local_type(
                this as *const WasmDecoder<Decoder_FullValidationTag>,
                index,
            )
            .base
            .is_ref()
            {
                WasmDetectedFeatures::add_reftypes((*this).base.detected_);
            }
            index = index.wrapping_add(1);
        }
        Self::InitializeInitializedLocalsTracking(this, non_defaultable);
        // Cannot use CALL_INTERFACE_* macros because control is empty.
        Self::wasm_DecodeFunctionBody_22cf7(this);
        // Decoding can fail even without validation, e.g. due to missing Liftoff
        // support.
        if Decoder::failed(this as *const Decoder) {
            Self::TraceFailed(this);
            return;
        }
        if !(!Decoder_FullValidationTag::validate
            || FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::empty(
                &raw const (*this).control_,
            ))
        {
            if FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::size(&raw const (*this).control_)
                > 1
            {
                <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_u8_ptr_i8_ptr_2013(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::back(
                        &raw mut (*this).control_,
                    ))
                    .base
                    .pc(),
                    c"unterminated control structure".as_ptr(),
                );
            } else {
                <WasmDecoder<Decoder_FullValidationTag>>::DecodeError(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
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
    pub unsafe fn wasm_DecodeFunctionBody_22cf7(this: *mut Self) {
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
        FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::wasm_EnsureMoreCapacity_i32_Zone_ptr_fc3ad(&raw mut (*this).control_, 1, (*this).base.zone_);
        FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::wasm_emplace_back_Zone_ptr_ref_ControlKind_ref_u32_ref_u32_ref_u8_53ceb(&raw mut (*this).control_, (*this).base.zone_, kControlBlock, kStackDepth, kInitStackDepth, (*this).base.base.pc_, kReachable);
        let c = FastZoneVector::<wasm_ControlBase_6524d<ValueBase_FullValidationTag>>::back(&raw mut (*this).control_);
        Self::InitMerge_mutrtcvoid::<wasm_Merge_Union_1366_53d41<ValueBase_FullValidationTag>>(
            this,
            &raw mut (*c).start_merge,
            0,
            std::ptr::null_mut::<rt::c_void>(),
        );
        Self::wasm_InitMerge_Merge_ValueBase_FullValidationTag_ptr_u32_Lambd_86a33(
            this,
            &raw mut (*c).end_merge,
            Signature::<ValueType>::return_count((*this).base.sig_) as u32,
            WasmFullDecoder_DecodeFunctionBody_Lambda::<
                Decoder_FullValidationTag,
                PublishTrackingInterface,
                ValueBase_FullValidationTag,
                wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if (*(*this).base.current_inst_trace_).first == 0 {
            // Decode the function body.
            while (*this).base.base.pc_ < (*this).base.base.end_ {
                // Most operations only grow the stack by at least one element (unary
                // and binary operations, local.get, constants, ...). Thus check that
                // there is enough space for those operations centrally, and avoid any
                // bounds checks in those operations.
                FastZoneVector::<ValueBase_FullValidationTag>::wasm_EnsureMoreCapacity_i32_Zone_ptr_fc3ad(
                    &raw mut (*this).stack_,
                    1,
                    (*this).base.zone_,
                );
                let first_byte = *(*this).base.base.pc_;
                let opcode = first_byte as WasmOpcode;
                // Allowing two of the most common decoding functions to get inlined
                // appears to be the sweet spot.
                // Handling _all_ opcodes via a giant switch-statement has been tried
                // and found to be slower than calling through the handler table.
                let len: i32 = if opcode == kExprLocalGet {
                    Self::DecodeLocalGet_WasmFullDecoder_c1a8_ptr(this, opcode)
                } else if opcode == kExprI32Const {
                    Self::DecodeI32Const_WasmFullDecoder_c1a8_ptr(this, opcode)
                } else {
                    let handler = Self::wasm_GetOpcodeHandler_u8_fcf7d(this, first_byte);
                    rt::known(handler)(this, opcode)
                };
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
                    (*this).base.current_inst_trace_ = (*this).base.current_inst_trace_.add(1);
                }
                // Most operations only grow the stack by at least one element (unary
                // and binary operations, local.get, constants, ...). Thus check that
                // there is enough space for those operations centrally, and avoid any
                // bounds checks in those operations.
                FastZoneVector::<ValueBase_FullValidationTag>::wasm_EnsureMoreCapacity_i32_Zone_ptr_fc3ad(
                    &raw mut (*this).stack_,
                    1,
                    (*this).base.zone_,
                );
                let first_byte = *(*this).base.base.pc_;
                let opcode = first_byte as WasmOpcode;
                let handler = Self::wasm_GetOpcodeHandler_u8_fcf7d(this, first_byte);
                let len: i32 = rt::known(handler)(this, opcode);
                (*this).base.base.pc_ = (*this).base.base.pc_.offset(len as isize);
            }
        }
        // Even without validation, compilation could fail because of bailouts,
        // e.g., unsupported operations in Liftoff or the decoder for Wasm-in-JS
        // inlining. In those cases, {pc_} did not necessarily advance until {end_}.
        if (*this).base.base.pc_ != (*this).base.base.end_ {
            // `DecodeError` is only available when validating, hence this guard.
            <WasmDecoder<Decoder_FullValidationTag>>::DecodeError(
                this as *mut WasmDecoder<Decoder_FullValidationTag>,
                c"Beyond end of code".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn DecodeNop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeNopImpl_TraceLine_ptr_WasmOpcode_43007(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeNopForTestingUnsupportedInLiftoff(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeNopForTestingUnsupportedInLiftoffImpl_TraceLine_ptr_WasmOpcode_893fd(
            decoder,
            &raw mut trace_msg,
            opcode,
        )
    }

    #[inline]
    pub unsafe fn DecodeF32Abs(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32AbsImpl_TraceLine_ptr_WasmOpcode_cc0eb(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32AddImpl_TraceLine_ptr_WasmOpcode_6e035(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Ceil(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32CeilImpl_TraceLine_ptr_WasmOpcode_16a45(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32ConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32ConvertF64Impl_TraceLine_ptr_WasmOpcode_f99fd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32CopySign(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32CopySignImpl_TraceLine_ptr_WasmOpcode_76e5d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Div(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32DivImpl_TraceLine_ptr_WasmOpcode_d16dd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32EqImpl_TraceLine_ptr_WasmOpcode_f7ccd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Floor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32FloorImpl_TraceLine_ptr_WasmOpcode_fca49(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Ge(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32GeImpl_TraceLine_ptr_WasmOpcode_13117(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Gt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32GtImpl_TraceLine_ptr_WasmOpcode_a6ba9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Le(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32LeImpl_TraceLine_ptr_WasmOpcode_3fce9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Lt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32LtImpl_TraceLine_ptr_WasmOpcode_bfcad(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Max(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32MaxImpl_TraceLine_ptr_WasmOpcode_e3ae7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Min(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32MinImpl_TraceLine_ptr_WasmOpcode_78dc9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32MulImpl_TraceLine_ptr_WasmOpcode_8a9fb(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32NeImpl_TraceLine_ptr_WasmOpcode_cd571(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32NearestInt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32NearestIntImpl_TraceLine_ptr_WasmOpcode_040e1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Neg(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32NegImpl_TraceLine_ptr_WasmOpcode_f66d7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32ReinterpretI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32ReinterpretI32Impl_TraceLine_ptr_WasmOpcode_8b6fd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32SConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32SConvertI32Impl_TraceLine_ptr_WasmOpcode_61e4d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32SConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32SConvertI64Impl_TraceLine_ptr_WasmOpcode_9ab83(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Sqrt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32SqrtImpl_TraceLine_ptr_WasmOpcode_938ed(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32SubImpl_TraceLine_ptr_WasmOpcode_9a5f7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Trunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32TruncImpl_TraceLine_ptr_WasmOpcode_cd9cf(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32UConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32UConvertI32Impl_TraceLine_ptr_WasmOpcode_bff4b(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32UConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32UConvertI64Impl_TraceLine_ptr_WasmOpcode_080f3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Abs(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64AbsImpl_TraceLine_ptr_WasmOpcode_312d9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64AddImpl_TraceLine_ptr_WasmOpcode_33f75(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Ceil(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64CeilImpl_TraceLine_ptr_WasmOpcode_712d5(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64ConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64ConvertF32Impl_TraceLine_ptr_WasmOpcode_333b5(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64CopySign(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64CopySignImpl_TraceLine_ptr_WasmOpcode_2ca17(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Div(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64DivImpl_TraceLine_ptr_WasmOpcode_01f7b(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64EqImpl_TraceLine_ptr_WasmOpcode_64951(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Floor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64FloorImpl_TraceLine_ptr_WasmOpcode_6fe6d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Ge(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64GeImpl_TraceLine_ptr_WasmOpcode_008d1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Gt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64GtImpl_TraceLine_ptr_WasmOpcode_83b6d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Le(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64LeImpl_TraceLine_ptr_WasmOpcode_9be2d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Lt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64LtImpl_TraceLine_ptr_WasmOpcode_4c827(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Max(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64MaxImpl_TraceLine_ptr_WasmOpcode_fa3a3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Min(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64MinImpl_TraceLine_ptr_WasmOpcode_ee6f1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64MulImpl_TraceLine_ptr_WasmOpcode_ee663(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64NeImpl_TraceLine_ptr_WasmOpcode_d684d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64NearestInt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64NearestIntImpl_TraceLine_ptr_WasmOpcode_72943(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Neg(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64NegImpl_TraceLine_ptr_WasmOpcode_8f4c9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64ReinterpretI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64ReinterpretI64Impl_TraceLine_ptr_WasmOpcode_76373(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64SConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64SConvertI32Impl_TraceLine_ptr_WasmOpcode_3e671(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64SConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64SConvertI64Impl_TraceLine_ptr_WasmOpcode_25da7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Sqrt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64SqrtImpl_TraceLine_ptr_WasmOpcode_870fd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64SubImpl_TraceLine_ptr_WasmOpcode_d77a3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Trunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64TruncImpl_TraceLine_ptr_WasmOpcode_61655(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64UConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64UConvertI32Impl_TraceLine_ptr_WasmOpcode_cabef(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64UConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64UConvertI64Impl_TraceLine_ptr_WasmOpcode_9be97(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32And(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32AndImpl_TraceLine_ptr_WasmOpcode_726b1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Clz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ClzImpl_TraceLine_ptr_WasmOpcode_1c1f7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32ConvertI64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ConvertI64Impl_TraceLine_ptr_WasmOpcode_f9e41(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Ctz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32CtzImpl_TraceLine_ptr_WasmOpcode_e9167(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32DivS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32DivSImpl_TraceLine_ptr_WasmOpcode_54535(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32DivU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32DivUImpl_TraceLine_ptr_WasmOpcode_05373(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32EqImpl_TraceLine_ptr_WasmOpcode_17689(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Eqz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32EqzImpl_TraceLine_ptr_WasmOpcode_56737(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32GeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32GeSImpl_TraceLine_ptr_WasmOpcode_7e0ff(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32GeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32GeUImpl_TraceLine_ptr_WasmOpcode_01e8b(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32GtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32GtSImpl_TraceLine_ptr_WasmOpcode_1435f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32GtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32GtUImpl_TraceLine_ptr_WasmOpcode_4e6bf(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Ior(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32IorImpl_TraceLine_ptr_WasmOpcode_c4cc3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32LeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32LeSImpl_TraceLine_ptr_WasmOpcode_7b079(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32LeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32LeUImpl_TraceLine_ptr_WasmOpcode_35fc1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32LtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32LtSImpl_TraceLine_ptr_WasmOpcode_eb4f7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32LtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32LtUImpl_TraceLine_ptr_WasmOpcode_df7e7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32NeImpl_TraceLine_ptr_WasmOpcode_f82d7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Popcnt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32PopcntImpl_TraceLine_ptr_WasmOpcode_eaebd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32ReinterpretF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ReinterpretF32Impl_TraceLine_ptr_WasmOpcode_1ffc1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32RemS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32RemSImpl_TraceLine_ptr_WasmOpcode_a5719(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32RemU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32RemUImpl_TraceLine_ptr_WasmOpcode_d70a5(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Rol(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32RolImpl_TraceLine_ptr_WasmOpcode_0f81f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Ror(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32RorImpl_TraceLine_ptr_WasmOpcode_43849(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32SConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32SConvertF32Impl_TraceLine_ptr_WasmOpcode_c1ba9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32SConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32SConvertF64Impl_TraceLine_ptr_WasmOpcode_57aed(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Shl(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ShlImpl_TraceLine_ptr_WasmOpcode_3a2ab(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32ShrS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ShrSImpl_TraceLine_ptr_WasmOpcode_c6533(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32ShrU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ShrUImpl_TraceLine_ptr_WasmOpcode_3149d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32UConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32UConvertF32Impl_TraceLine_ptr_WasmOpcode_f9b07(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32UConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32UConvertF64Impl_TraceLine_ptr_WasmOpcode_83755(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Xor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32XorImpl_TraceLine_ptr_WasmOpcode_7c1c7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64And(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64AndImpl_TraceLine_ptr_WasmOpcode_91e77(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Clz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64ClzImpl_TraceLine_ptr_WasmOpcode_74167(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Ctz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64CtzImpl_TraceLine_ptr_WasmOpcode_42597(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64DivS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64DivSImpl_TraceLine_ptr_WasmOpcode_521f3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64DivU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64DivUImpl_TraceLine_ptr_WasmOpcode_14a87(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64EqImpl_TraceLine_ptr_WasmOpcode_81ec1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Eqz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64EqzImpl_TraceLine_ptr_WasmOpcode_32bd1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64GeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64GeSImpl_TraceLine_ptr_WasmOpcode_bade9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64GeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64GeUImpl_TraceLine_ptr_WasmOpcode_a05d3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64GtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64GtSImpl_TraceLine_ptr_WasmOpcode_91887(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64GtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64GtUImpl_TraceLine_ptr_WasmOpcode_0c9e1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Ior(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64IorImpl_TraceLine_ptr_WasmOpcode_aea85(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64LeS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64LeSImpl_TraceLine_ptr_WasmOpcode_f83a7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64LeU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64LeUImpl_TraceLine_ptr_WasmOpcode_0b9d1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64LtS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64LtSImpl_TraceLine_ptr_WasmOpcode_ad68b(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64LtU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64LtUImpl_TraceLine_ptr_WasmOpcode_478bd(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64NeImpl_TraceLine_ptr_WasmOpcode_de25f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Popcnt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64PopcntImpl_TraceLine_ptr_WasmOpcode_09c47(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64ReinterpretF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64ReinterpretF64Impl_TraceLine_ptr_WasmOpcode_55451(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64RemS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64RemSImpl_TraceLine_ptr_WasmOpcode_d3bd3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64RemU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64RemUImpl_TraceLine_ptr_WasmOpcode_4f8a1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Rol(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64RolImpl_TraceLine_ptr_WasmOpcode_de8c7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Ror(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64RorImpl_TraceLine_ptr_WasmOpcode_54b9f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64SConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64SConvertF32Impl_TraceLine_ptr_WasmOpcode_1f60f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64SConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64SConvertF64Impl_TraceLine_ptr_WasmOpcode_ecc63(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64SConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64SConvertI32Impl_TraceLine_ptr_WasmOpcode_95135(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Shl(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64ShlImpl_TraceLine_ptr_WasmOpcode_46da1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64ShrS(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64ShrSImpl_TraceLine_ptr_WasmOpcode_11087(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64ShrU(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64ShrUImpl_TraceLine_ptr_WasmOpcode_266f5(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64UConvertF32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64UConvertF32Impl_TraceLine_ptr_WasmOpcode_eb89d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64UConvertF64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64UConvertF64Impl_TraceLine_ptr_WasmOpcode_c7fad(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64UConvertI32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64UConvertI32Impl_TraceLine_ptr_WasmOpcode_86b41(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Xor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64XorImpl_TraceLine_ptr_WasmOpcode_d95c3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Add_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32AddImpl_TraceLine_ptr_WasmOpcode_dcca3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Mul_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32MulImpl_TraceLine_ptr_WasmOpcode_caf47(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Sub_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32SubImpl_TraceLine_ptr_WasmOpcode_7d445(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Add_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64AddImpl_TraceLine_ptr_WasmOpcode_66757(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Mul_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64MulImpl_TraceLine_ptr_WasmOpcode_01525(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Sub_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64SubImpl_TraceLine_ptr_WasmOpcode_5fc51(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeBlock(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeBlockImpl_TraceLine_ptr_WasmOpcode_66e03(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeRethrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeRethrowImpl_TraceLine_ptr_WasmOpcode_5b579(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeThrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeThrowImpl_TraceLine_ptr_WasmOpcode_ae4ed(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeTry(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeTryImpl_TraceLine_ptr_WasmOpcode_2d7e9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeCatch(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeCatchImpl_TraceLine_ptr_WasmOpcode_5e6bf(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeDelegate(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeDelegateImpl_TraceLine_ptr_WasmOpcode_0e35f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeCatchAll(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeCatchAllImpl_TraceLine_ptr_WasmOpcode_d9fd9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeTryTable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeTryTableImpl_TraceLine_ptr_WasmOpcode_d80cb(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeThrowRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeThrowRefImpl_TraceLine_ptr_WasmOpcode_35253(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeBrOnNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeBrOnNullImpl_TraceLine_ptr_WasmOpcode_adfd7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeBrOnNonNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeBrOnNonNullImpl_TraceLine_ptr_WasmOpcode_aa367(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeLoop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeLoopImpl_TraceLine_ptr_WasmOpcode_1d8eb(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeIf(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeIfImpl_TraceLine_ptr_WasmOpcode_dd803(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeElse(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeElseImpl_TraceLine_ptr_WasmOpcode_ddb0f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeEnd_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeEndImpl_TraceLine_ptr_WasmOpcode_50ba7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSelect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSelectImpl_TraceLine_ptr_WasmOpcode_ebcc1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSelectWithType(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSelectWithTypeImpl_TraceLine_ptr_WasmOpcode_7a2e1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeBr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeBrImpl_TraceLine_ptr_WasmOpcode_fa7b1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeBrIf(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeBrIfImpl_TraceLine_ptr_WasmOpcode_a9269(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeBrTable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeBrTableImpl_TraceLine_ptr_WasmOpcode_a1f59(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeReturn(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeReturnImpl_TraceLine_ptr_WasmOpcode_a2c5f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeUnreachable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeUnreachableImpl_TraceLine_ptr_WasmOpcode_2263b(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI32Const_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI32ConstImpl_TraceLine_ptr_WasmOpcode_197c3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeI64Const_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeI64ConstImpl_TraceLine_ptr_WasmOpcode_b6d79(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF32Const_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF32ConstImpl_TraceLine_ptr_WasmOpcode_bbd09(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeF64Const_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeF64ConstImpl_TraceLine_ptr_WasmOpcode_bd709(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeRefNull_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeRefNullImpl_TraceLine_ptr_WasmOpcode_8c56f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeRefIsNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeRefIsNullImpl_TraceLine_ptr_WasmOpcode_3b399(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeRefFunc_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeRefFuncImpl_TraceLine_ptr_WasmOpcode_9fe01(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeRefAsNonNull(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeRefAsNonNullImpl_TraceLine_ptr_WasmOpcode_246f3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn DecodeLocalGet_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeLocalGetImpl_TraceLine_ptr_WasmOpcode_4c445(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeLocalSet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeLocalSetImpl_TraceLine_ptr_WasmOpcode_fc729(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeLocalTee(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeLocalTeeImpl_TraceLine_ptr_WasmOpcode_618e7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeDrop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeDropImpl_TraceLine_ptr_WasmOpcode_93145(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeGlobalGet_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeGlobalGetImpl_TraceLine_ptr_WasmOpcode_1736d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeGlobalSet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeGlobalSetImpl_TraceLine_ptr_WasmOpcode_e1933(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeTableGet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeTableGetImpl_TraceLine_ptr_WasmOpcode_613f5(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeTableSet(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeTableSetImpl_TraceLine_ptr_WasmOpcode_10f11(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeLoadMem_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeLoadMemImpl_TraceLine_ptr_WasmOpcode_0d1b1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeStoreMem_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeStoreMemImpl_TraceLine_ptr_WasmOpcode_642a3(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeMemoryGrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeMemoryGrowImpl_TraceLine_ptr_WasmOpcode_36993(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeMemorySize(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeMemorySizeImpl_TraceLine_ptr_WasmOpcode_a4433(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeCallFunction(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeCallFunctionImpl_TraceLine_ptr_WasmOpcode_d8ff1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeCallIndirect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeCallIndirectImpl_TraceLine_ptr_WasmOpcode_cd0d7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeReturnCall(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeReturnCallImpl_TraceLine_ptr_WasmOpcode_3fa75(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeReturnCallIndirect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeReturnCallIndirectImpl_TraceLine_ptr_WasmOpcode_4c6ef(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeCallRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeCallRefImpl_TraceLine_ptr_WasmOpcode_8f09d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeReturnCallRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeReturnCallRefImpl_TraceLine_ptr_WasmOpcode_d212d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeRefEq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeRefEqImpl_TraceLine_ptr_WasmOpcode_25c1f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeContNew(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeContNewImpl_TraceLine_ptr_WasmOpcode_1e82d(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeContBind(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeContBindImpl_TraceLine_ptr_WasmOpcode_051cf(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeResume(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeResumeImpl_TraceLine_ptr_WasmOpcode_e5303(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeResumeThrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeResumeThrowImpl_TraceLine_ptr_WasmOpcode_df1a7(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeResumeThrowRef(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeResumeThrowRefImpl_TraceLine_ptr_WasmOpcode_53e39(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSuspend(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSuspendImpl_TraceLine_ptr_WasmOpcode_7ff59(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSwitch(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSwitchImpl_TraceLine_ptr_WasmOpcode_3b3c9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeNumeric(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeNumericImpl_TraceLine_ptr_WasmOpcode_23be9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSimd_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSimdImpl_TraceLine_ptr_WasmOpcode_a715f(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn wasm_DecodeSimdImpl_TraceLine_ptr_WasmOpcode_a715f(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>,
        opcode: WasmOpcode,
    ) -> i32 {
        WasmDetectedFeatures::add_simd((*this).base.detected_);
        if !CheckHardwareSupportsSimd() {
            if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
                FatalNoSecurityImpact(c"Aborting on missing Wasm SIMD support".as_ptr(), rt::va!());
            }
            <WasmDecoder<Decoder_FullValidationTag>>::DecodeError(
                this as *mut WasmDecoder<Decoder_FullValidationTag>,
                c"Wasm SIMD unsupported".as_ptr(),
            );
            return 0;
        }
        let mut parts = Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"prefixed opcode".as_ptr(),
        );
        let full_opcode = __Cr_get_T_610_8d36b::<WasmOpcode, u32>(&raw mut parts);
        let opcode_length = __Cr_get_T_610_04e97::<WasmOpcode, u32>(&raw mut parts);
        if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
            return 0;
        }
        if WasmOpcodes::IsFP16SimdOpcode(*full_opcode) {
            WasmDetectedFeatures::add_fp16((*this).base.detected_);
        } else if WasmOpcodes::IsRelaxedSimdOpcode(*full_opcode) {
            WasmDetectedFeatures::add_relaxed_simd((*this).base.detected_);
        }
        Self::wasm_DecodeSimdOpcode_WasmOpcode_u32_3c2bd(this, *full_opcode, *opcode_length) as i32
    }

    #[inline]
    pub unsafe fn DecodeAtomic_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeAtomicImpl_TraceLine_ptr_WasmOpcode_43312(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn wasm_DecodeAtomicImpl_TraceLine_ptr_WasmOpcode_43312(
        this: *mut Self,
        trace_msg: *mut WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>,
        opcode: WasmOpcode,
    ) -> i32 {
        let mut parts = Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"atomic index".as_ptr(),
        );
        let full_opcode = __Cr_get_T_610_8d36b::<WasmOpcode, u32>(&raw mut parts);
        let opcode_length = __Cr_get_T_610_04e97::<WasmOpcode, u32>(&raw mut parts);
        Self::wasm_DecodeAtomicOpcode_WasmOpcode_u32_843a9(this, *full_opcode, *opcode_length) as i32
    }

    #[inline]
    pub unsafe fn DecodeGC_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeGCImpl_TraceLine_ptr_WasmOpcode_77cb1(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSignExtension_i_i(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSignExtension_i_iImpl_TraceLine_ptr_WasmOpcode_e0b41(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn DecodeSignExtension_l_l(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = <WasmFullDecoder_TraceLine<Decoder_FullValidationTag, PublishTrackingInterface>>::new::<
            ValueBase_FullValidationTag,
            wasm_ControlBase_6524d<ValueBase_FullValidationTag>,
        >(decoder);
        Self::wasm_DecodeSignExtension_l_lImpl_TraceLine_ptr_WasmOpcode_9a5e9(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn UnknownOpcodeError_WasmFullDecoder_c1a8_ptr(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
            decoder as *mut WasmDecoder<Decoder_FullValidationTag>,
            c"Invalid opcode 0x%x".as_ptr(),
            opcode,
        );
        0
    }

    #[inline]
    pub unsafe fn wasm_GetOpcodeHandler_u8_fcf7d(
        this: *mut Self,
        opcode: u8,
    ) -> Option<unsafe fn(*mut Self, WasmOpcode) -> i32> {
        *__Cr_array_fn_256_99ded::op_index_const(
            WasmFullDecoder_c1a8_GetOpcodeHandler_kOpcodeHandlers.p(),
            opcode as usize,
        )
    }

    #[inline]
    pub unsafe fn wasm_SimdExtractLane_WasmOpcode_ValueType_u32_8f413(
        this: *mut Self,
        opcode: WasmOpcode,
        type_: ValueType,
        opcode_length: u32,
    ) -> u32 {
        let mut imm = SimdLaneImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            wasm_validate_95d5a,
        );
        if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_WasmOpcode::<{ Decoder_FullValidationTag::validate }>(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
            (*this).base.base.pc_.offset(opcode_length as isize),
            opcode,
            &raw mut imm,
        ) {
            return 0;
        }
        let input = Self::Pop_IndependentValueType_8137(this, kWasmS128);
        let result = Self::wasm_Push_ValueType_11db1(this, type_);
        if (*this).current_code_reachable_and_ok_ {
            EmptyInterfaceBase_PublishTrackingInterface::SimdLaneOp(
                &raw mut (*this).interface_ as *mut EmptyInterfaceBase_PublishTrackingInterface,
                this,
                opcode,
                &raw const imm,
                VectorOf_265::<ValueBase_FullValidationTag>(initializer_list::<ValueBase_FullValidationTag> {
                    __begin_: &[input] as *const [ValueBase_FullValidationTag; 1] as *const ValueBase_FullValidationTag,
                    __size_: 1,
                }),
                result,
            );
        }
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn wasm_SimdReplaceLane_WasmOpcode_ValueType_u32_02c40(
        this: *mut Self,
        opcode: WasmOpcode,
        type_: ValueType,
        opcode_length: u32,
    ) -> u32 {
        let mut imm = SimdLaneImmediate::new_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_.offset(opcode_length as isize),
            wasm_validate_95d5a,
        );
        if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_WasmOpcode::<{ Decoder_FullValidationTag::validate }>(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
            (*this).base.base.pc_.offset(opcode_length as isize),
            opcode,
            &raw mut imm,
        ) {
            return 0;
        }
        let mut parts = Self::Pop_IndependentValueType_ValueType_8137(this, kWasmS128, type_);
        let v128 = get_548::<ValueBase_FullValidationTag, 2, 0>(&raw mut parts);
        let lane_val = get_548::<ValueBase_FullValidationTag, 2, 1>(&raw mut parts);
        let result = Self::wasm_Push_ValueType_11db1(this, kWasmS128.to_ValueType());
        if (*this).current_code_reachable_and_ok_ {
            EmptyInterfaceBase_PublishTrackingInterface::SimdLaneOp(
                &raw mut (*this).interface_ as *mut EmptyInterfaceBase_PublishTrackingInterface,
                this,
                opcode,
                &raw const imm,
                VectorOf_265::<ValueBase_FullValidationTag>(initializer_list::<ValueBase_FullValidationTag> {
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
    pub unsafe fn wasm_DecodeSimdOpcode_WasmOpcode_u32_3c2bd(
        this: *mut Self,
        opcode: WasmOpcode,
        opcode_length: u32,
    ) -> u32 {
        // opcode_length is the number of bytes that this SIMD-specific opcode takes
        // up in the LEB128 encoded form.
        match opcode {
            kExprF64x2ExtractLane => Self::wasm_SimdExtractLane_WasmOpcode_ValueType_u32_8f413(
                this,
                opcode,
                kWasmF64.to_ValueType(),
                opcode_length,
            ),
            kExprF16x8ExtractLane | kExprF32x4ExtractLane => {
                if opcode == kExprF16x8ExtractLane {
                    if !(*this).base.enabled_.has_fp16() {
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"invalid simd opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                            opcode,
                        );
                        return 0;
                    }
                }
                Self::wasm_SimdExtractLane_WasmOpcode_ValueType_u32_8f413(
                    this,
                    opcode,
                    kWasmF32.to_ValueType(),
                    opcode_length,
                )
            }
            kExprI64x2ExtractLane => Self::wasm_SimdExtractLane_WasmOpcode_ValueType_u32_8f413(
                this,
                opcode,
                kWasmI64.to_ValueType(),
                opcode_length,
            ),
            kExprI32x4ExtractLane
            | kExprI16x8ExtractLaneS
            | kExprI16x8ExtractLaneU
            | kExprI8x16ExtractLaneS
            | kExprI8x16ExtractLaneU => Self::wasm_SimdExtractLane_WasmOpcode_ValueType_u32_8f413(
                this,
                opcode,
                kWasmI32.to_ValueType(),
                opcode_length,
            ),
            kExprF64x2ReplaceLane => Self::wasm_SimdReplaceLane_WasmOpcode_ValueType_u32_02c40(
                this,
                opcode,
                kWasmF64.to_ValueType(),
                opcode_length,
            ),
            kExprF16x8ReplaceLane | kExprF32x4ReplaceLane => {
                if opcode == kExprF16x8ReplaceLane {
                    if !(*this).base.enabled_.has_fp16() {
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"invalid simd opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                            opcode,
                        );
                        return 0;
                    }
                }
                Self::wasm_SimdReplaceLane_WasmOpcode_ValueType_u32_02c40(
                    this,
                    opcode,
                    kWasmF32.to_ValueType(),
                    opcode_length,
                )
            }
            kExprI64x2ReplaceLane => Self::wasm_SimdReplaceLane_WasmOpcode_ValueType_u32_02c40(
                this,
                opcode,
                kWasmI64.to_ValueType(),
                opcode_length,
            ),
            kExprI32x4ReplaceLane | kExprI16x8ReplaceLane | kExprI8x16ReplaceLane => {
                Self::wasm_SimdReplaceLane_WasmOpcode_ValueType_u32_02c40(
                    this,
                    opcode,
                    kWasmI32.to_ValueType(),
                    opcode_length,
                )
            }
            kExprI8x16Shuffle => Self::wasm_Simd8x16ShuffleOp_u32_2b81f(this, opcode_length),
            kExprS128LoadMem => Self::wasm_DecodeLoadMem_LoadType_i32_ab159(
                this,
                LoadType::new(LoadType::kS128Load),
                opcode_length as i32,
            ) as u32,
            kExprS128StoreMem => Self::wasm_DecodeStoreMem_StoreType_i32_20d87(
                this,
                StoreType::new(StoreType::kS128Store),
                opcode_length as i32,
            ) as u32,
            kExprS128Load32Zero => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load),
                load_transformation_kind::kZeroExtend,
                opcode_length,
            ) as u32,
            kExprS128Load64Zero => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI64Load),
                load_transformation_kind::kZeroExtend,
                opcode_length,
            ) as u32,
            kExprS128Load8Splat => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load8S),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load16Splat => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load16S),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load32Splat => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load64Splat => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI64Load),
                load_transformation_kind::kSplat,
                opcode_length,
            ) as u32,
            kExprS128Load8x8S => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load8S),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load8x8U => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load8U),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load16x4S => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load16S),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load16x4U => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI32Load16U),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load32x2S => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI64Load32S),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load32x2U => Self::wasm_DecodeLoadTransformMem_LoadType_LoadTransformationKind_u32_9f817(
                this,
                LoadType::new(LoadType::kI64Load32U),
                load_transformation_kind::kExtend,
                opcode_length,
            ) as u32,
            kExprS128Load8Lane => Self::wasm_DecodeLoadLane_WasmOpcode_LoadType_u32_235ad(
                this,
                opcode,
                LoadType::new(LoadType::kI32Load8S),
                opcode_length,
            ) as u32,
            kExprS128Load16Lane => Self::wasm_DecodeLoadLane_WasmOpcode_LoadType_u32_235ad(
                this,
                opcode,
                LoadType::new(LoadType::kI32Load16S),
                opcode_length,
            ) as u32,
            kExprS128Load32Lane => Self::wasm_DecodeLoadLane_WasmOpcode_LoadType_u32_235ad(
                this,
                opcode,
                LoadType::new(LoadType::kI32Load),
                opcode_length,
            ) as u32,
            kExprS128Load64Lane => Self::wasm_DecodeLoadLane_WasmOpcode_LoadType_u32_235ad(
                this,
                opcode,
                LoadType::new(LoadType::kI64Load),
                opcode_length,
            ) as u32,
            kExprS128Store8Lane => Self::wasm_DecodeStoreLane_WasmOpcode_StoreType_u32_3d409(
                this,
                opcode,
                StoreType::new(StoreType::kI32Store8),
                opcode_length,
            ) as u32,
            kExprS128Store16Lane => Self::wasm_DecodeStoreLane_WasmOpcode_StoreType_u32_3d409(
                this,
                opcode,
                StoreType::new(StoreType::kI32Store16),
                opcode_length,
            ) as u32,
            kExprS128Store32Lane => Self::wasm_DecodeStoreLane_WasmOpcode_StoreType_u32_3d409(
                this,
                opcode,
                StoreType::new(StoreType::kI32Store),
                opcode_length,
            ) as u32,
            kExprS128Store64Lane => Self::wasm_DecodeStoreLane_WasmOpcode_StoreType_u32_3d409(
                this,
                opcode,
                StoreType::new(StoreType::kI64Store),
                opcode_length,
            ) as u32,
            kExprS128Const => Self::wasm_SimdConstOp_u32_6705d(this, opcode_length),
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
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"invalid simd opcode: 0x%x, enable with --wasm-fp16".as_ptr(),
                            opcode,
                        );
                        return 0;
                    }
                }
                let sig = WasmOpcodes::Signature(opcode);
                if !(!Decoder_FullValidationTag::validate || !sig.is_null()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"invalid simd opcode".as_ptr(),
                    );
                    return 0;
                }
                Self::wasm_PopArgs_FunctionSig_ptr_1bec1(this, sig);
                if Signature::<ValueType>::return_count(sig) == 0 {
                } else {
                    Self::wasm_PushReturns_FunctionSig_ptr_4dd53(this, sig);
                }
                opcode_length
            }
        }
    }

    #[inline]
    pub unsafe fn wasm_DecodeAtomicOpcode_WasmOpcode_u32_843a9(
        this: *mut Self,
        opcode: WasmOpcode,
        opcode_length: u32,
    ) -> u32 {
        // Fast check for out-of-range opcodes (only allow 0xfeXX).
        if !(!Decoder_FullValidationTag::validate || opcode as i32 >> 8 == kAtomicPrefix as i32) {
            <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                this as *mut WasmDecoder<Decoder_FullValidationTag>,
                c"invalid atomic opcode: 0x%x".as_ptr(),
                opcode,
            );
            return 0;
        }
        let memtype: MachineType = match opcode {
            kExprI32AtomicStore => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicStore => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicStore8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicStore16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicStore8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicStore16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicStore32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprAtomicNotify => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicWait => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicWait => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicLoad => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicLoad => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicLoad8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicLoad16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicLoad8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicLoad16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicLoad32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicAdd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicAdd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicAdd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicAdd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI64AtomicAdd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicAdd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicAdd32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicSub => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicSub => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicSub8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicSub16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicSub8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicSub16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicSub32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicAnd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicAnd => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicAnd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicAnd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicAnd8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicAnd16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicAnd32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicOr => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicOr => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicOr8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicOr16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicOr8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicOr16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicOr32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicXor => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicXor => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicXor8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicXor16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicXor8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicXor16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicXor32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicExchange32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI32AtomicCompareExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprI64AtomicCompareExchange => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint64()
            }
            kExprI32AtomicCompareExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI32AtomicCompareExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicCompareExchange8U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint8()
            }
            kExprI64AtomicCompareExchange16U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint16()
            }
            kExprI64AtomicCompareExchange32U => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                MachineType::Uint32()
            }
            kExprAtomicFence => {
                WasmDetectedFeatures::add_threads((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                if (*memory_order).order == atomic_memory_order::kAcqRel {
                    if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_acquire_release()) {
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_u8_ptr_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            (*this).base.base.pc_.offset(opcode_length as isize),
                            c"invalid memory ordering: acquire-release requires --wasm-acquire-release flag".as_ptr(),
                        );
                        return 0;
                    }
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length);
            }
            kExprPause => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                return opcode_length;
            }
            kExprStructAtomicGetS | kExprStructAtomicGetU => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(field, FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    field,
                ) {
                    return 0;
                }
                let field_type = StructType::field((*field).struct_imm.struct_type, (*field).field_imm.index);
                if !(!Decoder_FullValidationTag::validate || field_type.base.is_packed()) {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Field %d of type %d has type %s. Use struct.atomic.get instead.".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*field).field_imm.index,
                            (*field).struct_imm.base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_1.p(), &raw const field_type.base);
                                t_1.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::Pop_ValueType_8137(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const (*field).struct_imm)),
                );
                Self::wasm_Push_ValueType_11db1(this, field_type.Unpacked());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&struct_obj.type_.base.is_shared()) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*field).length);
            }
            kExprStructAtomicGet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(field, FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    field,
                ) {
                    return 0;
                }
                let field_type = StructType::field((*field).struct_imm.struct_type, (*field).field_imm.index);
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
                        rt::temp!(t_2, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_u32_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"struct.atomic.get: Field %d of type %d has invalid type %s ".as_ptr(),
                            (*field).field_imm.index,
                            (*field).struct_imm.base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_2.p(), &raw const field_type.base);
                                t_2.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::Pop_ValueType_8137(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const (*field).struct_imm)),
                );
                Self::wasm_Push_ValueType_11db1(this, field_type.Unpacked());
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&struct_obj.type_.base.is_shared()) {
                    // Emitting atomic operations for unshared types as well would require
                    // aligning all i64 fields in them, potentially regressing memory
                    // usage.
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*field).length);
            }
            kExprStructAtomicSet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(field, FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    field,
                ) {
                    return 0;
                }
                let struct_type = (*field).struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, (*field).field_imm.index))
                {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_u32_u32_2013(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"struct.atomic.set: Field %d of type %d is immutable.".as_ptr(),
                        (*field).field_imm.index,
                        (*field).struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, (*field).field_imm.index);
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
                        rt::temp!(t_3, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_u32_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"struct.atomic.set: Field %d of type %d has invalid type %s ".as_ptr(),
                            (*field).field_imm.index,
                            (*field).struct_imm.base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_3.p(), &raw const field_type.base);
                                t_3.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts = Self::wasm_Pop_ValueType_ValueType_8137_9fee3(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const (*field).struct_imm)),
                    field_type.Unpacked(),
                );
                let struct_obj = get_548::<ValueBase_FullValidationTag, 2, 0>(&raw mut parts);
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*struct_obj).type_.base.is_shared()) {}
                return opcode_length.wrapping_add((*field).length).wrapping_add(MemoryOrderImmediate::length);
            }
            kExprStructAtomicAdd
            | kExprStructAtomicSub
            | kExprStructAtomicAnd
            | kExprStructAtomicOr
            | kExprStructAtomicXor
            | kExprStructAtomicExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(field, FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    field,
                ) {
                    return 0;
                }
                let struct_type = (*field).struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, (*field).field_imm.index))
                {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_u32_2013(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"%s: Field %d of type %d is immutable.".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        (*field).field_imm.index,
                        (*field).struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, (*field).field_imm.index);
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(field_type)
                        || kWasmI64.op_eq(field_type)
                        || (opcode == kExprStructAtomicExchange
                            && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                field_type.AsNonShared(),
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ))))
                {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Field %d of type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*field).field_imm.index,
                            (*field).struct_imm.base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_4.p(), &raw const field_type.base);
                                t_4.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::wasm_Pop_ValueType_ValueType_8137_9fee3(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const (*field).struct_imm)),
                    field_type.Unpacked(),
                );
                Self::wasm_Push_ValueType_11db1(this, field_type.Unpacked());
                return opcode_length.wrapping_add((*field).length).wrapping_add(MemoryOrderImmediate::length);
            }
            kExprStructAtomicCompareExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(field, FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    field,
                ) {
                    return 0;
                }
                let struct_type = (*field).struct_imm.struct_type;
                if !(!Decoder_FullValidationTag::validate
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, (*field).field_imm.index))
                {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_u32_2013(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"%s: Field %d of type %d is immutable.".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        (*field).field_imm.index,
                        (*field).struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, (*field).field_imm.index);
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
                        rt::temp!(t_5, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Field %d of type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*field).field_imm.index,
                            (*field).struct_imm.base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_5.p(), &raw const field_type.base);
                                t_5.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::Pop_ValueType_ValueType_ValueType_8137(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const (*field).struct_imm)),
                    field_type.Unpacked(),
                    field_type.Unpacked(),
                );
                Self::wasm_Push_ValueType_11db1(this, field_type.Unpacked());
                return opcode_length.wrapping_add((*field).length).wrapping_add(MemoryOrderImmediate::length);
            }
            kExprStructWait => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(field, FieldImmediate);
                FieldImmediate::ctor_FullValidationTag(
                    field,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate::<{ Decoder_FullValidationTag::validate }>(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    field,
                ) {
                    return 0;
                }
                let struct_type = (*field).struct_imm.struct_type;
                let field_type = StructType::field(struct_type, (*field).field_imm.index);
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
                        rt::temp!(t_6, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_ModuleTypeIndex_u32_i8_ptr_2013(this as *mut WasmDecoder<Decoder_FullValidationTag>, c"%s: Field %d of type %d must be of type i32, i64, or subtype of eqref, found %s instead".as_ptr(), WasmOpcodes::OpcodeName(opcode), (*field).struct_imm.base.index, (*field).field_imm.index, <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_6.p(), &raw const field_type.base);
                            t_6.live()
                        }));
                    }
                    return 0;
                }
                let expected_type: ValueType = if field_type.base.is_ref() {
                    (*if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&field_type.base.is_shared()) {
                        kWasmSharedEqRef_.p()
                    } else {
                        kWasmEqRef_.p()
                    })
                    .base
                    .to_ValueType()
                } else {
                    field_type
                };
                Self::Pop_ValueType_IndependentHeapType_ValueType_Indepen(
                    this,
                    ValueType::RefNull(StructIndexImmediate::heap_type(&raw const (*field).struct_imm)),
                    kWasmWaitqueueRef,
                    expected_type,
                    kWasmI64,
                );
                Self::wasm_Push_ValueType_11db1(this, kWasmI32.to_ValueType());
                return opcode_length.wrapping_add((*field).length);
            }
            kExprArrayWait => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(imm, ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_ArrayIndexImmediate_ref::<
                    { Decoder_FullValidationTag::validate },
                >(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    imm,
                ) {
                    return 0;
                }
                let element_type = (*(*imm).array_type).element_type();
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
                        rt::temp!(t_7, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Array type %d must have element type i32, i64, or subtype of eqref, found %s instead"
                                .as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*imm).base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_7.p(), &raw const element_type.base);
                                t_7.live()
                            }),
                        );
                    }
                    return 0;
                }
                let expected_type: ValueType = if element_type.base.is_ref() {
                    (*if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&element_type.base.is_shared()) {
                        kWasmSharedEqRef_.p()
                    } else {
                        kWasmEqRef_.p()
                    })
                    .base
                    .to_ValueType()
                } else {
                    element_type
                };
                Self::Pop_ValueType_IndependentHeapType_IndependentValueT(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(imm)),
                    kWasmWaitqueueRef,
                    kWasmI32,
                    expected_type,
                    kWasmI64,
                );
                Self::wasm_Push_ValueType_11db1(this, kWasmI32.to_ValueType());
                return opcode_length.wrapping_add((*imm).base.length);
            }
            kExprWaitqueueNotify => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                Self::Pop_IndependentHeapType_IndependentValueType_8137(this, kWasmWaitqueueRef, kWasmI32);
                Self::wasm_Push_ValueType_11db1(this, kWasmI32.to_ValueType());
                return opcode_length;
            }
            kExprWaitqueueNew => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                Self::wasm_Push_ValueType_11db1(this, kWasmWaitqueueRef.AsNonNull().base.to_ValueType());
                return opcode_length;
            }
            kExprPublish => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                let value = Self::wasm_Peek_i32_2efff(this, 0);
                if !(!Decoder_FullValidationTag::validate
                    || (value.type_.base.is_ref() || kWasmBottom.base.op_eq(value.type_)))
                {
                    Self::PopTypeError_i32_ValueBase_FullValidationTag_i8_ptr(
                        this,
                        0,
                        value,
                        c"reference type".as_ptr(),
                    );
                    return 0;
                }
                // No-op for unshared types.
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&value.type_.base.is_shared()) {
                    return opcode_length;
                }
                // No-op for references to anything that cannot be a struct or array.
                let kind = value.type_.base.ref_type_kind();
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
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(imm, ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_ArrayIndexImmediate_ref::<
                    { Decoder_FullValidationTag::validate },
                >(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    imm,
                ) {
                    return 0;
                }
                let element_type = (*(*imm).array_type).element_type();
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
                        rt::temp!(t_8, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"array.atomic.get: Array %d has invalid element type %s ".as_ptr(),
                            (*imm).base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_8.p(), {
                                    t_9 = (*(*imm).array_type).element_type();
                                    &raw const t_9.base
                                });
                                t_8.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_7 = Self::Pop_ValueType_IndependentValueType_8137(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(imm)),
                    kWasmI32,
                );
                let array_obj = get_548::<ValueBase_FullValidationTag, 2, 0>(&raw mut parts_7);
                Self::wasm_Push_ValueType_11db1(this, element_type.Unpacked());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*array_obj).type_.base.is_shared()) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*imm).base.length);
            }
            kExprArrayAtomicGetS | kExprArrayAtomicGetU => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(imm, ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_ArrayIndexImmediate_ref::<
                    { Decoder_FullValidationTag::validate },
                >(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(MemoryOrderImmediate::length as isize).offset(opcode_length as isize),
                    imm,
                ) {
                    return 0;
                }
                let element_type = (*(*imm).array_type).element_type();
                if !(!Decoder_FullValidationTag::validate || element_type.base.is_packed()) {
                    {
                        rt::temp!(t_10, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Array type %d has type %s. Use array.atomic.get instead.".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*imm).base.index.base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_10.p(), &raw const element_type.base);
                                t_10.live()
                            }),
                        );
                    }
                    return 0;
                }
                let mut parts_8 = Self::Pop_ValueType_IndependentValueType_8137(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(imm)),
                    kWasmI32,
                );
                let array_obj = get_548::<ValueBase_FullValidationTag, 2, 0>(&raw mut parts_8);
                Self::wasm_Push_ValueType_11db1(this, element_type.Unpacked());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&(*array_obj).type_.base.is_shared()) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*imm).base.length);
            }
            kExprArrayAtomicSet => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(imm, ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_ArrayIndexImmediate_ref::<
                    { Decoder_FullValidationTag::validate },
                >(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*(*imm).array_type).base.mutability()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_u32_2013(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"array.atomic.set: Array type %d is immutable".as_ptr(),
                        (*imm).base.index.base.index,
                    );
                    return 0;
                }
                let element_type = (*(*imm).array_type).element_type();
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
                        rt::temp!(t_11, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_ModuleTypeIndex_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"array.atomic.set: Array type %d has invalid type %s ".as_ptr(),
                            (*imm).base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_11.p(), &raw const element_type.base);
                                t_11.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::Pop_ValueType_IndependentValueType_ValueType_8137(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(imm)),
                    kWasmI32,
                    element_type.Unpacked(),
                );
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(
                    &ArrayIndexImmediate::heap_type(imm).base.is_shared(),
                ) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*imm).base.length);
            }
            kExprArrayAtomicAdd
            | kExprArrayAtomicSub
            | kExprArrayAtomicAnd
            | kExprArrayAtomicOr
            | kExprArrayAtomicXor
            | kExprArrayAtomicExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(imm, ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_ArrayIndexImmediate_ref::<
                    { Decoder_FullValidationTag::validate },
                >(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*(*imm).array_type).base.mutability()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_2013(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"%s: Array type %d is immutable".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        (*imm).base.index.base.index,
                    );
                    return 0;
                }
                let element_type = (*(*imm).array_type).element_type();
                if !(!Decoder_FullValidationTag::validate
                    || (kWasmI32.op_eq(element_type)
                        || kWasmI64.op_eq(element_type)
                        || (opcode == kExprArrayAtomicExchange
                            && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                                element_type.AsNonShared(),
                                kWasmAnyRef.base.to_ValueType(),
                                (*this).base.module_,
                            ))))
                {
                    {
                        rt::temp!(t_12, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_ModuleTypeIndex_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Array type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*imm).base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_12.p(), &raw const element_type.base);
                                t_12.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::Pop_ValueType_IndependentValueType_ValueType_8137(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(imm)),
                    kWasmI32,
                    element_type,
                );
                Self::wasm_Push_ValueType_11db1(this, element_type);
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*imm).base.length);
            }
            kExprArrayAtomicCompareExchange => {
                if !(!Decoder_FullValidationTag::validate || (*this).base.enabled_.has_shared()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected_);
                rt::local!(memory_order, MemoryOrderImmediate);
                MemoryOrderImmediate::ctor_FullValidationTag(
                    memory_order,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize),
                    wasm_validate_95d5a,
                );
                if !(!Decoder_FullValidationTag::validate || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                rt::local!(imm, ArrayIndexImmediate);
                ArrayIndexImmediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    wasm_validate_95d5a,
                );
                if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_ArrayIndexImmediate_ref::<
                    { Decoder_FullValidationTag::validate },
                >(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    (*this).base.base.pc_.offset(opcode_length as isize).offset(MemoryOrderImmediate::length as isize),
                    imm,
                ) {
                    return 0;
                }
                if !(!Decoder_FullValidationTag::validate || (*(*imm).array_type).base.mutability()) {
                    <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_u32_2013(
                        this as *mut WasmDecoder<Decoder_FullValidationTag>,
                        c"%s: Array type %d is immutable".as_ptr(),
                        WasmOpcodes::OpcodeName(opcode),
                        (*imm).base.index.base.index,
                    );
                    return 0;
                }
                let element_type = (*(*imm).array_type).element_type();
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
                        rt::temp!(t_13, basic_string<i8>);
                        <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_i8_ptr_i8_ptr_ModuleTypeIndex_i8_ptr_2013(
                            this as *mut WasmDecoder<Decoder_FullValidationTag>,
                            c"%s: Array type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::OpcodeName(opcode),
                            (*imm).base.index,
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_13.p(), &raw const element_type.base);
                                t_13.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::Pop_ValueType_IndependentValueType_ValueType_ValueT(
                    this,
                    ValueType::RefNull(ArrayIndexImmediate::heap_type(imm)),
                    kWasmI32,
                    element_type,
                    element_type,
                );
                Self::wasm_Push_ValueType_11db1(this, element_type);
                return opcode_length.wrapping_add(MemoryOrderImmediate::length).wrapping_add((*imm).base.length);
            }
            _ => {
                // This path is only possible if we are validating.
                <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_WasmOpcode(
                    this as *mut WasmDecoder<Decoder_FullValidationTag>,
                    c"invalid atomic opcode: 0x%x".as_ptr(),
                    opcode,
                );
                return 0;
            }
        };
        let element_size_log2 = ElementSizeLog2Of(memtype.representation()) as u32;
        let kind: MemoryAccessImmediate_Kind = if WasmOpcodes::IsAtomicRmwOpcode(opcode) {
            MemoryAccessImmediate::kAtomicRMW
        } else {
            MemoryAccessImmediate::kAtomic
        };
        let mut imm =
            Self::wasm_MakeMemoryAccessImmediate_u32_u32_Kind_7e499(this, opcode_length, element_size_log2, kind);
        if !<WasmDecoder<Decoder_FullValidationTag>>::Validate_MemoryAccessImmediate_ref::<
            { Decoder_FullValidationTag::validate },
        >(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
            (*this).base.base.pc_.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return false as u32;
        }
        if !(!Decoder_FullValidationTag::validate || imm.alignment == element_size_log2) {
            <WasmDecoder<Decoder_FullValidationTag>>::DecodeError_u8_ptr_i8_ptr_u32_u32_2013(
                this as *mut WasmDecoder<Decoder_FullValidationTag>,
                (*this).base.base.pc_,
                c"invalid alignment for atomic operation; expected alignment is %u, actual alignment is %u".as_ptr(),
                element_size_log2,
                imm.alignment,
            );
        }
        let sig = WasmOpcodes::SignatureForAtomicOp(opcode, WasmMemory::is_memory64(imm.memory));
        Self::wasm_PopArgs_FunctionSig_ptr_1bec1(this, sig);
        if Signature::<ValueType>::return_count(sig) != 0 {
            Self::wasm_Push_ValueType_11db1(this, Signature::<ValueType>::GetReturn(sig, 0));
        } else {
        }
        if !Self::wasm_CheckStaticallyOutOfBounds_WasmMemory_ptr_usize_usize_168e3(
            this,
            imm.memory,
            memtype.MemSize() as usize,
            imm.offset,
        ) {}
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn wasm_onFirstError_b9073(this: *mut Self) {
        (*this).base.base.end_ = (*this).base.base.pc_; // Terminate decoding loop.
        (*this).current_code_reachable_and_ok_ = false;
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(
                c" !%s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(
                    &raw const (*this).base.base.error_
                ))),
            );
        }
        // Cannot use CALL_INTERFACE_* macros because we emitted an error.
    }
}

pub static WasmFullDecoder_c1a8_GetOpcodeHandler_kOpcodeHandlers: rt::Const<__Cr_array_fn_256_99ded> = rt::Const::new(__Cr_array_fn_256_99ded { __elems_: [
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeUnreachable),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeNop),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeBlock),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoop),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeIf),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeElse),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeTry),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeCatch),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeThrow),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeRethrow),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeThrowRef),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeEnd_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeBr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeBrIf),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeBrTable),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeReturn),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeCallFunction),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeCallIndirect),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeReturnCall),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeReturnCallIndirect),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeCallRef),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeReturnCallRef),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeNopForTestingUnsupportedInLiftoff),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeDelegate),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeCatchAll),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeDrop),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSelect),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSelectWithType),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeTryTable),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLocalGet_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLocalSet),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLocalTee),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeGlobalGet_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeGlobalSet),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeTableGet),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeTableSet),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeLoadMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeStoreMem_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeMemorySize),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeMemoryGrow),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Const_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Const_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Const_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Const_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Eqz),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Eq),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Ne),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32LtS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32LtU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32GtS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32GtU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32LeS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32LeU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32GeS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32GeU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Eqz),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Eq),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Ne),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64LtS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64LtU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64GtS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64GtU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64LeS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64LeU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64GeS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64GeU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Eq),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Ne),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Lt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Gt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Le),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Ge),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Eq),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Ne),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Lt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Gt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Le),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Ge),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Clz),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Ctz),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Popcnt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Add_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Sub_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Mul_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32DivS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32DivU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32RemS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32RemU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32And),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Ior),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Xor),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Shl),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32ShrS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32ShrU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Rol),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32Ror),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Clz),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Ctz),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Popcnt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Add_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Sub_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Mul_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64DivS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64DivU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64RemS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64RemU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64And),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Ior),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Xor),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Shl),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64ShrS),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64ShrU),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Rol),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64Ror),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Abs),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Neg),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Ceil),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Floor),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Trunc),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32NearestInt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Sqrt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Add),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Sub),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Mul),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Div),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Min),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32Max),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32CopySign),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Abs),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Neg),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Ceil),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Floor),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Trunc),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64NearestInt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Sqrt),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Add),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Sub),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Mul),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Div),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Min),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64Max),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64CopySign),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32ConvertI64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32SConvertF32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32UConvertF32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32SConvertF64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32UConvertF64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64SConvertI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64UConvertI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64SConvertF32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64UConvertF32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64SConvertF64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64UConvertF64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32SConvertI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32UConvertI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32SConvertI64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32UConvertI64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32ConvertF64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64SConvertI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64UConvertI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64SConvertI64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64UConvertI64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64ConvertF32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI32ReinterpretF32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeI64ReinterpretF64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF32ReinterpretI32),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeF64ReinterpretI64),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSignExtension_i_i),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSignExtension_i_i),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSignExtension_l_l),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSignExtension_l_l),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSignExtension_l_l),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeRefNull_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeRefIsNull),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeRefFunc_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeRefEq),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeRefAsNonNull),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeBrOnNull),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeBrOnNonNull),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeContNew),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeContBind),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSuspend),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeResume),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeResumeThrow),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeResumeThrowRef),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSwitch),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeGC_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeNumeric),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeSimd_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::DecodeAtomic_WasmFullDecoder_c1a8_ptr),
    Some(<WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>>::UnknownOpcodeError_WasmFullDecoder_c1a8_ptr),
] });
