// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-internal-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField_bool_0_1_u8;
use crate::src::baseline::baseline::EmitReturnBaseline;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_descriptors::{
    Builtin_DebugBreakTrampoline_InterfaceDescriptor,
    Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices, Builtin_ReturnReceiver_InterfaceDescriptor,
    Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_3cf56, __Cr_function_fn_87974, __Cr_function_fn_c0ad7, __Cr_function_fn_dc6de,
};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_FixedArray, optional_TNode_HeapObject, optional_TNode_IntPtrT, optional_TNode_Uint32T,
};
use crate::src::builtins::copies::lib::__utility::pair::{
    make_pair_MachineType_0d3f, make_pair_MachineType_399d, make_pair_MachineType_ref_1573,
    make_pair_MachineType_ref_b5e1,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_06dbc, __Cr_source_location___impl_value_0d835,
    __Cr_source_location___impl_value_1271f, __Cr_source_location___impl_value_174ad,
    __Cr_source_location___impl_value_19469, __Cr_source_location___impl_value_1eacd,
    __Cr_source_location___impl_value_24757, __Cr_source_location___impl_value_25160,
    __Cr_source_location___impl_value_31d4d, __Cr_source_location___impl_value_36e27,
    __Cr_source_location___impl_value_37f6e, __Cr_source_location___impl_value_39516,
    __Cr_source_location___impl_value_39a40, __Cr_source_location___impl_value_3b8cd,
    __Cr_source_location___impl_value_3e541, __Cr_source_location___impl_value_3eb99,
    __Cr_source_location___impl_value_3f454, __Cr_source_location___impl_value_46bee,
    __Cr_source_location___impl_value_471eb, __Cr_source_location___impl_value_477e9,
    __Cr_source_location___impl_value_4a1e2, __Cr_source_location___impl_value_4af26,
    __Cr_source_location___impl_value_50290, __Cr_source_location___impl_value_52b75,
    __Cr_source_location___impl_value_5436e, __Cr_source_location___impl_value_5463c,
    __Cr_source_location___impl_value_54763, __Cr_source_location___impl_value_57160,
    __Cr_source_location___impl_value_5bfbe, __Cr_source_location___impl_value_5f2c5,
    __Cr_source_location___impl_value_656ff, __Cr_source_location___impl_value_697d1,
    __Cr_source_location___impl_value_70142, __Cr_source_location___impl_value_7263b,
    __Cr_source_location___impl_value_745b8, __Cr_source_location___impl_value_7dd24,
    __Cr_source_location___impl_value_87857, __Cr_source_location___impl_value_891cb,
    __Cr_source_location___impl_value_90eda, __Cr_source_location___impl_value_95122,
    __Cr_source_location___impl_value_973f2, __Cr_source_location___impl_value_97a77,
    __Cr_source_location___impl_value_97d7f, __Cr_source_location___impl_value_97f75,
    __Cr_source_location___impl_value_99c97, __Cr_source_location___impl_value_9c6f3,
    __Cr_source_location___impl_value_9ec78, __Cr_source_location___impl_value_a027d,
    __Cr_source_location___impl_value_a27ef, __Cr_source_location___impl_value_a3f52,
    __Cr_source_location___impl_value_a99e1, __Cr_source_location___impl_value_aa2ae,
    __Cr_source_location___impl_value_af3f9, __Cr_source_location___impl_value_afd6c,
    __Cr_source_location___impl_value_b14ab, __Cr_source_location___impl_value_b2355,
    __Cr_source_location___impl_value_bad0f, __Cr_source_location___impl_value_c01e6,
    __Cr_source_location___impl_value_c99e2, __Cr_source_location___impl_value_ca99e,
    __Cr_source_location___impl_value_cf3b0, __Cr_source_location___impl_value_d3082,
    __Cr_source_location___impl_value_d4618, __Cr_source_location___impl_value_d5ef1,
    __Cr_source_location___impl_value_e053f, __Cr_source_location___impl_value_e28a1,
    __Cr_source_location___impl_value_e9d2b, __Cr_source_location___impl_value_f57c2,
    __Cr_source_location___impl_value_fb1c3, __Cr_source_location___impl_value_fc936,
    __Cr_source_location___impl_value_fe5ce,
};
use crate::src::builtins::copies::src::base::flags::{Flags_AllocationFlag_u8, Flags_ExtractFixedArrayFlag_i32};
use crate::src::builtins::copies::src::codegen::tnode::{
    MachineTypeOf_Int32T, MachineTypeOf_IntPtrT, TNode_51b6, TNode_FeedbackVector, TNode_JSAnyNotSmi, TNode_JSReceiver,
    TNode_Name, TNode_NameDictionary, TNode_f673,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_34a6, CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_Int32T, TypedCodeAssemblerVariable_IntPtrT,
    TypedCodeAssemblerVariable_Name,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag,
    code_stub_assembler_extract_fixed_array_flag, code_stub_assembler_index_advance_mode,
    code_stub_assembler_same_value_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AbortDescriptor, AbortDescriptor_ParameterIndices, AllocateDescriptor, AllocateDescriptor_ParameterIndices,
    CheckMaglevTypeDescriptor, CheckMaglevTypeDescriptor_ParameterIndices, CompareNoContextDescriptor,
    CompareNoContextDescriptor_ParameterIndices, CopyDataPropertiesDescriptor,
    CopyDataPropertiesDescriptor_ParameterIndices, CopyDataPropertiesWithExcludedPropertiesDescriptor,
    CopyDataPropertiesWithExcludedPropertiesDescriptor_ParameterIndices,
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor_ParameterIndices, CopyFastSmiOrObjectElementsDescriptor,
    CopyFastSmiOrObjectElementsDescriptor_ParameterIndices, CppBuiltinAdaptorDescriptor, CreateDataPropertyDescriptor,
    CreateDataPropertyDescriptor_ParameterIndices, DeletePropertyDescriptor, DeletePropertyDescriptor_ParameterIndices,
    FindNonDefaultConstructorOrConstructDescriptor, FindNonDefaultConstructorOrConstructDescriptor_ParameterIndices,
    ForInEnumerateDescriptor, ForInEnumerateDescriptor_ParameterIndices, ForInFilterDescriptor,
    ForInFilterDescriptor_ParameterIndices, ForInPrepareDescriptor, ForInPrepareDescriptor_ParameterIndices,
    GetOwnPropertyDescriptorDescriptor, GetOwnPropertyDescriptorDescriptor_ParameterIndices, GetPropertyDescriptor,
    GetPropertyDescriptor_ParameterIndices, GetPropertyWithReceiverDescriptor,
    GetPropertyWithReceiverDescriptor_ParameterIndices, GrowArrayElementsDescriptor,
    GrowArrayElementsDescriptor_ParameterIndices, NewHeapNumberDescriptor, NewHeapNumberDescriptor_ParameterIndices,
    SetDataPropertiesDescriptor, SetDataPropertiesDescriptor_ParameterIndices, SetPropertyDescriptor,
    SetPropertyDescriptor_ParameterIndices, TrustedPointerWriteBarrierDescriptor, WasmAllocateSharedDescriptor,
    WasmAllocateSharedDescriptor_ParameterIndices, WriteBarrierDescriptor,
};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    MachineTypeOf_ExternalReference, TNode_0ae0, TNode_BoolT, TNode_Context, TNode_FixedArray, TNode_Float64T,
    TNode_HeapObject, TNode_Hole, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSDispatchHandleT,
    TNode_JSFunction, TNode_JSObject, TNode_Map, TNode_MaybeObject, TNode_Object, TNode_Oddball, TNode_Smi,
    TNode_String_, TNode_TaggedIndex, TNode_Word32T, TNode_WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    JSParameterCount, SaveFPRegsMode, argv_mode, branch_hint, goto_hint, isolate_marking_flag, kEnumerationOrder,
    kSystemPointerSizeLog2, kTaggedAligned, kTaggedSizeLog2, language_mode, save_fp_regs_mode,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode_Object_0,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_Object, check_bounds,
};
use crate::src::copies::base::flags::op_or_Flags_Flag_usize_ref_Flags_Flag_usize_ref;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_64ad2;
use crate::src::copies::lib::__optional::optional::optional_MachineType;
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::basic_slot_set::BasicSlotSet_4;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{MutablePage, OLD_TO_NEW};
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::keyed_store_generic::KeyedStoreGenericGenerator;
use crate::src::logging::counters::Counters;
use crate::src::maglev::maglev_node_type::{NodeType, node_type};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    FAST_STRING_WRAPPER_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, SLOW_STRING_WRAPPER_ELEMENTS,
};
use crate::src::objects::feedback_vector::update_feedback_mode;
use crate::src::objects::instance_type::{
    BIGINT_TYPE, FIRST_CONTEXT_TYPE, FIRST_JS_FUNCTION_TYPE, FIRST_NONSTRING_TYPE, HEAP_NUMBER_TYPE, JS_ARRAY_TYPE,
    JS_DATA_VIEW_TYPE, JS_GENERATOR_OBJECT_TYPE, JS_PRIMITIVE_WRAPPER_TYPE, JS_PROXY_TYPE, LAST_CONTEXT_TYPE,
    LAST_JS_FUNCTION_TYPE, ODDBALL_TYPE, SYMBOL_TYPE,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, on_non_existent};
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

impl Generate {
    pub unsafe fn CopyFastSmiOrObjectElements(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CopyFastSmiOrObjectElementsAssembler);
        CopyFastSmiOrObjectElementsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CopyFastSmiOrObjectElements".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            37,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::CopyFastSmiOrObjectElements);
        CopyFastSmiOrObjectElementsAssembler::GenerateCopyFastSmiOrObjectElementsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElementsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for CopyFastSmiOrObjectElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyFastSmiOrObjectElementsAssembler) {
        CopyFastSmiOrObjectElementsAssembler::dtor(this)
    }
}

impl CopyFastSmiOrObjectElementsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateCopyFastSmiOrObjectElementsImpl(this: *mut Self) {
        let js_object = Self::Parameter_JSObject(
            this,
            CopyFastSmiOrObjectElementsDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95122.p() }),
        );
        // Load the {object}s elements.
        let source = CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArrayBase_FixedArrayBase(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSObject(js_object),
                    offset_of!(JSObject, elements_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let target = CodeStubAssembler::CloneFixedArray(
            this as *mut CodeStubAssembler,
            source,
            Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(
                code_stub_assembler_extract_fixed_array_flag::kFixedArrays,
            ),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_object),
            offset_of!(JSObject, elements_) as i32,
            TNode_Object::new_FixedArrayBase(target),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(target),
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: CopyFastSmiOrObjectElementsDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSObject {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GrowFastDoubleElements(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GrowFastDoubleElementsAssembler);
        GrowFastDoubleElementsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GrowFastDoubleElements".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            49,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GrowFastDoubleElements);
        GrowFastDoubleElementsAssembler::GenerateGrowFastDoubleElementsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastDoubleElementsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GrowFastDoubleElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowFastDoubleElementsAssembler) { GrowFastDoubleElementsAssembler::dtor(this) }
}

impl GrowFastDoubleElementsAssembler {
    pub unsafe fn GenerateGrowFastDoubleElementsImpl(this: *mut Self) {
        let object = Self::Parameter_JSObject(
            this,
            GrowArrayElementsDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca99e.p() }),
        );
        let key = Self::Parameter_Smi(
            this,
            GrowArrayElementsDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52b75.p() }),
        );
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut elements = CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, object);
        elements = CodeStubAssembler::TryGrowElementsCapacity(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(object),
            elements,
            PACKED_DOUBLE_ELEMENTS,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, key),
            &raw mut runtime,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(elements),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        CodeAssembler::TailCallRuntime_TNode_JSObject_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGrowArrayElements,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            object,
            key,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: GrowArrayElementsDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSObject {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: GrowArrayElementsDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GrowFastSmiOrObjectElements(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GrowFastSmiOrObjectElementsAssembler);
        GrowFastSmiOrObjectElementsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GrowFastSmiOrObjectElements".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            64,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GrowFastSmiOrObjectElements);
        GrowFastSmiOrObjectElementsAssembler::GenerateGrowFastSmiOrObjectElementsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastSmiOrObjectElementsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GrowFastSmiOrObjectElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowFastSmiOrObjectElementsAssembler) {
        GrowFastSmiOrObjectElementsAssembler::dtor(this)
    }
}

impl GrowFastSmiOrObjectElementsAssembler {
    pub unsafe fn GenerateGrowFastSmiOrObjectElementsImpl(this: *mut Self) {
        let object = Self::Parameter_JSObject(
            this,
            GrowArrayElementsDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a1e2.p() }),
        );
        let key = Self::Parameter_Smi(
            this,
            GrowArrayElementsDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97f75.p() }),
        );
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut elements = CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, object);
        elements = CodeStubAssembler::TryGrowElementsCapacity(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(object),
            elements,
            PACKED_ELEMENTS,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, key),
            &raw mut runtime,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_FixedArrayBase(elements),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        CodeAssembler::TailCallRuntime_TNode_JSObject_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGrowArrayElements,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            object,
            key,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: GrowArrayElementsDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSObject {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: GrowArrayElementsDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ReturnReceiver(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ReturnReceiverAssembler);
        ReturnReceiverAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ReturnReceiver".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            79,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ReturnReceiver);
        ReturnReceiverAssembler::GenerateReturnReceiverImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnReceiverAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ReturnReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnReceiverAssembler) { ReturnReceiverAssembler::dtor(this) }
}

impl ReturnReceiverAssembler {
    pub unsafe fn GenerateReturnReceiverImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSAny(
            this,
            Builtin_ReturnReceiver_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e541.p() }),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_JSAny(receiver));
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn DebugBreakTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DebugBreakTrampolineAssembler);
        DebugBreakTrampolineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreakTrampoline".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            84,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::DebugBreakTrampoline);
        DebugBreakTrampolineAssembler::GenerateDebugBreakTrampolineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for DebugBreakTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakTrampolineAssembler) { DebugBreakTrampolineAssembler::dtor(this) }
}

impl DebugBreakTrampolineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDebugBreakTrampolineImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DebugBreakTrampoline_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf3b0.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            Builtin_DebugBreakTrampoline_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d5ef1.p() }),
        );
        let arg_count = Self::UncheckedParameter_Int32T(
            this,
            Builtin_DebugBreakTrampoline_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let dispatch_handle = Self::UncheckedParameter_JSDispatchHandleT(
            this,
            Builtin_DebugBreakTrampoline_InterfaceDescriptor::kJSDispatchHandle,
        );
        let expected_parameter_count = CodeAssembler::DynamicJSParameterCount(&raw mut (*this).base.base_CodeAssembler);
        let function = Self::Parameter_JSFunction(
            this,
            Builtin_DebugBreakTrampoline_InterfaceDescriptor::kJSTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57160.p() }),
        );
        // Check break-at-entry flag on the debug info.
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::debug_break_at_entry_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let shared = CodeAssembler_CheckedNode_Object_1::to_TNode_SharedFunctionInfo_SharedFunctionInfo(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSFunction(function),
                    offset_of!(JSFunction, shared_function_info_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let result = CodeAssembler_CheckedNode_Object_0::to_TNode_Object_Object(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_7972(
                &raw mut (*this).base.base_CodeAssembler,
                f.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
                make_pair_MachineType_399d(MachineType::TaggedPointer(), shared),
            ),
            rt::EMPTY.as_ptr(),
        ));
        let code: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_64ad2);
            CodeStubAssembler::Select_Object(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(this as *mut CodeStubAssembler, TNode_MaybeObject::new_Object(result)),
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_12e05(
                        t_1.p(),
                        DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113 {
                            this_: this,
                            context,
                            function,
                        },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_f4d21(
                        t_2.p(),
                        DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116 { result },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        CodeStubAssembler::TailCallJSCode_TNode_Code(
            this as *mut CodeStubAssembler,
            CodeAssembler::TrustedCast_Code_Object(
                &raw mut (*this).base.base_CodeAssembler,
                code,
                c"used in a call which will be checked via dispatch table".as_ptr(),
                rt::EMPTY.as_ptr(),
            ),
            context,
            function,
            new_target,
            arg_count,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_JSDispatchHandleT(
        this: *mut Self,
        index: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_JSDispatchHandleT {
        CodeAssembler::UncheckedParameter_JSDispatchHandleT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113 {
    pub this_: *mut DebugBreakTrampolineAssembler,
    pub context: TNode_Context,
    pub function: TNode_JSFunction,
}

impl DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_113 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        CodeAssembler::CallRuntime_Object_TNode_JSFunction(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            Runtime::kDebugBreakAtEntry,
            TNode_Object::new_Context((*this).context),
            (*this).function,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116 {
    pub result: TNode_Object,
}

impl DebugBreakTrampolineAssembler_GenerateDebugBreakTrampolineImpl_Lambda_116 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object { (*this).result }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierCodeStubAssembler {
    pub base: CodeStubAssembler,
}

impl WriteBarrierCodeStubAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn IsMarking(this: *mut Self) -> TNode_BoolT {
        let is_marking_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::heap_is_marking_flag_address(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        CodeAssembler::Word32NotEqual(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint8T(CodeAssembler::Load_Uint8T(
                &raw mut (*this).base.base_CodeAssembler,
                is_marking_addr.to_Node_ptr(),
            )),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
        )
    }

    #[inline]
    pub unsafe fn IsMinorMarking(this: *mut Self) -> TNode_BoolT {
        let is_marking_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::heap_is_marking_flag_address(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        CodeAssembler::Word32NotEqual(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Int32T::new_Uint8T(CodeAssembler::Load_Uint8T(
                    &raw mut (*this).base.base_CodeAssembler,
                    is_marking_addr.to_Node_ptr(),
                )),
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    isolate_marking_flag::kLocalMinorMarking as i32,
                ),
            )),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
        )
    }

    #[inline]
    pub unsafe fn IsSharedSpaceIsolate(this: *mut Self) -> TNode_BoolT {
        let is_shared_space_isolate_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::is_shared_space_isolate_flag_address(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        CodeAssembler::Word32NotEqual(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint8T(CodeAssembler::Load_Uint8T(
                &raw mut (*this).base.base_CodeAssembler,
                is_shared_space_isolate_addr.to_Node_ptr(),
            )),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
        )
    }

    #[inline]
    pub unsafe fn UsesSharedHeap(this: *mut Self) -> TNode_BoolT {
        let uses_shared_heap_addr = CodeAssembler::IsolateField(
            &raw mut (*this).base.base_CodeAssembler,
            isolate_field_id::kUsesSharedHeapFlag,
        );
        CodeAssembler::Word32NotEqual(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint8T(CodeAssembler::Load_Uint8T(
                &raw mut (*this).base.base_CodeAssembler,
                uses_shared_heap_addr.to_Node_ptr(),
            )),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
        )
    }

    #[inline]
    pub unsafe fn IsUnmarked(this: *mut Self, object: TNode_IntPtrT) -> TNode_BoolT {
        let mut cell = TNode_IntPtrT::new();
        let mut mask = TNode_IntPtrT::new();
        CodeStubAssembler::GetMarkBit(this as *mut CodeStubAssembler, object, &raw mut cell, &raw mut mask);
        // Marked only requires checking a single bit here.
        CodeAssembler::WordEqual(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_IntPtrT(&raw mut (*this).base.base_CodeAssembler, cell.to_Node_ptr()),
                mask,
            )),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
        )
    }

    #[inline]
    pub unsafe fn InsertIntoRememberedSet(
        this: *mut Self,
        object: TNode_IntPtrT,
        slot: TNode_IntPtrT,
        fp_mode: SaveFPRegsMode,
    ) {
        let mut slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_path,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(&raw mut slow_path);
        let mut next = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut next,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _next = rt::guard(&raw mut next);
        let chunk = CodeStubAssembler::MemoryChunkFromAddress(this as *mut CodeStubAssembler, object);
        let page = CodeStubAssembler::BasePageFromMemoryChunk(this as *mut CodeStubAssembler, chunk);
        // Load address of SlotSet
        let slot_set = Self::LoadSlotSet(this, page, &raw mut slow_path);
        let slot_offset = CodeAssembler::IntPtrSub_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, slot, chunk);
        let num_buckets_address = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            slot_set,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                BasicSlotSet_4::kNumBucketsSize as isize,
            ),
        );
        let num_buckets = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::Pointer(),
                num_buckets_address.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0).to_Node_ptr(),
            ),
        );
        // Load bucket
        let bucket =
            Self::LoadBucket(this, slot_set, TNode_WordT::new_IntPtrT(slot_offset), num_buckets, &raw mut slow_path);
        // Update cell
        Self::SetBitInCell(this, bucket, TNode_WordT::new_IntPtrT(slot_offset));
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow_path);
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::insert_remembered_set_function(),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_06aa(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, page),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, slot_offset),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
    }

    #[inline]
    pub unsafe fn LoadSlotSet(
        this: *mut Self,
        page: TNode_IntPtrT,
        slow_path: *mut CodeAssemblerLabel,
    ) -> TNode_IntPtrT {
        let slot_set = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::Pointer(),
                page.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    MutablePage::SlotSetOffset(OLD_TO_NEW),
                )
                .to_Node_ptr(),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(slot_set),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            slow_path,
            goto_hint::kNone,
        );
        slot_set
    }

    #[inline]
    pub unsafe fn LoadBucket(
        this: *mut Self,
        slot_set: TNode_IntPtrT,
        slot_offset: TNode_WordT,
        num_buckets: TNode_IntPtrT,
        slow_path: *mut CodeAssemblerLabel,
    ) -> TNode_IntPtrT {
        let bucket_index = CodeAssembler::WordShr(
            &raw mut (*this).base.base_CodeAssembler,
            slot_offset,
            BasicSlotSet_4::kBitsPerBucketLog2 + kTaggedSizeLog2,
        );
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                bucket_index,
                TNode_WordT::new_IntPtrT(num_buckets),
            ),
        );
        let bucket = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::Pointer(),
                slot_set.to_Node_ptr(),
                CodeAssembler::WordShl(&raw mut (*this).base.base_CodeAssembler, bucket_index, kSystemPointerSizeLog2)
                    .to_Node_ptr(),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(bucket),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            slow_path,
            goto_hint::kNone,
        );
        bucket
    }

    #[inline]
    pub unsafe fn SetBitInCell(this: *mut Self, bucket: TNode_IntPtrT, slot_offset: TNode_WordT) {
        // Load cell value
        let cell_offset = CodeAssembler::WordAnd(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordShr(
                &raw mut (*this).base.base_CodeAssembler,
                slot_offset,
                BasicSlotSet_4::kBitsPerCellLog2 + kTaggedSizeLog2 - BasicSlotSet_4::kCellSizeBytesLog2,
            ),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ((BasicSlotSet_4::kCellsPerBucket - 1) << BasicSlotSet_4::kCellSizeBytesLog2) as isize,
            )),
        );
        let cell_address = CodeAssembler::UncheckedCast_IntPtrT_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(bucket),
                cell_offset,
            ),
        );
        let old_cell_value = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeAssembler::Load_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                cell_address.to_Node_ptr(),
            )),
        );
        // Calculate new cell value
        let bit_index = CodeAssembler::WordAnd(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordShr(&raw mut (*this).base.base_CodeAssembler, slot_offset, kTaggedSizeLog2),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                (BasicSlotSet_4::kBitsPerCell - 1) as isize,
            )),
        );
        let new_cell_value = CodeAssembler::UncheckedCast_IntPtrT_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordOr_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                old_cell_value,
                CodeAssembler::WordShl_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                    TNode_IntegralT::new_WordT(bit_index),
                ),
            ),
        );
        // Update cell value
        CodeAssembler::StoreNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            machine_representation::kWord32,
            cell_address.to_Node_ptr(),
            CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, new_cell_value).to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        let mut marking_is_on = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut marking_is_on,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _marking_is_on = rt::guard(&raw mut marking_is_on);
        let mut marking_is_off = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut marking_is_off,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _marking_is_off = rt::guard(&raw mut marking_is_off);
        let mut next = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut next,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _next = rt::guard(&raw mut next);
        let slot = CodeAssembler::UncheckedParameter_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            WriteBarrierDescriptor::kSlotAddress,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::IsMarking(this)),
            &raw mut marking_is_on,
            &raw mut marking_is_off,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut marking_is_off);
        Self::GenerationalOrSharedBarrierSlow(this, slot, &raw mut next, fp_mode);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut marking_is_on);
        Self::WriteBarrierDuringMarking(this, slot, &raw mut next, fp_mode);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
    }

    #[inline]
    pub unsafe fn TrustedPointerWriteBarrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        // For this barrier, the slot contains an index into a pointer table and not
        // directly a pointer to a HeapObject. Further, the slot address is tagged
        // with the indirect pointer tag of the slot, so it cannot directly be
        // dereferenced but needs to be decoded first.
        let slot = CodeAssembler::UncheckedParameter_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            TrustedPointerWriteBarrierDescriptor::kSlotAddress,
        );
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TrustedPointerWriteBarrierDescriptor::kObject,
            ),
        );
        let tag = CodeAssembler::UncheckedParameter_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            TrustedPointerWriteBarrierDescriptor::kTrustedPointerTag,
        );
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::write_barrier_trusted_pointer_marking_from_code_function(),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_6eb4(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, object),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, slot),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, tag),
        );
    }

    #[inline]
    pub unsafe fn GenerationalOrSharedBarrierSlow(
        this: *mut Self,
        slot: TNode_IntPtrT,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        // When incremental marking is not on, the fast and out-of-line fast path of
        // the write barrier already checked whether we need to run the generational
        // or shared barrier slow path.
        let mut generational_barrier = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generational_barrier,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generational_barrier = rt::guard(&raw mut generational_barrier);
        let mut shared_barrier = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut shared_barrier,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shared_barrier = rt::guard(&raw mut shared_barrier);
        let value = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_HeapObject(CodeAssembler::Load_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                slot.to_Node_ptr(),
            )),
        );
        Self::InYoungGeneration(this, value, &raw mut generational_barrier, &raw mut shared_barrier);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut generational_barrier);
        if !FlagValues::sticky_mark_bits.to_bool() {}
        Self::GenerationalBarrierSlow(this, slot, next, fp_mode);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut shared_barrier);
        Self::SharedBarrierSlow(this, slot, next, fp_mode);
    }

    #[inline]
    pub unsafe fn GenerationalBarrierSlow(
        this: *mut Self,
        slot: TNode_IntPtrT,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        Self::InsertIntoRememberedSet(this, object, slot, fp_mode);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
    }

    #[inline]
    pub unsafe fn SharedBarrierSlow(
        this: *mut Self,
        slot: TNode_IntPtrT,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::shared_barrier_from_code_function(),
        );
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_06aa(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, object),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, slot),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
    }

    #[inline]
    pub unsafe fn WriteBarrierDuringMarking(
        this: *mut Self,
        slot: TNode_IntPtrT,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        // When incremental marking is on, we need to perform generational, shared
        // and incremental marking write barrier.
        let mut incremental_barrier = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut incremental_barrier,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _incremental_barrier = rt::guard(&raw mut incremental_barrier);
        Self::GenerationalOrSharedBarrierDuringMarking(this, slot, &raw mut incremental_barrier, fp_mode);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut incremental_barrier);
        Self::IncrementalWriteBarrier(this, slot, fp_mode);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
    }

    #[inline]
    pub unsafe fn GenerationalOrSharedBarrierDuringMarking(
        this: *mut Self,
        slot: TNode_IntPtrT,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        let mut generational_barrier_check = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generational_barrier_check,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generational_barrier_check = rt::guard(&raw mut generational_barrier_check);
        let mut shared_barrier_check = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut shared_barrier_check,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shared_barrier_check = rt::guard(&raw mut shared_barrier_check);
        let mut shared_barrier_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut shared_barrier_slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shared_barrier_slow = rt::guard(&raw mut shared_barrier_slow);
        let mut generational_barrier_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generational_barrier_slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generational_barrier_slow = rt::guard(&raw mut generational_barrier_slow);
        // During incremental marking we always reach this slow path, so we need to
        // check whether this is an old-to-new or old-to-shared reference.
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        if !FlagValues::sticky_mark_bits.to_bool() {
            // With sticky markbits we know everything will be old after the GC so no
            // need to check the age.
            Self::InYoungGenerationOrSharedHeap(this, object, next, &raw mut generational_barrier_check);
        } else {
            Self::InSharedHeap(this, object, next, &raw mut generational_barrier_check);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut generational_barrier_check);
        let value = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_HeapObject(CodeAssembler::Load_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                slot.to_Node_ptr(),
            )),
        );
        if !FlagValues::sticky_mark_bits.to_bool() {
            // With sticky markbits we know everything will be old after the GC so no
            // need to track old-to-new references.
            Self::InYoungGeneration(this, value, &raw mut generational_barrier_slow, &raw mut shared_barrier_check);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut generational_barrier_slow);
            Self::GenerationalBarrierSlow(this, slot, next, fp_mode);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut shared_barrier_check);
        }
        Self::InSharedHeap(this, value, &raw mut shared_barrier_slow, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut shared_barrier_slow);
        Self::SharedBarrierSlow(this, slot, next, fp_mode);
    }

    #[inline]
    pub unsafe fn InYoungGeneration(
        this: *mut Self,
        object: TNode_IntPtrT,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let object_is_young = CodeStubAssembler::IsPageFlagSet(
            this as *mut CodeStubAssembler,
            object,
            MemoryChunk::kIsInYoungGenerationMask.to_usize() as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(object_is_young),
            true_label,
            false_label,
            branch_hint::kNone,
        );
    }

    #[inline]
    pub unsafe fn InYoungGenerationOrSharedHeap(
        this: *mut Self,
        object: TNode_IntPtrT,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let object_is_young_or_shared = CodeStubAssembler::IsPageFlagSet(
            this as *mut CodeStubAssembler,
            object,
            op_or_Flags_Flag_usize_ref_Flags_Flag_usize_ref(
                MemoryChunk::kIsInYoungGenerationMask,
                MemoryChunk::kInSharedHeap,
            )
            .to_usize() as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(object_is_young_or_shared),
            true_label,
            false_label,
            branch_hint::kNone,
        );
    }

    #[inline]
    pub unsafe fn InSharedHeap(
        this: *mut Self,
        object: TNode_IntPtrT,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let object_is_shared = CodeStubAssembler::IsPageFlagSet(
            this as *mut CodeStubAssembler,
            object,
            MemoryChunk::kInSharedHeap.to_usize() as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(object_is_shared),
            true_label,
            false_label,
            branch_hint::kNone,
        );
    }

    #[inline]
    pub unsafe fn IncrementalWriteBarrierMinor(
        this: *mut Self,
        slot: TNode_IntPtrT,
        value: TNode_IntPtrT,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        let mut check_is_unmarked = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut check_is_unmarked,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _check_is_unmarked = rt::guard(&raw mut check_is_unmarked);
        if !FlagValues::sticky_mark_bits.to_bool() {
            // With sticky markbits, InYoungGeneration and IsUnmarked below are
            // equivalent.
            Self::InYoungGeneration(this, value, &raw mut check_is_unmarked, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_is_unmarked);
        }
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::IsUnmarked(this, value)),
            next,
            goto_hint::kNone,
        );
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::write_barrier_marking_from_code_function(),
        );
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_06aa(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, object),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, slot),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
    }

    #[inline]
    pub unsafe fn IncrementalWriteBarrierMajor(
        this: *mut Self,
        slot: TNode_IntPtrT,
        value: TNode_IntPtrT,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        let mut marking_cpp_slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut marking_cpp_slow_path,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _marking_cpp_slow_path = rt::guard(&raw mut marking_cpp_slow_path);
        Self::IsValueUnmarkedOrRecordSlot(this, value, &raw mut marking_cpp_slow_path, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut marking_cpp_slow_path);
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::write_barrier_marking_from_code_function(),
        );
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_06aa(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, object),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, slot),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
    }

    #[inline]
    pub unsafe fn IsValueUnmarkedOrRecordSlot(
        this: *mut Self,
        value: TNode_IntPtrT,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        // 1) IsUnmarked(value) || ....
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::IsUnmarked(this, value)),
            true_label,
            goto_hint::kNone,
        );
        // 2) OnEvacuationCandidate(value) &&
        //    !SkipEvacuationCandidateRecording(value)
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPageFlagSet(
                this as *mut CodeStubAssembler,
                value,
                MemoryChunk::kEvacuationCandidateMask.to_usize() as i32,
            )),
            false_label,
            goto_hint::kNone,
        );
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPageFlagSet(
                this as *mut CodeStubAssembler,
                object,
                MemoryChunk::kSkipEvacuationSlotsRecordingMask.to_usize() as i32,
            )),
            false_label,
            true_label,
            branch_hint::kNone,
        );
    }

    #[inline]
    pub unsafe fn IncrementalWriteBarrier(this: *mut Self, slot: TNode_IntPtrT, fp_mode: SaveFPRegsMode) {
        let mut next = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut next,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _next = rt::guard(&raw mut next);
        let mut write_into_shared_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut write_into_shared_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _write_into_shared_object = rt::guard(&raw mut write_into_shared_object);
        let mut write_into_local_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut write_into_local_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _write_into_local_object = rt::guard(&raw mut write_into_local_object);
        let mut local_object_and_value = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut local_object_and_value,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _local_object_and_value = rt::guard(&raw mut local_object_and_value);
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        let value = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_HeapObject(CodeAssembler::Load_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                slot.to_Node_ptr(),
            )),
        );
        // Without a shared heap, all objects are local. This is the fast path
        // always used when no shared heap exists.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::UsesSharedHeap(this)),
            &raw mut local_object_and_value,
            goto_hint::kNone,
        );
        // From the point-of-view of the shared space isolate (= the main isolate)
        // shared heap objects are just local objects.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::IsSharedSpaceIsolate(this)),
            &raw mut local_object_and_value,
            goto_hint::kNone,
        );
        // These checks here are now only reached by client isolates (= worker
        // isolates). Now first check whether incremental marking is activated for
        // that particular object's space. Incrementally marking might only be
        // enabled for either local or shared objects on client isolates.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPageFlagSet(
                this as *mut CodeStubAssembler,
                object,
                MemoryChunk::kIncrementalMarking.to_usize() as i32,
            )),
            &raw mut next,
            goto_hint::kNone,
        );
        // We now know that incremental marking is enabled for the given object.
        // Decide whether to run the shared or local incremental marking barrier.
        Self::InSharedHeap(this, object, &raw mut write_into_shared_object, &raw mut write_into_local_object);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut write_into_shared_object);
        // Run the shared incremental marking barrier.
        Self::IncrementalWriteBarrierShared(this, object, slot, value, fp_mode, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut write_into_local_object);
        // When writing into a local object we can ignore stores of shared object
        // values since for those no slot recording or marking is required.
        Self::InSharedHeap(this, value, &raw mut next, &raw mut local_object_and_value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut local_object_and_value);
        Self::IncrementalWriteBarrierLocal(this, slot, value, fp_mode, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
    }

    #[inline]
    pub unsafe fn IncrementalWriteBarrierShared(
        this: *mut Self,
        object: TNode_IntPtrT,
        slot: TNode_IntPtrT,
        value: TNode_IntPtrT,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        let mut shared_marking_cpp_slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut shared_marking_cpp_slow_path,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shared_marking_cpp_slow_path = rt::guard(&raw mut shared_marking_cpp_slow_path);
        Self::IsValueUnmarkedOrRecordSlot(this, value, &raw mut shared_marking_cpp_slow_path, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut shared_marking_cpp_slow_path);
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::write_barrier_shared_marking_from_code_function(),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_06aa(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, object),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, slot),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
    }

    #[inline]
    pub unsafe fn IncrementalWriteBarrierLocal(
        this: *mut Self,
        slot: TNode_IntPtrT,
        value: TNode_IntPtrT,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        let mut is_minor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_minor,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_minor = rt::guard(&raw mut is_minor);
        let mut is_major = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_major,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_major = rt::guard(&raw mut is_major);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::IsMinorMarking(this)),
            &raw mut is_minor,
            &raw mut is_major,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_minor);
        Self::IncrementalWriteBarrierMinor(this, slot, value, fp_mode, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_major);
        Self::IncrementalWriteBarrierMajor(this, slot, value, fp_mode, next);
    }

    #[inline]
    pub unsafe fn GenerateRecordWrite(this: *mut Self, fp_mode: SaveFPRegsMode) {
        Self::WriteBarrier(this, fp_mode);
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::write_barriers(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            ))),
            1,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn GenerateTrustedPointerBarrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        Self::TrustedPointerWriteBarrier(this, fp_mode);
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::write_barriers(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            ))),
            1,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn GenerateEphemeronKeyBarrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::ephemeron_key_write_barrier_function(),
        );
        let isolate_constant = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        // In this method we limit the allocatable registers so we have to use
        // UncheckedParameter. Parameter does not work because the checked cast
        // needs more registers.
        let address = CodeAssembler::UncheckedParameter_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            WriteBarrierDescriptor::kSlotAddress,
        );
        let object = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UncheckedParameter_Object(
                &raw mut (*this).base.base_CodeAssembler,
                WriteBarrierDescriptor::kObject,
            ),
        );
        CodeAssembler::CallCFunctionWithCallerSavedRegisters_63c7(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            MachineTypeOf_Int32T::value,
            fp_mode,
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, object),
            make_pair_MachineType_ref_1573(MachineTypeOf_IntPtrT::value, address),
            make_pair_MachineType_ref_b5e1(MachineTypeOf_ExternalReference::value, isolate_constant),
        );
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::write_barriers(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            ))),
            1,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
    }
}

impl Generate {
    pub unsafe fn RecordWriteSaveFP(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(RecordWriteSaveFPAssembler);
        RecordWriteSaveFPAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RecordWriteSaveFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            634,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::RecordWriteSaveFP);
        RecordWriteSaveFPAssembler::GenerateRecordWriteSaveFPImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl rt::Destroy for RecordWriteSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordWriteSaveFPAssembler) { RecordWriteSaveFPAssembler::dtor(this) }
}

impl RecordWriteSaveFPAssembler {
    pub unsafe fn GenerateRecordWriteSaveFPImpl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::GenerateRecordWrite(
            this as *mut WriteBarrierCodeStubAssembler,
            save_fp_regs_mode::kSave,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::ctor(this as *mut WriteBarrierCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WriteBarrierCodeStubAssembler::dtor(this as *mut WriteBarrierCodeStubAssembler);
    }
}

impl Generate {
    pub unsafe fn RecordWriteIgnoreFP(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(RecordWriteIgnoreFPAssembler);
        RecordWriteIgnoreFPAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RecordWriteIgnoreFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            638,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::RecordWriteIgnoreFP);
        RecordWriteIgnoreFPAssembler::GenerateRecordWriteIgnoreFPImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl rt::Destroy for RecordWriteIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordWriteIgnoreFPAssembler) { RecordWriteIgnoreFPAssembler::dtor(this) }
}

impl RecordWriteIgnoreFPAssembler {
    pub unsafe fn GenerateRecordWriteIgnoreFPImpl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::GenerateRecordWrite(
            this as *mut WriteBarrierCodeStubAssembler,
            save_fp_regs_mode::kIgnore,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::ctor(this as *mut WriteBarrierCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WriteBarrierCodeStubAssembler::dtor(this as *mut WriteBarrierCodeStubAssembler);
    }
}

impl Generate {
    pub unsafe fn TrustedPointerBarrierSaveFP(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TrustedPointerBarrierSaveFPAssembler);
        TrustedPointerBarrierSaveFPAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TrustedPointerBarrierSaveFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            642,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TrustedPointerBarrierSaveFP);
        TrustedPointerBarrierSaveFPAssembler::GenerateTrustedPointerBarrierSaveFPImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerBarrierSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl rt::Destroy for TrustedPointerBarrierSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerBarrierSaveFPAssembler) {
        TrustedPointerBarrierSaveFPAssembler::dtor(this)
    }
}

impl TrustedPointerBarrierSaveFPAssembler {
    pub unsafe fn GenerateTrustedPointerBarrierSaveFPImpl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::GenerateTrustedPointerBarrier(
            this as *mut WriteBarrierCodeStubAssembler,
            save_fp_regs_mode::kSave,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::ctor(this as *mut WriteBarrierCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WriteBarrierCodeStubAssembler::dtor(this as *mut WriteBarrierCodeStubAssembler);
    }
}

impl Generate {
    pub unsafe fn TrustedPointerBarrierIgnoreFP(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TrustedPointerBarrierIgnoreFPAssembler);
        TrustedPointerBarrierIgnoreFPAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TrustedPointerBarrierIgnoreFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            646,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TrustedPointerBarrierIgnoreFP);
        TrustedPointerBarrierIgnoreFPAssembler::GenerateTrustedPointerBarrierIgnoreFPImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerBarrierIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl rt::Destroy for TrustedPointerBarrierIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerBarrierIgnoreFPAssembler) {
        TrustedPointerBarrierIgnoreFPAssembler::dtor(this)
    }
}

impl TrustedPointerBarrierIgnoreFPAssembler {
    pub unsafe fn GenerateTrustedPointerBarrierIgnoreFPImpl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::GenerateTrustedPointerBarrier(
            this as *mut WriteBarrierCodeStubAssembler,
            save_fp_regs_mode::kIgnore,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::ctor(this as *mut WriteBarrierCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WriteBarrierCodeStubAssembler::dtor(this as *mut WriteBarrierCodeStubAssembler);
    }
}

impl Generate {
    pub unsafe fn EphemeronKeyBarrierSaveFP(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(EphemeronKeyBarrierSaveFPAssembler);
        EphemeronKeyBarrierSaveFPAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"EphemeronKeyBarrierSaveFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            650,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::EphemeronKeyBarrierSaveFP);
        EphemeronKeyBarrierSaveFPAssembler::GenerateEphemeronKeyBarrierSaveFPImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKeyBarrierSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl rt::Destroy for EphemeronKeyBarrierSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EphemeronKeyBarrierSaveFPAssembler) { EphemeronKeyBarrierSaveFPAssembler::dtor(this) }
}

impl EphemeronKeyBarrierSaveFPAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::ctor(this as *mut WriteBarrierCodeStubAssembler, state);
    }

    pub unsafe fn GenerateEphemeronKeyBarrierSaveFPImpl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::GenerateEphemeronKeyBarrier(
            this as *mut WriteBarrierCodeStubAssembler,
            save_fp_regs_mode::kSave,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WriteBarrierCodeStubAssembler::dtor(this as *mut WriteBarrierCodeStubAssembler);
    }
}

impl Generate {
    pub unsafe fn EphemeronKeyBarrierIgnoreFP(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(EphemeronKeyBarrierIgnoreFPAssembler);
        EphemeronKeyBarrierIgnoreFPAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"EphemeronKeyBarrierIgnoreFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            654,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::EphemeronKeyBarrierIgnoreFP);
        EphemeronKeyBarrierIgnoreFPAssembler::GenerateEphemeronKeyBarrierIgnoreFPImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKeyBarrierIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl rt::Destroy for EphemeronKeyBarrierIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EphemeronKeyBarrierIgnoreFPAssembler) {
        EphemeronKeyBarrierIgnoreFPAssembler::dtor(this)
    }
}

impl EphemeronKeyBarrierIgnoreFPAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::ctor(this as *mut WriteBarrierCodeStubAssembler, state);
    }

    pub unsafe fn GenerateEphemeronKeyBarrierIgnoreFPImpl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::GenerateEphemeronKeyBarrier(
            this as *mut WriteBarrierCodeStubAssembler,
            save_fp_regs_mode::kIgnore,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WriteBarrierCodeStubAssembler::dtor(this as *mut WriteBarrierCodeStubAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyBaseAssembler {
    pub base: AccessorAssembler,
}

impl DeletePropertyBaseAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessorAssembler::dtor(this as *mut AccessorAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AccessorAssembler::ctor(this as *mut AccessorAssembler, state);
    }

    #[inline]
    pub unsafe fn DictionarySpecificDelete(
        this: *mut Self,
        receiver: TNode_JSReceiver,
        properties: TNode_NameDictionary,
        key_index: TNode_IntPtrT,
        context: TNode_Context,
    ) {
        // Overwrite the entry itself (see NameDictionary::SetEntry).
        let filler = TNode_Hole::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base));
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*this).base.base,
            TNode_FixedArray::new_NameDictionary(properties),
            key_index,
            TNode_Object::new_Hole(filler),
            SKIP_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
            &raw mut (*this).base.base,
            properties,
            key_index,
            TNode_Object::new_Hole(filler),
            SKIP_WRITE_BARRIER,
        );
        CodeStubAssembler::StoreDetailsByKeyIndex_NameDictionary(
            &raw mut (*this).base.base,
            properties,
            key_index,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        // Update bookkeeping information (see NameDictionary::ElementRemoved).
        let nof = CodeStubAssembler::GetNumberOfElements_NameDictionary(&raw mut (*this).base.base, properties);
        let new_nof = CodeStubAssembler::SmiSub(
            &raw mut (*this).base.base,
            nof,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::SetNumberOfElements_NameDictionary(&raw mut (*this).base.base, properties, new_nof);
        let num_deleted =
            CodeStubAssembler::GetNumberOfDeletedElements_NameDictionary(&raw mut (*this).base.base, properties);
        let new_deleted = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base,
            num_deleted,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::SetNumberOfDeletedElements_NameDictionary(
            &raw mut (*this).base.base,
            properties,
            new_deleted,
        );
        // Shrink the dictionary if necessary (see NameDictionary::Shrink).
        let mut shrinking_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut shrinking_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shrinking_done = rt::guard(&raw mut shrinking_done);
        let capacity = CodeStubAssembler::GetCapacity_NameDictionary(&raw mut (*this).base.base, properties);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiGreaterThan(
                &raw mut (*this).base.base,
                new_nof,
                CodeStubAssembler::SmiShr(&raw mut (*this).base.base, capacity, 2),
            )),
            &raw mut shrinking_done,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiLessThan(
                &raw mut (*this).base.base,
                new_nof,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 16),
            )),
            &raw mut shrinking_done,
            goto_hint::kNone,
        );
        let new_properties = CodeAssembler_CheckedNode_Object_1::to_TNode_NameDictionary_NameDictionary(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_NameDictionary(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kShrinkNameDictionary,
                    TNode_Object::new_Context(context),
                    properties,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSReceiverPropertiesOrHash(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            TNode_f673::new_NameDictionary(new_properties),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut shrinking_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut shrinking_done);
    }

    #[inline]
    pub unsafe fn DeleteDictionaryProperty_NameDictionary(
        this: *mut Self,
        receiver: TNode_JSReceiver,
        properties: TNode_NameDictionary,
        name: TNode_Name,
        context: TNode_Context,
        dont_delete: *mut CodeAssemblerLabel,
        notfound: *mut CodeAssemblerLabel,
    ) {
        let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(
            &raw mut var_name_index,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_name_index = rt::guard(&raw mut var_name_index);
        let mut dictionary_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut dictionary_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw mut var_name_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _dictionary_found = rt::guard(&raw mut dictionary_found);
        CodeStubAssembler::NameDictionaryLookup_NameDictionary(
            &raw mut (*this).base.base,
            properties,
            name,
            &raw mut dictionary_found,
            &raw mut var_name_index,
            notfound,
            CodeStubAssembler::kFindExisting,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut dictionary_found);
        let key_index = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index);
        let details =
            CodeStubAssembler::LoadDetailsByKeyIndex_NameDictionary(&raw mut (*this).base.base, properties, key_index);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(details),
                PropertyDetails::kAttributesDontDeleteMask as u32,
            )),
            dont_delete,
            goto_hint::kNone,
        );
        Self::DictionarySpecificDelete(this, receiver, properties, key_index, context);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base)),
        );
    }
}

impl Generate {
    pub unsafe fn DeleteProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DeletePropertyAssembler);
        DeletePropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DeleteProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            991,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base, builtin::DeleteProperty);
        DeletePropertyAssembler::GenerateDeletePropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyAssembler {
    pub base: DeletePropertyBaseAssembler,
}

impl rt::Destroy for DeletePropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertyAssembler) { DeletePropertyAssembler::dtor(this) }
}

impl DeletePropertyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DeletePropertyBaseAssembler::ctor(this as *mut DeletePropertyBaseAssembler, state);
    }

    pub unsafe fn GenerateDeletePropertyImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            DeletePropertyDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_90eda.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            DeletePropertyDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1271f.p() }),
        );
        let language_mode = Self::Parameter_Smi(
            this,
            DeletePropertyDescriptor::kLanguageMode,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d4618.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            DeletePropertyDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3f454.p() }),
        );
        let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(
            &raw mut var_index,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(&raw mut var_index);
        let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
        TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut (*this).base.base.base.base_CodeAssembler);
        let _var_unique = rt::guard(&raw mut var_unique);
        let mut if_index = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_index,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            &raw mut var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_index = rt::guard(&raw mut if_index);
        let mut if_unique_name = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_unique_name,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_unique_name = rt::guard(&raw mut if_unique_name);
        let mut if_notunique = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notunique,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notunique = rt::guard(&raw mut if_notunique);
        let mut if_notfound = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notfound,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notfound = rt::guard(&raw mut if_notfound);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow = rt::guard(&raw mut slow);
        let mut if_proxy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_proxy,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_proxy = rt::guard(&raw mut if_proxy);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode_MaybeObject::new_Object(receiver),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        let receiver_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base.base, receiver_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode_Int32T::new_Uint16T(instance_type),
                JS_PROXY_TYPE as i32,
            )),
            &raw mut if_proxy,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                &raw mut (*this).base.base.base,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        CodeStubAssembler::TryToName(
            &raw mut (*this).base.base.base,
            key,
            &raw mut if_index,
            &raw mut var_index,
            &raw mut if_unique_name,
            &raw mut var_unique,
            &raw mut slow,
            &raw mut if_notunique,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_index);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97d7f.p() }),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut slow);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_unique_name);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"key is unique name".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9c6f3.p() }),
                ),
            );
            CodeStubAssembler::CheckForAssociatedProtector(
                &raw mut (*this).base.base.base,
                TypedCodeAssemblerVariable_Name::value(&raw const var_unique),
                &raw mut slow,
            );
            let mut dictionary = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut dictionary,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary = rt::guard(&raw mut dictionary);
            let mut dont_delete = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut dont_delete,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dont_delete = rt::guard(&raw mut dont_delete);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDictionaryMap(
                    &raw mut (*this).base.base.base,
                    receiver_map,
                )),
                &raw mut dictionary,
                goto_hint::kNone,
            );
            // Fast properties need to clear recorded slots and mark the deleted
            // property as mutable, which can only be done in C++.
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut slow);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut dictionary);
            AccessorAssembler::InvalidateValidityCellIfPrototype(
                &raw mut (*this).base.base,
                receiver_map,
                optional_TNode_Uint32T::new(nullopt),
            );
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(
                        &raw mut (*this).base.base.base,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base.base.base_CodeAssembler,
                                receiver,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            DeletePropertyBaseAssembler::DeleteDictionaryProperty_NameDictionary(
                this as *mut DeletePropertyBaseAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
                properties,
                TypedCodeAssemblerVariable_Name::value(&raw const var_unique),
                context,
                &raw mut dont_delete,
                &raw mut if_notfound,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut dont_delete);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiNotEqual(
                    &raw mut (*this).base.base.base,
                    language_mode,
                    CodeAssembler::SmiConstant_LanguageMode(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        language_mode::kSloppy,
                    ),
                )),
                &raw mut slow,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut (*this).base.base.base)),
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_notunique);
        // If the string was not found in the string table, then no object can
        // have a property with that name.
        CodeStubAssembler::TryInternalizeString(
            &raw mut (*this).base.base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            &raw mut if_index,
            &raw mut var_index,
            &raw mut if_unique_name,
            &raw mut var_unique,
            &raw mut if_notfound,
            &raw mut slow,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_notfound);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_proxy);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_TNode_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::ToName,
                TNode_Object::new_Context(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_HeapObject::new_Name(name),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallBuiltin_TNode_Object_20c3(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::ProxyDeleteProperty,
            TNode_Object::new_Context(context),
            receiver,
            name,
            language_mode,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut slow);
        CodeAssembler::TailCallRuntime_TNode_Object_2a83(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            Runtime::kDeleteProperty,
            TNode_Object::new_Context(context),
            receiver,
            key,
            language_mode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: DeletePropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: DeletePropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: DeletePropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeletePropertyBaseAssembler::dtor(this as *mut DeletePropertyBaseAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssembler {
    pub base: CodeStubAssembler,
}

impl SetOrCopyDataPropertiesAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn AllocateJsObjectTarget(this: *mut Self, context: TNode_Context) -> TNode_JSObject {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let object_function =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::OBJECT_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(this as *mut CodeStubAssembler, object_function),
            rt::EMPTY.as_ptr(),
        ));
        let target = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        target
    }

    #[inline]
    pub unsafe fn SetOrCopyDataProperties(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSReceiver,
        source: TNode_Object,
        if_runtime: *mut CodeAssemblerLabel,
        excluded_property_count: optional_TNode_IntPtrT,
        excluded_property_base: optional_TNode_IntPtrT,
        use_set: bool,
    ) -> TNode_Object {
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_noelements = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_noelements,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_noelements = rt::guard(&raw mut if_noelements);
        let mut if_sourcenotjsobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_sourcenotjsobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_sourcenotjsobject = rt::guard(&raw mut if_sourcenotjsobject);
        // JSPrimitiveWrapper wrappers for numbers don't have any enumerable own
        // properties, so we can immediately skip the whole operation if {source} is
        // a Smi.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(source),
            )),
            &raw mut if_done,
            goto_hint::kNone,
        );
        // Otherwise check if {source} is a proper JSObject, and if not, defer
        // to testing for non-empty strings below.
        let source_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        let source_instance_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, source_map);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSObjectInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(source_instance_type),
            )),
            &raw mut if_sourcenotjsobject,
            goto_hint::kNone,
        );
        let source_elements = CodeStubAssembler::LoadElements(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                this as *mut CodeStubAssembler,
                TNode_Object::new_FixedArrayBase(source_elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc936.p() }),
            )),
            &raw mut if_noelements,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptySlowElementDictionary(
                this as *mut CodeStubAssembler,
                TNode_Object::new_FixedArrayBase(source_elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d835.p() }),
            )),
            &raw mut if_noelements,
            if_runtime,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_noelements);
        // If the target is deprecated, the object will be updated on first
        // store. If the source for that store equals the target, this will
        // invalidate the cached representation of the source. Handle this case
        // in runtime.
        let target_map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSReceiver(target));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(this as *mut CodeStubAssembler, target_map)),
            if_runtime,
            goto_hint::kNone,
        );
        if use_set {
            let target_is_simple_receiver = TorqueGeneratedExportedMacrosAssembler::IsSimpleObjectMap(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                target_map,
            );
            {
                rt::large_temp!(t_1, __Cr_function_fn_3cf56);
                CodeStubAssembler::ForEachEnumerableOwnProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    source_map,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                    kEnumerationOrder,
                    {
                        __Cr_function_fn_3cf56::__Cr_ctor_Lambda_void_Lambda_647_88bc6(
                            t_1.p(),
                            SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128 {
                                this_: this,
                                context,
                                target,
                                target_is_simple_receiver,
                            },
                        );
                        t_1.live()
                    },
                    if_runtime,
                );
            }
        } else {
            {
                rt::large_temp!(t_2, __Cr_function_fn_3cf56);
                CodeStubAssembler::ForEachEnumerableOwnProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    source_map,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                    kEnumerationOrder,
                    {
                        __Cr_function_fn_3cf56::__Cr_ctor_Lambda_void_Lambda_647_3036c(
                            t_2.p(),
                            SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137 {
                                this_: this,
                                excluded_property_count,
                                excluded_property_base,
                                context,
                                target,
                            },
                        );
                        t_2.live()
                    },
                    if_runtime,
                );
            }
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_sourcenotjsobject);
        // Handle other JSReceivers in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiverInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(source_instance_type),
            )),
            if_runtime,
            goto_hint::kNone,
        );
        // Non-empty strings are the only non-JSReceivers that need to be
        // handled explicitly by Object.assign() and CopyDataProperties.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(source_instance_type),
            )),
            &raw mut if_done,
            goto_hint::kNone,
        );
        let source_length = CodeStubAssembler::LoadStringLengthAsWord32(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(source_length),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut if_done,
            if_runtime,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        TNode_Object::new_JSReceiver(target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128 {
    pub this_: *mut SetOrCopyDataPropertiesAssembler,
    pub context: TNode_Context,
    pub target: TNode_JSReceiver,
    pub target_is_simple_receiver: TNode_BoolT,
}

impl SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1128 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TNode_Name, value: *mut __Cr_function_fn_64ad2) {
        KeyedStoreGenericGenerator::SetProperty_TNode_JSReceiver(
            CodeAssembler::state(&raw mut (*(*this).this_).base.base_CodeAssembler),
            (*this).context,
            (*this).target,
            (*this).target_is_simple_receiver,
            key,
            __Cr_function_fn_64ad2::call(value),
            language_mode::kStrict,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137 {
    pub this_: *mut SetOrCopyDataPropertiesAssembler,
    pub excluded_property_count: optional_TNode_IntPtrT,
    pub excluded_property_base: optional_TNode_IntPtrT,
    pub context: TNode_Context,
    pub target: TNode_JSReceiver,
}

impl SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_1137 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut key: TNode_Name, value: *mut __Cr_function_fn_64ad2) {
        let mut skip = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut skip,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _skip = rt::guard(&raw mut skip);
        if (*this).excluded_property_count.base.base.base.base.base.has_value() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_dc6de);
                CodeStubAssembler::BuildFastLoop_IntPtrT(
                    (*this).this_ as *mut CodeStubAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0),
                    *optional_TNode_IntPtrT::value(&raw const (*this).excluded_property_count),
                    {
                        __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_8e651(
                            t_1.p(),
                            SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda {
                                this_: (*this).this_,
                                excluded_property_base: &raw const (*this).excluded_property_base,
                                key: &raw mut key,
                                skip: &raw mut skip,
                            },
                        );
                        t_1.live()
                    },
                    1,
                    CodeStubAssembler::kNoLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
        }
        CodeAssembler::CallBuiltin_Object_e361(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            builtin::CreateDataProperty,
            TNode_Object::new_Context((*this).context),
            (*this).target,
            key,
            __Cr_function_fn_64ad2::call(value),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, &raw mut skip);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut skip);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda {
    pub this_: *mut SetOrCopyDataPropertiesAssembler,
    pub excluded_property_base: *const optional_TNode_IntPtrT,
    pub key: *mut TNode_Name,
    pub skip: *mut CodeAssemblerLabel,
}

impl SetOrCopyDataPropertiesAssembler_SetOrCopyDataProperties_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let offset = CodeAssembler::Signed(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(
                (*this).this_ as *mut CodeStubAssembler,
                index,
            )),
        );
        let location = CodeAssembler::Signed(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *optional_TNode_IntPtrT::value((*this).excluded_property_base),
                offset,
            )),
        );
        let property =
            CodeAssembler::LoadFullTagged(&raw mut (*(*this).this_).base.base_CodeAssembler, location.to_Node_ptr());
        let mut continue_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut continue_label,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _continue_label = rt::guard(&raw mut continue_label);
        CodeStubAssembler::BranchIfSameValue(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_Object::new_Name(*(*this).key),
            property,
            (*this).skip,
            &raw mut continue_label,
            code_stub_assembler_same_value_mode::kFull,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut continue_label);
    }
}

impl Generate {
    pub unsafe fn CopyDataPropertiesWithExcludedPropertiesOnStack(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CopyDataPropertiesWithExcludedPropertiesOnStackAssembler);
        CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CopyDataPropertiesWithExcludedPropertiesOnStack".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1186,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
        );
        CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::GenerateCopyDataPropertiesWithExcludedPropertiesOnStackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl rt::Destroy for CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesWithExcludedPropertiesOnStackAssembler) {
        CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::dtor(this)
    }
}

impl CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::ctor(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }

    pub unsafe fn GenerateCopyDataPropertiesWithExcludedPropertiesOnStackImpl(this: *mut Self) {
        let source =
            Self::UncheckedParameter_Object(this, CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor::kSource);
        let excluded_property_count = Self::UncheckedParameter_IntPtrT(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor::kExcludedPropertyCount,
        );
        let excluded_properties = Self::UncheckedParameter_IntPtrT(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor::kExcludedPropertyBase,
        );
        let context = Self::Parameter_Context(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_31d4d.p() }),
        );
        // first check undefine or null
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_runtime = rt::guard(&raw mut if_runtime);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(&raw mut (*this).base.base, source)),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        let target = TNode_JSReceiver::new_JSObject(SetOrCopyDataPropertiesAssembler::AllocateJsObjectTarget(
            this as *mut SetOrCopyDataPropertiesAssembler,
            context,
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            SetOrCopyDataPropertiesAssembler::SetOrCopyDataProperties(
                this as *mut SetOrCopyDataPropertiesAssembler,
                context,
                target,
                source,
                &raw mut if_runtime,
                optional_TNode_IntPtrT::__Cr_new_TNode_IntPtrT_ref_0_TNode_IntPtrT_ref_389_43af5(
                    excluded_property_count,
                ),
                optional_TNode_IntPtrT::__Cr_new_TNode_IntPtrT_ref_0_TNode_IntPtrT_ref_389_43af5(excluded_properties),
                false,
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_runtime);
        CodeAssembler::TailCallRuntime_TNode_Object_TNode_Smi_TNode_Smi(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kCopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode_Object::new_Context(context),
            source,
            CodeStubAssembler::SmiTag(&raw mut (*this).base.base, excluded_property_count),
            CodeAssembler::BitcastWordToTaggedSigned(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(excluded_properties),
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Object(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor_ParameterIndices,
    ) -> TNode_Object {
        CodeAssembler::UncheckedParameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::dtor(this as *mut SetOrCopyDataPropertiesAssembler);
    }
}

impl Generate {
    pub unsafe fn CopyDataPropertiesWithExcludedProperties(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CopyDataPropertiesWithExcludedPropertiesAssembler);
        CopyDataPropertiesWithExcludedPropertiesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CopyDataPropertiesWithExcludedProperties".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1216,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CopyDataPropertiesWithExcludedProperties,
        );
        CopyDataPropertiesWithExcludedPropertiesAssembler::GenerateCopyDataPropertiesWithExcludedPropertiesImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesWithExcludedPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl rt::Destroy for CopyDataPropertiesWithExcludedPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesWithExcludedPropertiesAssembler) {
        CopyDataPropertiesWithExcludedPropertiesAssembler::dtor(this)
    }
}

impl CopyDataPropertiesWithExcludedPropertiesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::ctor(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }

    pub unsafe fn GenerateCopyDataPropertiesWithExcludedPropertiesImpl(this: *mut Self) {
        let source = Self::UncheckedParameter_Object(this, CopyDataPropertiesWithExcludedPropertiesDescriptor::kSource);
        let excluded_property_count_smi = Self::UncheckedParameter_Smi(
            this,
            CopyDataPropertiesWithExcludedPropertiesDescriptor::kExcludedPropertyCount,
        );
        let context = Self::Parameter_Context(
            this,
            CopyDataPropertiesWithExcludedPropertiesDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aa2ae.p() }),
        );
        let excluded_property_count =
            CodeStubAssembler::SmiToIntPtr(&raw mut (*this).base.base, excluded_property_count_smi);
        let mut arguments = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut arguments,
            &raw mut (*this).base.base,
            excluded_property_count,
        );
        let excluded_properties = CodeAssembler::ReinterpretCast_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubArguments::AtIndexPtr(
                &raw const arguments,
                CodeAssembler::IntPtrSub_TNode_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    excluded_property_count,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 2),
                ),
            )
            .to_Node_ptr(),
        );
        CodeStubArguments::PopAndReturn(
            &raw mut arguments,
            CodeAssembler::CallBuiltin_JSAny_ee6b(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
                TNode_Object::new_Context(context),
                source,
                excluded_property_count,
                excluded_properties,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Object(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptor_ParameterIndices,
    ) -> TNode_Object {
        CodeAssembler::UncheckedParameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Smi(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptor_ParameterIndices,
    ) -> TNode_Smi {
        CodeAssembler::UncheckedParameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::dtor(this as *mut SetOrCopyDataPropertiesAssembler);
    }
}

impl Generate {
    pub unsafe fn CopyDataProperties(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CopyDataPropertiesAssembler);
        CopyDataPropertiesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CopyDataProperties".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1236,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CopyDataProperties);
        CopyDataPropertiesAssembler::GenerateCopyDataPropertiesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl rt::Destroy for CopyDataPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesAssembler) { CopyDataPropertiesAssembler::dtor(this) }
}

impl CopyDataPropertiesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::ctor(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }

    pub unsafe fn GenerateCopyDataPropertiesImpl(this: *mut Self) {
        let target = Self::Parameter_JSObject(
            this,
            CopyDataPropertiesDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39516.p() }),
        );
        let source = Self::Parameter_Object(
            this,
            CopyDataPropertiesDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36e27.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CopyDataPropertiesDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e9d2b.p() }),
        );
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_runtime = rt::guard(&raw mut if_runtime);
        SetOrCopyDataPropertiesAssembler::SetOrCopyDataProperties(
            this as *mut SetOrCopyDataPropertiesAssembler,
            context,
            TNode_JSReceiver::new_JSObject(target),
            source,
            &raw mut if_runtime,
            optional_TNode_IntPtrT::new(nullopt),
            optional_TNode_IntPtrT::new(nullopt),
            false,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_runtime);
        CodeAssembler::TailCallRuntime_TNode_JSObject_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kCopyDataProperties,
            TNode_Object::new_Context(context),
            target,
            source,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CopyDataPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: CopyDataPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSObject {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CopyDataPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::dtor(this as *mut SetOrCopyDataPropertiesAssembler);
    }
}

impl Generate {
    pub unsafe fn SetDataProperties(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SetDataPropertiesAssembler);
        SetDataPropertiesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetDataProperties".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1252,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::SetDataProperties);
        SetDataPropertiesAssembler::GenerateSetDataPropertiesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl rt::Destroy for SetDataPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetDataPropertiesAssembler) { SetDataPropertiesAssembler::dtor(this) }
}

impl SetDataPropertiesAssembler {
    pub unsafe fn GenerateSetDataPropertiesImpl(this: *mut Self) {
        let target = Self::Parameter_JSReceiver(
            this,
            SetDataPropertiesDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_af3f9.p() }),
        );
        let source = Self::Parameter_Object(
            this,
            SetDataPropertiesDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7dd24.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            SetDataPropertiesDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5bfbe.p() }),
        );
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_runtime = rt::guard(&raw mut if_runtime);
        CodeStubAssembler::GotoIfForceSlowPath(&raw mut (*this).base.base, &raw mut if_runtime);
        SetOrCopyDataPropertiesAssembler::SetOrCopyDataProperties(
            this as *mut SetOrCopyDataPropertiesAssembler,
            context,
            target,
            source,
            &raw mut if_runtime,
            optional_TNode_IntPtrT::new(nullopt),
            optional_TNode_IntPtrT::new(nullopt),
            true,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_runtime);
        CodeAssembler::TailCallRuntime_TNode_JSReceiver_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kSetDataProperties,
            TNode_Object::new_Context(context),
            target,
            source,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: SetDataPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: SetDataPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSReceiver {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: SetDataPropertiesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::ctor(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::dtor(this as *mut SetOrCopyDataPropertiesAssembler);
    }
}

impl Generate {
    pub unsafe fn ForInEnumerate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForInEnumerateAssembler);
        ForInEnumerateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInEnumerate".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1267,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ForInEnumerate);
        ForInEnumerateAssembler::GenerateForInEnumerateImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ForInEnumerateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInEnumerateAssembler) { ForInEnumerateAssembler::dtor(this) }
}

impl ForInEnumerateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateForInEnumerateImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSReceiver(
            this,
            ForInEnumerateDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87857.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ForInEnumerateDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d3082.p() }),
        );
        let mut if_empty = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_empty,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_empty = rt::guard(&raw mut if_empty);
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_runtime = rt::guard(&raw mut if_runtime);
        let receiver_map = CodeStubAssembler::CheckEnumCache(
            this as *mut CodeStubAssembler,
            receiver,
            &raw mut if_empty,
            &raw mut if_runtime,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Map(receiver_map),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_empty);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_runtime);
        CodeAssembler::TailCallRuntime_TNode_JSReceiver(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kForInEnumerate,
            TNode_Object::new_Context(context),
            receiver,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForInEnumerateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: ForInEnumerateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSReceiver {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ForInPrepare(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForInPrepareAssembler);
        ForInPrepareAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInPrepare".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1282,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ForInPrepare);
        ForInPrepareAssembler::GenerateForInPrepareImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInPrepareAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ForInPrepareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInPrepareAssembler) { ForInPrepareAssembler::dtor(this) }
}

impl ForInPrepareAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateForInPrepareImpl(this: *mut Self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator = Self::Parameter_HeapObject(
            this,
            ForInPrepareDescriptor::kEnumerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_477e9.p() }),
        );
        let index = Self::Parameter_TaggedIndex(
            this,
            ForInPrepareDescriptor::kVectorIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99c97.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            ForInPrepareDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe5ce.p() }),
        );
        let vector_index = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeStubAssembler::TaggedIndexToIntPtr(this as *mut CodeStubAssembler, index)),
        );
        let mut cache_array = TNode_51b6::new();
        let mut cache_length = TNode_Smi::new();
        CodeStubAssembler::ForInPrepare(
            this as *mut CodeStubAssembler,
            enumerator,
            vector_index,
            TNode_HeapObject::new_FeedbackVector(feedback_vector),
            &raw mut cache_array,
            &raw mut cache_length,
            update_feedback_mode::kGuaranteedFeedback,
        );
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_0613(cache_array),
            TNode_Object::new_Smi(cache_length),
        );
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: ForInPrepareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: ForInPrepareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_HeapObject {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_TaggedIndex(
        this: *mut Self,
        index: ForInPrepareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ForInFilter(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForInFilterAssembler);
        ForInFilterAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInFilter".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1296,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ForInFilter);
        ForInFilterAssembler::GenerateForInFilterImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInFilterAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ForInFilterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInFilterAssembler) { ForInFilterAssembler::dtor(this) }
}

impl ForInFilterAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateForInFilterImpl(this: *mut Self) {
        let key = Self::Parameter_String_(
            this,
            ForInFilterDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37f6e.p() }),
        );
        let object = Self::Parameter_JSAnyNotSmi(
            this,
            ForInFilterDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5436e.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ForInFilterDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1eacd.p() }),
        );
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_false = rt::guard(&raw mut if_false);
        let result = TNode_Oddball::new_Boolean(CodeStubAssembler::HasProperty(
            this as *mut CodeStubAssembler,
            context,
            TNode_JSAny::new_JSAnyNotSmi(object),
            TNode_Object::new_String_(key),
            CodeStubAssembler::kForInHasProperty,
        ));
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTrue(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Oddball(result),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_891cb.p() }),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_String_(key));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForInFilterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: ForInFilterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAnyNotSmi(
        this: *mut Self,
        index: ForInFilterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAnyNotSmi {
        CodeAssembler::Parameter_JSAnyNotSmi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn SameValue(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SameValueAssembler);
        SameValueAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SameValue".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1312,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::SameValue);
        SameValueAssembler::GenerateSameValueImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for SameValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SameValueAssembler) { SameValueAssembler::dtor(this) }
}

impl SameValueAssembler {
    pub unsafe fn GenerateSameValueImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3eb99.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b14ab.p() }),
        );
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_false = rt::guard(&raw mut if_false);
        CodeStubAssembler::BranchIfSameValue(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            &raw mut if_true,
            &raw mut if_false,
            code_stub_assembler_same_value_mode::kFull,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn SameValueNumbersOnly(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SameValueNumbersOnlyAssembler);
        SameValueNumbersOnlyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SameValueNumbersOnly".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1326,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::SameValueNumbersOnly);
        SameValueNumbersOnlyAssembler::GenerateSameValueNumbersOnlyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnlyAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for SameValueNumbersOnlyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SameValueNumbersOnlyAssembler) { SameValueNumbersOnlyAssembler::dtor(this) }
}

impl SameValueNumbersOnlyAssembler {
    pub unsafe fn GenerateSameValueNumbersOnlyImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b8cd.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a99e1.p() }),
        );
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_false = rt::guard(&raw mut if_false);
        CodeStubAssembler::BranchIfSameValue(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            &raw mut if_true,
            &raw mut if_false,
            code_stub_assembler_same_value_mode::kNumbersOnly,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppBuiltinsAdaptorAssembler {
    pub base: CodeStubAssembler,
}

impl CppBuiltinsAdaptorAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdaptor(this: *mut Self, formal_parameter_count: i32) {
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            CppBuiltinAdaptorDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a27ef.p() }),
        );
        let target = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            CppBuiltinAdaptorDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f57c2.p() }),
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CppBuiltinAdaptorDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a027d.p() }),
        );
        let c_function = CodeAssembler::UncheckedParameter_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            CppBuiltinAdaptorDescriptor::kCFunction as i32,
        );
        let actual_argc = CodeAssembler::UncheckedParameter_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            CppBuiltinAdaptorDescriptor::kActualArgumentsCount as i32,
        );
        // The code below relies on |actual_argc| to include receiver.
        let mut pushed_argc = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor_TNode_Int32T(
            &raw mut pushed_argc,
            actual_argc,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _pushed_argc = rt::guard(&raw mut pushed_argc);
        if formal_parameter_count > JSParameterCount(0) {
            let formal_count =
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, formal_parameter_count);
            // The number of arguments pushed is the maximum of actual arguments count
            // and formal parameters count.
            let mut done_argc = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done_argc,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_argc = rt::guard(&raw mut done_argc);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(TypedCodeAssemblerVariable_Int32T::value(&raw const pushed_argc)),
                    TNode_Word32T::new_Int32T(formal_count),
                )),
                &raw mut done_argc,
                goto_hint::kNone,
            );
            // Update pushed args.
            TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut pushed_argc, formal_count);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done_argc);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_argc);
        }
        // Update arguments count for CEntry to contain the number of arguments
        // including the receiver and the extra arguments.
        // Use UniqueInt32Constant instead of Int32Constant here in order to ensure
        // that the graph structure does not depend on the actual kNumExtraArgs value
        // (Int32Constant uses cached nodes).
        let argc = CodeAssembler::Int32Add(
            &raw mut (*this).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_Int32T::value(&raw const pushed_argc),
            CodeAssembler::UniqueInt32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                BuiltinExitFrameConstants::kNumExtraArgs,
            ),
        );
        let builtin_exit_frame: bool = true;
        let switch_to_central_stack: bool = false;
        let centry = Builtins::CEntry(1, argv_mode::kStack, builtin_exit_frame, switch_to_central_stack);
        // Code generator will take care of pushing padding on arm64.
        // Unconditionally push argc, target and new target as extra stack arguments.
        // They will be used by stack frame iterators when constructing stack trace.
        CodeAssembler::TailCallBuiltin_TNode_Int32T_eb57(
            &raw mut (*this).base.base_CodeAssembler,
            centry,
            TNode_Object::new_Context(context),
            argc,
            c_function,
            new_target,
            target,
            CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, argc),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame0Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame0Assembler) {
        AdaptorWithBuiltinExitFrame0Assembler::dtor(this)
    }
}

impl AdaptorWithBuiltinExitFrame0Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::ctor(this as *mut CppBuiltinsAdaptorAssembler, state);
    }

    pub unsafe fn GenerateAdaptorWithBuiltinExitFrame0Impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::GenerateAdaptor(this as *mut CppBuiltinsAdaptorAssembler, JSParameterCount(0));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppBuiltinsAdaptorAssembler::dtor(this as *mut CppBuiltinsAdaptorAssembler); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame0(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AdaptorWithBuiltinExitFrame0Assembler);
        AdaptorWithBuiltinExitFrame0Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AdaptorWithBuiltinExitFrame0".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1417,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AdaptorWithBuiltinExitFrame0);
        AdaptorWithBuiltinExitFrame0Assembler::GenerateAdaptorWithBuiltinExitFrame0Impl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame1Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame1Assembler) {
        AdaptorWithBuiltinExitFrame1Assembler::dtor(this)
    }
}

impl AdaptorWithBuiltinExitFrame1Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::ctor(this as *mut CppBuiltinsAdaptorAssembler, state);
    }

    pub unsafe fn GenerateAdaptorWithBuiltinExitFrame1Impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::GenerateAdaptor(this as *mut CppBuiltinsAdaptorAssembler, JSParameterCount(1));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppBuiltinsAdaptorAssembler::dtor(this as *mut CppBuiltinsAdaptorAssembler); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame1(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AdaptorWithBuiltinExitFrame1Assembler);
        AdaptorWithBuiltinExitFrame1Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AdaptorWithBuiltinExitFrame1".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1421,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AdaptorWithBuiltinExitFrame1);
        AdaptorWithBuiltinExitFrame1Assembler::GenerateAdaptorWithBuiltinExitFrame1Impl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame2Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame2Assembler) {
        AdaptorWithBuiltinExitFrame2Assembler::dtor(this)
    }
}

impl AdaptorWithBuiltinExitFrame2Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::ctor(this as *mut CppBuiltinsAdaptorAssembler, state);
    }

    pub unsafe fn GenerateAdaptorWithBuiltinExitFrame2Impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::GenerateAdaptor(this as *mut CppBuiltinsAdaptorAssembler, JSParameterCount(2));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppBuiltinsAdaptorAssembler::dtor(this as *mut CppBuiltinsAdaptorAssembler); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame2(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AdaptorWithBuiltinExitFrame2Assembler);
        AdaptorWithBuiltinExitFrame2Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AdaptorWithBuiltinExitFrame2".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1425,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AdaptorWithBuiltinExitFrame2);
        AdaptorWithBuiltinExitFrame2Assembler::GenerateAdaptorWithBuiltinExitFrame2Impl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame3Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame3Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame3Assembler) {
        AdaptorWithBuiltinExitFrame3Assembler::dtor(this)
    }
}

impl AdaptorWithBuiltinExitFrame3Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::ctor(this as *mut CppBuiltinsAdaptorAssembler, state);
    }

    pub unsafe fn GenerateAdaptorWithBuiltinExitFrame3Impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::GenerateAdaptor(this as *mut CppBuiltinsAdaptorAssembler, JSParameterCount(3));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppBuiltinsAdaptorAssembler::dtor(this as *mut CppBuiltinsAdaptorAssembler); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame3(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AdaptorWithBuiltinExitFrame3Assembler);
        AdaptorWithBuiltinExitFrame3Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AdaptorWithBuiltinExitFrame3".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1429,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AdaptorWithBuiltinExitFrame3);
        AdaptorWithBuiltinExitFrame3Assembler::GenerateAdaptorWithBuiltinExitFrame3Impl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame4Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame4Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame4Assembler) {
        AdaptorWithBuiltinExitFrame4Assembler::dtor(this)
    }
}

impl AdaptorWithBuiltinExitFrame4Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::ctor(this as *mut CppBuiltinsAdaptorAssembler, state);
    }

    pub unsafe fn GenerateAdaptorWithBuiltinExitFrame4Impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::GenerateAdaptor(this as *mut CppBuiltinsAdaptorAssembler, JSParameterCount(4));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppBuiltinsAdaptorAssembler::dtor(this as *mut CppBuiltinsAdaptorAssembler); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame4(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AdaptorWithBuiltinExitFrame4Assembler);
        AdaptorWithBuiltinExitFrame4Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AdaptorWithBuiltinExitFrame4".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1433,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AdaptorWithBuiltinExitFrame4);
        AdaptorWithBuiltinExitFrame4Assembler::GenerateAdaptorWithBuiltinExitFrame4Impl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame5Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame5Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame5Assembler) {
        AdaptorWithBuiltinExitFrame5Assembler::dtor(this)
    }
}

impl AdaptorWithBuiltinExitFrame5Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::ctor(this as *mut CppBuiltinsAdaptorAssembler, state);
    }

    pub unsafe fn GenerateAdaptorWithBuiltinExitFrame5Impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::GenerateAdaptor(this as *mut CppBuiltinsAdaptorAssembler, JSParameterCount(5));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppBuiltinsAdaptorAssembler::dtor(this as *mut CppBuiltinsAdaptorAssembler); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame5(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AdaptorWithBuiltinExitFrame5Assembler);
        AdaptorWithBuiltinExitFrame5Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AdaptorWithBuiltinExitFrame5".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1437,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AdaptorWithBuiltinExitFrame5);
        AdaptorWithBuiltinExitFrame5Assembler::GenerateAdaptorWithBuiltinExitFrame5Impl(&raw mut assembler);
    }

    pub unsafe fn NewHeapNumber(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(NewHeapNumberAssembler);
        NewHeapNumberAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"NewHeapNumber".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1441,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::NewHeapNumber);
        NewHeapNumberAssembler::GenerateNewHeapNumberImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewHeapNumberAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for NewHeapNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NewHeapNumberAssembler) { NewHeapNumberAssembler::dtor(this) }
}

impl NewHeapNumberAssembler {
    pub unsafe fn GenerateNewHeapNumberImpl(this: *mut Self) {
        let val = Self::UncheckedParameter_Float64T(this, NewHeapNumberDescriptor::kValue);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeFloat64ToTagged(this as *mut CodeStubAssembler, val)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float64T(
        this: *mut Self,
        index: NewHeapNumberDescriptor_ParameterIndices,
    ) -> TNode_Float64T {
        CodeAssembler::UncheckedParameter_Float64T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInYoungGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AllocateInYoungGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocateInYoungGenerationAssembler) { AllocateInYoungGenerationAssembler::dtor(this) }
}

impl AllocateInYoungGenerationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAllocateInYoungGenerationImpl(this: *mut Self) {
        let requested_size = Self::UncheckedParameter_IntPtrT(this, AllocateDescriptor::kRequestedSize);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsValidPositiveSmi(this as *mut CodeStubAssembler, requested_size),
        );
        let allocation_flags = CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Smi::FromInt(kTaggedAligned as i32),
        );
        CodeAssembler::TailCallRuntime_TNode_Smi_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAllocateInYoungGeneration,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromIntPtr(this as *mut CodeStubAssembler, requested_size),
            allocation_flags,
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: AllocateDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AllocateInYoungGeneration(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AllocateInYoungGenerationAssembler);
        AllocateInYoungGenerationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AllocateInYoungGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1446,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::AllocateInYoungGeneration);
        AllocateInYoungGenerationAssembler::GenerateAllocateInYoungGenerationImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInOldGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AllocateInOldGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocateInOldGenerationAssembler) { AllocateInOldGenerationAssembler::dtor(this) }
}

impl AllocateInOldGenerationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAllocateInOldGenerationImpl(this: *mut Self) {
        let requested_size = Self::UncheckedParameter_IntPtrT(this, AllocateDescriptor::kRequestedSize);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsValidPositiveSmi(this as *mut CodeStubAssembler, requested_size),
        );
        let runtime_flags = CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Smi::FromInt(kTaggedAligned as i32),
        );
        CodeAssembler::TailCallRuntime_TNode_Smi_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAllocateInOldGeneration,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromIntPtr(this as *mut CodeStubAssembler, requested_size),
            runtime_flags,
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: AllocateDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AllocateInOldGeneration(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AllocateInOldGenerationAssembler);
        AllocateInOldGenerationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AllocateInOldGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1455,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::AllocateInOldGeneration);
        AllocateInOldGenerationAssembler::GenerateAllocateInOldGenerationImpl(&raw mut assembler);
    }

    pub unsafe fn WasmAllocateInYoungGeneration(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmAllocateInYoungGenerationAssembler);
        WasmAllocateInYoungGenerationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmAllocateInYoungGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1465,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::WasmAllocateInYoungGeneration);
        WasmAllocateInYoungGenerationAssembler::GenerateWasmAllocateInYoungGenerationImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInYoungGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for WasmAllocateInYoungGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInYoungGenerationAssembler) {
        WasmAllocateInYoungGenerationAssembler::dtor(this)
    }
}

impl WasmAllocateInYoungGenerationAssembler {
    pub unsafe fn GenerateWasmAllocateInYoungGenerationImpl(this: *mut Self) {
        let requested_size = Self::UncheckedParameter_IntPtrT(this, AllocateDescriptor::kRequestedSize);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsValidPositiveSmi(this as *mut CodeStubAssembler, requested_size),
        );
        let allocation_flags = CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Smi::FromInt(kTaggedAligned as i32),
        );
        CodeAssembler::TailCallRuntime_TNode_Smi_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAllocateInYoungGeneration,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromIntPtr(this as *mut CodeStubAssembler, requested_size),
            allocation_flags,
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: AllocateDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn WasmAllocateInOldGeneration(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmAllocateInOldGenerationAssembler);
        WasmAllocateInOldGenerationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmAllocateInOldGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1474,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::WasmAllocateInOldGeneration);
        WasmAllocateInOldGenerationAssembler::GenerateWasmAllocateInOldGenerationImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInOldGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for WasmAllocateInOldGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInOldGenerationAssembler) {
        WasmAllocateInOldGenerationAssembler::dtor(this)
    }
}

impl WasmAllocateInOldGenerationAssembler {
    pub unsafe fn GenerateWasmAllocateInOldGenerationImpl(this: *mut Self) {
        let requested_size = Self::UncheckedParameter_IntPtrT(this, AllocateDescriptor::kRequestedSize);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsValidPositiveSmi(this as *mut CodeStubAssembler, requested_size),
        );
        let runtime_flags = CodeAssembler::SmiConstant_Tagged_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Smi::FromInt(kTaggedAligned as i32),
        );
        CodeAssembler::TailCallRuntime_TNode_Smi_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAllocateInOldGeneration,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromIntPtr(this as *mut CodeStubAssembler, requested_size),
            runtime_flags,
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: AllocateDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn WasmAllocateInSharedHeap(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmAllocateInSharedHeapAssembler);
        WasmAllocateInSharedHeapAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmAllocateInSharedHeap".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1483,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::WasmAllocateInSharedHeap);
        WasmAllocateInSharedHeapAssembler::GenerateWasmAllocateInSharedHeapImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInSharedHeapAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for WasmAllocateInSharedHeapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInSharedHeapAssembler) { WasmAllocateInSharedHeapAssembler::dtor(this) }
}

impl WasmAllocateInSharedHeapAssembler {
    pub unsafe fn GenerateWasmAllocateInSharedHeapImpl(this: *mut Self) {
        let requested_size = Self::UncheckedParameter_IntPtrT(this, WasmAllocateSharedDescriptor::kRequestedSize);
        let alignment = Self::Parameter_Smi(
            this,
            WasmAllocateSharedDescriptor::kAlignment,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bad0f.p() }),
        );
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsValidPositiveSmi(this as *mut CodeStubAssembler, requested_size),
        );
        CodeAssembler::TailCallRuntime_TNode_Smi_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAllocateInSharedHeap,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromIntPtr(this as *mut CodeStubAssembler, requested_size),
            alignment,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: WasmAllocateSharedDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: WasmAllocateSharedDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AbortAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortAssembler) { AbortAssembler::dtor(this) }
}

impl AbortAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAbortImpl(this: *mut Self) {
        let message_id = Self::Parameter_Smi(
            this,
            AbortDescriptor::kMessageOrMessageId,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7263b.p() }),
        );
        CodeAssembler::TailCallRuntime_TNode_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAbort,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            message_id,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: AbortDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Abort(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AbortAssembler);
        AbortAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Abort".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1492,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Abort);
        AbortAssembler::GenerateAbortImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortCSADcheckAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AbortCSADcheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortCSADcheckAssembler) { AbortCSADcheckAssembler::dtor(this) }
}

impl AbortCSADcheckAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAbortCSADcheckImpl(this: *mut Self) {
        let message = Self::Parameter_String_(
            this,
            AbortDescriptor::kMessageOrMessageId,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e053f.p() }),
        );
        CodeAssembler::TailCallRuntime_TNode_String_(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kAbortCSADcheck,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            message,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: AbortDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AbortCSADcheck(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AbortCSADcheckAssembler);
        AbortCSADcheckAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AbortCSADcheck".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1497,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::AbortCSADcheck);
        AbortCSADcheckAssembler::GenerateAbortCSADcheckImpl(&raw mut assembler);
    }

    pub unsafe fn CEntry_Return1_ArgvOnStack_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 1, argv_mode::kStack, false, false);
    }

    pub unsafe fn CEntry_Return1_ArgvOnStack_BuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 1, argv_mode::kStack, true, false);
    }

    pub unsafe fn CEntry_Return1_ArgvInRegister_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 1, argv_mode::kRegister, false, false);
    }

    pub unsafe fn CEntry_Return2_ArgvOnStack_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 2, argv_mode::kStack, false, false);
    }

    pub unsafe fn CEntry_Return2_ArgvInRegister_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 2, argv_mode::kRegister, false, false);
    }

    pub unsafe fn WasmCEntry(masm: *mut MacroAssembler) { Self::CEntry(masm, 1, argv_mode::kStack, false, true); }

    pub unsafe fn BaselineLeaveFrame(masm: *mut MacroAssembler) { EmitReturnBaseline(masm); }

    pub unsafe fn MaglevOptimizeCodeOrTailCallOptimizedCodeSlot(masm: *mut MacroAssembler) {
        MacroAssembler::Trap(masm);
    }

    pub unsafe fn MaglevFunctionEntryStackCheck_WithoutNewTarget(masm: *mut MacroAssembler) {
        Self::MaglevFunctionEntryStackCheck(masm, false);
    }

    pub unsafe fn MaglevFunctionEntryStackCheck_WithNewTarget(masm: *mut MacroAssembler) {
        Self::MaglevFunctionEntryStackCheck(masm, true);
    }

    pub unsafe fn GetProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GetPropertyAssembler);
        GetPropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1563,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GetProperty);
        GetPropertyAssembler::GenerateGetPropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GetPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertyAssembler) { GetPropertyAssembler::dtor(this) }
}

impl GetPropertyAssembler {
    pub unsafe fn GenerateGetPropertyImpl(this: *mut Self) {
        let object = Self::Parameter_JSAny(
            this,
            GetPropertyDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afd6c.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            GetPropertyDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_174ad.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            GetPropertyDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ec78.p() }),
        );
        // TODO(duongn): consider tailcalling to GetPropertyWithReceiver(object,
        // object, key, OnNonExistent::kReturnUndefined).
        let mut if_notfound = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notfound,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notfound = rt::guard(&raw mut if_notfound);
        let mut if_proxy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_proxy,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_proxy = rt::guard(&raw mut if_proxy);
        let mut if_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_slow = rt::guard(&raw mut if_slow);
        rt::large!(lookup_property_in_holder, __Cr_function_fn_87974);
        __Cr_function_fn_87974::__Cr_ctor_Lambda_void_Lambda_647_2e634(
            lookup_property_in_holder,
            GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573 { this_: this, context },
        );
        let _lookup_property_in_holder = rt::guard(lookup_property_in_holder);
        rt::large!(lookup_element_in_holder, __Cr_function_fn_c0ad7);
        __Cr_function_fn_c0ad7::__Cr_ctor_Lambda_void_Lambda_647_82873(
            lookup_element_in_holder,
            GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590 { this_: this },
        );
        let _lookup_element_in_holder = rt::guard(lookup_element_in_holder);
        CodeStubAssembler::TryPrototypeChainLookup(
            this as *mut CodeStubAssembler,
            object,
            object,
            key,
            lookup_property_in_holder,
            lookup_element_in_holder,
            &raw mut if_notfound,
            &raw mut if_slow,
            &raw mut if_proxy,
            false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notfound);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_slow);
        CodeAssembler::TailCallRuntime_TNode_JSAny_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetProperty,
            TNode_Object::new_Context(context),
            object,
            key,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_proxy);
        // Convert the {key} to a Name first.
        let name = CodeAssembler::CallBuiltin_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ToName,
            TNode_Object::new_Context(context),
            key,
        );
        // The {object} is a JSProxy instance, look up the {name} on it, passing
        // {object} both as receiver and holder. If {name} is absent we can safely
        // return undefined from here.
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6897(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ProxyGetProperty,
            TNode_Object::new_Context(context),
            object,
            name,
            object,
            CodeAssembler::SmiConstant_OnNonExistent(
                &raw mut (*this).base.base_CodeAssembler,
                on_non_existent::kReturnUndefined,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: GetPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: GetPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: GetPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573 {
    pub this_: *mut GetPropertyAssembler,
    pub context: TNode_Context,
}

impl GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1573 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode_JSAnyNotSmi,
        holder: TNode_JSAnyNotSmi,
        holder_map: TNode_Map,
        holder_instance_type: TNode_Int32T,
        unique_name: TNode_Name,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*(*this).this_).base.base_CodeAssembler);
        let _var_value = rt::guard(&raw mut var_value);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_found,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(&raw mut if_found);
        // If we get here then it's guaranteed that |object| (and thus the
        // |receiver|) is a JSReceiver.
        CodeStubAssembler::TryGetOwnProperty(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            TNode_JSAny::new_JSAnyNotSmi(receiver),
            CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(
                &mut CodeAssembler::Cast_JSAnyNotSmi(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            holder_map,
            holder_instance_type,
            unique_name,
            &raw mut if_found,
            &raw mut var_value,
            next_holder,
            if_bailout,
            CodeStubAssembler::kExpectingJSReceiver,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const var_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590 {
    pub this_: *mut GetPropertyAssembler,
}

impl GetPropertyAssembler_GenerateGetPropertyImpl_Lambda_1590 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode_JSAnyNotSmi,
        holder: TNode_JSAnyNotSmi,
        holder_map: TNode_Map,
        holder_instance_type: TNode_Int32T,
        index: TNode_IntPtrT,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        // Not supported yet.
        CodeStubAssembler::Use((*this).this_ as *mut CodeStubAssembler, next_holder);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, if_bailout);
    }
}

impl Generate {
    pub unsafe fn GetPropertyWithReceiver(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GetPropertyWithReceiverAssembler);
        GetPropertyWithReceiverAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetPropertyWithReceiver".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1622,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GetPropertyWithReceiver);
        GetPropertyWithReceiverAssembler::GenerateGetPropertyWithReceiverImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GetPropertyWithReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertyWithReceiverAssembler) { GetPropertyWithReceiverAssembler::dtor(this) }
}

impl GetPropertyWithReceiverAssembler {
    pub unsafe fn GenerateGetPropertyWithReceiverImpl(this: *mut Self) {
        let object = Self::Parameter_JSAny(
            this,
            GetPropertyWithReceiverDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_06dbc.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            GetPropertyWithReceiverDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e28a1.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            GetPropertyWithReceiverDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5463c.p() }),
        );
        let receiver = Self::Parameter_JSAny(
            this,
            GetPropertyWithReceiverDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24757.p() }),
        );
        let on_non_existent = Self::Parameter_Object(
            this,
            GetPropertyWithReceiverDescriptor::kOnNonExistent,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4af26.p() }),
        );
        let mut if_notfound = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notfound,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notfound = rt::guard(&raw mut if_notfound);
        let mut if_proxy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_proxy,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_proxy = rt::guard(&raw mut if_proxy);
        let mut if_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_slow,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_slow = rt::guard(&raw mut if_slow);
        rt::large!(lookup_property_in_holder, __Cr_function_fn_87974);
        __Cr_function_fn_87974::__Cr_ctor_Lambda_void_Lambda_647_bd48d(
            lookup_property_in_holder,
            GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632 { this_: this, context },
        );
        let _lookup_property_in_holder = rt::guard(lookup_property_in_holder);
        rt::large!(lookup_element_in_holder, __Cr_function_fn_c0ad7);
        __Cr_function_fn_c0ad7::__Cr_ctor_Lambda_void_Lambda_647_5ea10(
            lookup_element_in_holder,
            GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647 { this_: this },
        );
        let _lookup_element_in_holder = rt::guard(lookup_element_in_holder);
        CodeStubAssembler::TryPrototypeChainLookup(
            this as *mut CodeStubAssembler,
            receiver,
            object,
            key,
            lookup_property_in_holder,
            lookup_element_in_holder,
            &raw mut if_notfound,
            &raw mut if_slow,
            &raw mut if_proxy,
            false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notfound);
        let mut throw_reference_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut throw_reference_error,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _throw_reference_error = rt::guard(&raw mut throw_reference_error);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(on_non_existent),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_OnNonExistent(
                    &raw mut (*this).base.base_CodeAssembler,
                    on_non_existent::kThrowReferenceError,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c01e6.p() }),
            )),
            &raw mut throw_reference_error,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_reference_error);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowReferenceError,
                TNode_Object::new_Context(context),
                key,
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_slow);
        CodeAssembler::TailCallRuntime_TNode_JSAny_27bd(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetPropertyWithReceiver,
            TNode_Object::new_Context(context),
            object,
            key,
            receiver,
            on_non_existent,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_proxy);
        // Convert the {key} to a Name first.
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ToName,
                TNode_Object::new_Context(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Proxy cannot handle private symbol so bailout.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_HeapObject::new_Name(name),
            )),
            &raw mut if_slow,
            goto_hint::kNone,
        );
        // The {object} is a JSProxy instance, look up the {name} on it, passing
        // {object} both as receiver and holder. If {name} is absent we can safely
        // return undefined from here.
        CodeAssembler::TailCallBuiltin_TNode_JSAny_6fc7(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ProxyGetProperty,
            TNode_Object::new_Context(context),
            object,
            name,
            receiver,
            on_non_existent,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: GetPropertyWithReceiverDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: GetPropertyWithReceiverDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: GetPropertyWithReceiverDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632 {
    pub this_: *mut GetPropertyWithReceiverAssembler,
    pub context: TNode_Context,
}

impl GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1632 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode_JSAnyNotSmi,
        holder: TNode_JSAnyNotSmi,
        holder_map: TNode_Map,
        holder_instance_type: TNode_Int32T,
        unique_name: TNode_Name,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*(*this).this_).base.base_CodeAssembler);
        let _var_value = rt::guard(&raw mut var_value);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_found,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(&raw mut if_found);
        CodeStubAssembler::TryGetOwnProperty(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            TNode_JSAny::new_JSAnyNotSmi(receiver),
            CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(
                &mut CodeAssembler::Cast_JSAnyNotSmi(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    holder,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            holder_map,
            holder_instance_type,
            unique_name,
            &raw mut if_found,
            &raw mut var_value,
            next_holder,
            if_bailout,
            CodeStubAssembler::kExpectingAnyReceiver,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const var_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647 {
    pub this_: *mut GetPropertyWithReceiverAssembler,
}

impl GetPropertyWithReceiverAssembler_GenerateGetPropertyWithReceiverImpl_Lambda_1647 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode_JSAnyNotSmi,
        holder: TNode_JSAnyNotSmi,
        holder_map: TNode_Map,
        holder_instance_type: TNode_Int32T,
        index: TNode_IntPtrT,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        // Not supported yet.
        CodeStubAssembler::Use((*this).this_ as *mut CodeStubAssembler, next_holder);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, if_bailout);
    }
}

impl Generate {
    pub unsafe fn SetProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SetPropertyAssembler);
        SetPropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1692,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::SetProperty);
        SetPropertyAssembler::GenerateSetPropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPropertyAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for SetPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPropertyAssembler) { SetPropertyAssembler::dtor(this) }
}

impl SetPropertyAssembler {
    pub unsafe fn GenerateSetPropertyImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            SetPropertyDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_697d1.p() }),
        );
        let receiver = Self::Parameter_JSAny(
            this,
            SetPropertyDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_25160.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            SetPropertyDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_19469.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            SetPropertyDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5f2c5.p() }),
        );
        KeyedStoreGenericGenerator::SetProperty(
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            context,
            receiver,
            key,
            value,
            language_mode::kStrict,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: SetPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: SetPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: SetPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn CreateDataProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateDataPropertyAssembler);
        CreateDataPropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateDataProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1706,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::CreateDataProperty);
        CreateDataPropertyAssembler::GenerateCreateDataPropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateDataPropertyAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for CreateDataPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateDataPropertyAssembler) { CreateDataPropertyAssembler::dtor(this) }
}

impl CreateDataPropertyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateCreateDataPropertyImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CreateDataPropertyDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97a77.p() }),
        );
        let receiver = Self::Parameter_JSObject(
            this,
            CreateDataPropertyDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_46bee.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            CreateDataPropertyDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50290.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            CreateDataPropertyDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_656ff.p() }),
        );
        KeyedStoreGenericGenerator::CreateDataProperty(
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            context,
            receiver,
            key,
            value,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateDataPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: CreateDataPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSObject {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CreateDataPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn FindNonDefaultConstructorOrConstruct(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(FindNonDefaultConstructorOrConstructAssembler);
        FindNonDefaultConstructorOrConstructAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FindNonDefaultConstructorOrConstruct".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1716,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::FindNonDefaultConstructorOrConstruct);
        FindNonDefaultConstructorOrConstructAssembler::GenerateFindNonDefaultConstructorOrConstructImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for FindNonDefaultConstructorOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindNonDefaultConstructorOrConstructAssembler) {
        FindNonDefaultConstructorOrConstructAssembler::dtor(this)
    }
}

impl FindNonDefaultConstructorOrConstructAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateFindNonDefaultConstructorOrConstructImpl(this: *mut Self) {
        let this_function = Self::Parameter_JSFunction(
            this,
            FindNonDefaultConstructorOrConstructDescriptor::kThisFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2355.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            FindNonDefaultConstructorOrConstructDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_471eb.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            FindNonDefaultConstructorOrConstructDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c99e2.p() }),
        );
        let mut constructor = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut constructor, &raw mut (*this).base.base_CodeAssembler);
        let _constructor = rt::guard(&raw mut constructor);
        let mut found_default_base_ctor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut found_default_base_ctor,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut constructor as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_default_base_ctor = rt::guard(&raw mut found_default_base_ctor);
        let mut found_something_else = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut found_something_else,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut constructor as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_something_else = rt::guard(&raw mut found_something_else);
        CodeStubAssembler::FindNonDefaultConstructor(
            this as *mut CodeStubAssembler,
            this_function,
            &raw mut constructor,
            &raw mut found_default_base_ctor,
            &raw mut found_something_else,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let instance = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::FastNewObject,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const constructor),
            new_target,
        );
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            instance,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found_something_else);
        // Not a base ctor (or bailed out).
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const constructor),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: FindNonDefaultConstructorOrConstructDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: FindNonDefaultConstructorOrConstructDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: FindNonDefaultConstructorOrConstructDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GetOwnPropertyDescriptorAssembler);
        GetOwnPropertyDescriptorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetOwnPropertyDescriptor".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1746,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GetOwnPropertyDescriptor);
        GetOwnPropertyDescriptorAssembler::GenerateGetOwnPropertyDescriptorImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetOwnPropertyDescriptorAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetOwnPropertyDescriptorAssembler) { GetOwnPropertyDescriptorAssembler::dtor(this) }
}

impl GetOwnPropertyDescriptorAssembler {
    pub unsafe fn GenerateGetOwnPropertyDescriptorImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            GetOwnPropertyDescriptorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3f52.p() }),
        );
        let receiver = Self::Parameter_JSReceiver(
            this,
            GetOwnPropertyDescriptorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_973f2.p() }),
        );
        let key = Self::Parameter_Name(
            this,
            GetOwnPropertyDescriptorDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70142.p() }),
        );
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSReceiver(receiver));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::TailCallBuiltin_TNode_JSReceiver_TNode_Name(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::OrdinaryGetOwnPropertyDescriptor,
            TNode_Object::new_Context(context),
            receiver,
            key,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        CodeAssembler::TailCallRuntime_TNode_JSReceiver_TNode_Name(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kGetOwnPropertyDescriptorObject,
            TNode_Object::new_Context(context),
            receiver,
            key,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: GetOwnPropertyDescriptorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: GetOwnPropertyDescriptorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSReceiver {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Name(
        this: *mut Self,
        index: GetOwnPropertyDescriptorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Name {
        CodeAssembler::Parameter_Name(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn CheckMaglevType(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CheckMaglevTypeAssembler);
        CheckMaglevTypeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CheckMaglevType".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1765,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::CheckMaglevType);
        CheckMaglevTypeAssembler::GenerateCheckMaglevTypeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMaglevTypeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for CheckMaglevTypeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckMaglevTypeAssembler) { CheckMaglevTypeAssembler::dtor(this) }
}

impl CheckMaglevTypeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateCheckMaglevTypeImpl(this: *mut Self) {
        let mut object = Self::Parameter_Object(
            this,
            CheckMaglevTypeDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fb1c3.p() }),
        );
        let mut expected_type_smi = Self::Parameter_Smi(
            this,
            CheckMaglevTypeDescriptor::kType,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39a40.p() }),
        );
        let mut expected_type = CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, expected_type_smi);
        let mut is_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_smi = rt::guard(&raw mut is_smi);
        let mut is_heap_number = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_heap_number,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_heap_number = rt::guard(&raw mut is_heap_number);
        let mut is_string = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_string,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_string = rt::guard(&raw mut is_string);
        let mut is_symbol = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_symbol,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_symbol = rt::guard(&raw mut is_symbol);
        let mut is_big_int = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_big_int,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_big_int = rt::guard(&raw mut is_big_int);
        let mut is_oddball = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_oddball,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_oddball = rt::guard(&raw mut is_oddball);
        let mut is_context = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_context,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_context = rt::guard(&raw mut is_context);
        let mut is_js_receiver = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_js_receiver,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_js_receiver = rt::guard(&raw mut is_js_receiver);
        let mut is_other_heap_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_other_heap_object,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_other_heap_object = rt::guard(&raw mut is_other_heap_object);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut is_smi,
            goto_hint::kNone,
        );
        let heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, object, rt::EMPTY.as_ptr()),
        );
        let map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, heap_object);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, map);
        let bit_field = CodeStubAssembler::LoadMapBitField(this as *mut CodeStubAssembler, map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint16T(instance_type),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    HEAP_NUMBER_TYPE as i32,
                )),
            )),
            &raw mut is_heap_number,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint16T(instance_type),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    FIRST_NONSTRING_TYPE as i32,
                )),
            )),
            &raw mut is_string,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint16T(instance_type),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    SYMBOL_TYPE as i32,
                )),
            )),
            &raw mut is_symbol,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint16T(instance_type),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BIGINT_TYPE as i32,
                )),
            )),
            &raw mut is_big_int,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint16T(instance_type),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ODDBALL_TYPE as i32,
                )),
            )),
            &raw mut is_oddball,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsInRange_InstanceType(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint16T(instance_type),
                FIRST_CONTEXT_TYPE,
                LAST_CONTEXT_TYPE,
            )),
            &raw mut is_context,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiverInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut is_js_receiver,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut is_other_heap_object);
        let CheckType = CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda {
            this_: this,
            expected_type: &raw mut expected_type,
            done: &raw mut done,
            object: &raw mut object,
            expected_type_smi: &raw mut expected_type_smi,
        };
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_smi);
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kSmi);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_heap_number);
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kHeapNumber);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_string);
        // TODO(477184397): Check String subtypes
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kString);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_symbol);
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kSymbol);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_big_int);
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kBigInt);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_oddball);
        {
            let mut is_null = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_null,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_null = rt::guard(&raw mut is_null);
            let mut is_undefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_undefined = rt::guard(&raw mut is_undefined);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(object),
                    TNode_0ae0::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_745b8.p() }),
                )),
                &raw mut is_null,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(object),
                    TNode_0ae0::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_54763.p() }),
                )),
                &raw mut is_undefined,
                goto_hint::kNone,
            );
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kBoolean,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_null);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kNull);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_undefined);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kUndefined,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_context);
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(&raw const CheckType, node_type::kContext);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_js_receiver);
        {
            let mut is_js_array = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_js_array,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_js_array = rt::guard(&raw mut is_js_array);
            let mut is_js_data_view = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_js_data_view,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_js_data_view = rt::guard(&raw mut is_js_data_view);
            let mut is_primitive_wrapper = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_primitive_wrapper,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_primitive_wrapper = rt::guard(&raw mut is_primitive_wrapper);
            let mut is_js_function = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_js_function,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_js_function = rt::guard(&raw mut is_js_function);
            let mut is_string_wrapper = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_string_wrapper,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_string_wrapper = rt::guard(&raw mut is_string_wrapper);
            let mut is_other_callable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_other_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_other_callable = rt::guard(&raw mut is_other_callable);
            let mut is_js_generator_object = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_js_generator_object,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_js_generator_object = rt::guard(&raw mut is_js_generator_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint16T(instance_type),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JS_ARRAY_TYPE as i32,
                    )),
                )),
                &raw mut is_js_array,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint16T(instance_type),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JS_DATA_VIEW_TYPE as i32,
                    )),
                )),
                &raw mut is_js_data_view,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint16T(instance_type),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JS_PRIMITIVE_WRAPPER_TYPE as i32,
                    )),
                )),
                &raw mut is_primitive_wrapper,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint16T(instance_type),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JS_GENERATOR_OBJECT_TYPE as i32,
                    )),
                )),
                &raw mut is_js_generator_object,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsInRange_InstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint16T(instance_type),
                    FIRST_JS_FUNCTION_TYPE,
                    LAST_JS_FUNCTION_TYPE,
                )),
                &raw mut is_js_function,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(bit_field),
                    BitField_bool_0_1_u8::kMask as u32,
                )),
                &raw mut is_other_callable,
                goto_hint::kNone,
            );
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kOtherJSReceiver,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_js_array);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kJSArray,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_js_data_view);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kJSDataView,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_primitive_wrapper);
            {
                let kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, map);
                let mut check_wrapper = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut check_wrapper,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _check_wrapper = rt::guard(&raw mut check_wrapper);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(kind),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            FAST_STRING_WRAPPER_ELEMENTS as i32,
                        )),
                    )),
                    &raw mut is_string_wrapper,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(kind),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            SLOW_STRING_WRAPPER_ELEMENTS as i32,
                        )),
                    )),
                    &raw mut is_string_wrapper,
                    goto_hint::kNone,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut check_wrapper);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_wrapper);
                CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                    &raw const CheckType,
                    node_type::kOtherJSReceiver,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_js_function);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kJSFunction,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_string_wrapper);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kStringWrapper,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_js_generator_object);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kJSGeneratorObject,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_other_callable);
            CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
                &raw const CheckType,
                node_type::kOtherCallable,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_other_heap_object);
        CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda::call(
            &raw const CheckType,
            node_type::kOtherHeapObject,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, object);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CheckMaglevTypeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: CheckMaglevTypeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda {
    pub this_: *mut CheckMaglevTypeAssembler,
    pub expected_type: *mut TNode_Int32T,
    pub done: *mut CodeAssemblerLabel,
    pub object: *mut TNode_Object,
    pub expected_type_smi: *mut TNode_Smi,
}

impl CheckMaglevTypeAssembler_GenerateCheckMaglevTypeImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, actual_type: NodeType) {
        let actual_type_int32 = TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            actual_type as i32,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(*(*this).expected_type),
                    actual_type_int32,
                ),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    0,
                )),
            )),
            (*this).done,
            goto_hint::kNone,
        );
        CodeStubAssembler::Print((*this).this_ as *mut CodeStubAssembler, c"CheckMaglevType failed".as_ptr());
        CodeStubAssembler::Print_TNode_MaybeObject(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_MaybeObject::new_Object(*(*this).object),
        );
        CodeStubAssembler::Print_i8_ptr_TNode_MaybeObject(
            (*this).this_ as *mut CodeStubAssembler,
            c"Expected type: ".as_ptr(),
            TNode_MaybeObject::new_Smi(*(*this).expected_type_smi),
        );
        CodeStubAssembler::Print_i8_ptr_TNode_MaybeObject(
            (*this).this_ as *mut CodeStubAssembler,
            c"Actual type: ".as_ptr(),
            TNode_MaybeObject::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                Smi::FromEnum_NodeType(actual_type),
            )),
        );
        CodeAssembler::Unreachable(&raw mut (*(*this).this_).base.base_CodeAssembler);
    }
}
