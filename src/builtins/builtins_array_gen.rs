// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array-gen.cc, src/builtins/builtins-array-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField_ElementsKind_0_6;
use crate::src::builtins::builtins::{Builtin, Generate};
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_ArrayIncludes_InterfaceDescriptor, Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices,
    Builtin_ArrayIndexOf_InterfaceDescriptor, Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices,
    Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor,
    Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    Builtin_ArrayPrototypeEntries_InterfaceDescriptor,
    Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices, Builtin_ArrayPrototypeKeys_InterfaceDescriptor,
    Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices, Builtin_ArrayPrototypePop_InterfaceDescriptor,
    Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices, Builtin_ArrayPrototypePush_InterfaceDescriptor,
    Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices, Builtin_ArrayPrototypeValues_InterfaceDescriptor,
    Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices,
    Builtin_TypedArrayPrototypeMap_InterfaceDescriptor,
    Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_12ddf, __Cr_function_fn_50cb8, __Cr_function_fn_7e19f, __Cr_function_fn_d1ffb,
    __Cr_function_fn_dc6de,
};
use crate::src::builtins::copies::lib::__optional::optional::{optional_TNode_AllocationSite, optional_TNode_Int32T};
use crate::src::builtins::copies::lib::__utility::pair::{
    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519,
    make_pair_MachineType_0d3f, make_pair_MachineType_TNode_FixedArray_ref, make_pair_MachineType_TNode_IntPtrT,
    make_pair_MachineType_TNode_Object_ref, make_pair_MachineType_TNode_String__ref, make_pair_MachineType_b79b,
};
use crate::src::builtins::copies::lib::__utility::swap::swap_TNode_UintPtrT;
use crate::src::builtins::copies::lib::__vector::vector::vector_CodeAssemblerLabel_ptr;
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::list::{__list_iterator_CodeAssemblerLabel_void_ptr, list_CodeAssemblerLabel, op_ne};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_05b81, __Cr_source_location___impl_value_0f070,
    __Cr_source_location___impl_value_12500, __Cr_source_location___impl_value_15031,
    __Cr_source_location___impl_value_1b1d3, __Cr_source_location___impl_value_1b9db,
    __Cr_source_location___impl_value_1e3a7, __Cr_source_location___impl_value_2849f,
    __Cr_source_location___impl_value_2ab40, __Cr_source_location___impl_value_2d7cb,
    __Cr_source_location___impl_value_2fbcd, __Cr_source_location___impl_value_3162f,
    __Cr_source_location___impl_value_3356b, __Cr_source_location___impl_value_36623,
    __Cr_source_location___impl_value_384f4, __Cr_source_location___impl_value_38e60,
    __Cr_source_location___impl_value_3c3f4, __Cr_source_location___impl_value_3ce59,
    __Cr_source_location___impl_value_41136, __Cr_source_location___impl_value_428dc,
    __Cr_source_location___impl_value_43c8f, __Cr_source_location___impl_value_44062,
    __Cr_source_location___impl_value_45e05, __Cr_source_location___impl_value_48dc5,
    __Cr_source_location___impl_value_4a9aa, __Cr_source_location___impl_value_4c073,
    __Cr_source_location___impl_value_4fb5d, __Cr_source_location___impl_value_50267,
    __Cr_source_location___impl_value_59944, __Cr_source_location___impl_value_5aab6,
    __Cr_source_location___impl_value_5ce87, __Cr_source_location___impl_value_65500,
    __Cr_source_location___impl_value_691c0, __Cr_source_location___impl_value_6d8b6,
    __Cr_source_location___impl_value_6df24, __Cr_source_location___impl_value_6f9e8,
    __Cr_source_location___impl_value_7092f, __Cr_source_location___impl_value_72f72,
    __Cr_source_location___impl_value_7453c, __Cr_source_location___impl_value_7c109,
    __Cr_source_location___impl_value_8147d, __Cr_source_location___impl_value_82cab,
    __Cr_source_location___impl_value_87fac, __Cr_source_location___impl_value_887b8,
    __Cr_source_location___impl_value_8a8b6, __Cr_source_location___impl_value_8c928,
    __Cr_source_location___impl_value_8fd20, __Cr_source_location___impl_value_97ba5,
    __Cr_source_location___impl_value_97c23, __Cr_source_location___impl_value_9827f,
    __Cr_source_location___impl_value_99a36, __Cr_source_location___impl_value_9e709,
    __Cr_source_location___impl_value_a1dff, __Cr_source_location___impl_value_a2158,
    __Cr_source_location___impl_value_a4795, __Cr_source_location___impl_value_a60fd,
    __Cr_source_location___impl_value_a8b8f, __Cr_source_location___impl_value_a90c2,
    __Cr_source_location___impl_value_aaeb0, __Cr_source_location___impl_value_adf25,
    __Cr_source_location___impl_value_ae4b9, __Cr_source_location___impl_value_aefb9,
    __Cr_source_location___impl_value_b2690, __Cr_source_location___impl_value_b28f9,
    __Cr_source_location___impl_value_b40e1, __Cr_source_location___impl_value_b59a0,
    __Cr_source_location___impl_value_b90df, __Cr_source_location___impl_value_b9dc5,
    __Cr_source_location___impl_value_bbaed, __Cr_source_location___impl_value_bc4bc,
    __Cr_source_location___impl_value_bfd1b, __Cr_source_location___impl_value_bfdac,
    __Cr_source_location___impl_value_c0e32, __Cr_source_location___impl_value_c1cea,
    __Cr_source_location___impl_value_c2037, __Cr_source_location___impl_value_c22e3,
    __Cr_source_location___impl_value_c5648, __Cr_source_location___impl_value_c5c88,
    __Cr_source_location___impl_value_c6525, __Cr_source_location___impl_value_c8a5a,
    __Cr_source_location___impl_value_ca323, __Cr_source_location___impl_value_cbdab,
    __Cr_source_location___impl_value_cd0f6, __Cr_source_location___impl_value_ceca4,
    __Cr_source_location___impl_value_cf5f4, __Cr_source_location___impl_value_d01bb,
    __Cr_source_location___impl_value_d101a, __Cr_source_location___impl_value_d26a0,
    __Cr_source_location___impl_value_d5186, __Cr_source_location___impl_value_d60a6,
    __Cr_source_location___impl_value_da136, __Cr_source_location___impl_value_dba50,
    __Cr_source_location___impl_value_ddc52, __Cr_source_location___impl_value_e0147,
    __Cr_source_location___impl_value_e2c2a, __Cr_source_location___impl_value_e3cc5,
    __Cr_source_location___impl_value_e48b7, __Cr_source_location___impl_value_e609e,
    __Cr_source_location___impl_value_ec896, __Cr_source_location___impl_value_ee405,
    __Cr_source_location___impl_value_ef5c6, __Cr_source_location___impl_value_f00dd,
    __Cr_source_location___impl_value_f406b, __Cr_source_location___impl_value_f4578,
    __Cr_source_location___impl_value_f4d8a, __Cr_source_location___impl_value_f662a,
    __Cr_source_location___impl_value_fc02c, __Cr_source_location___impl_value_fe17a,
    __Cr_source_location___impl_value_fe7b5, __Cr_source_location___impl_value_fef24,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_AllocationSite, TNode_ArrayBoilerplateDescription, TNode_FeedbackVector, TNode_FixedDoubleArray,
    TNode_JSAnyNotSmi, TNode_JSArrayBuffer, TNode_JSReceiver, TNode_NativeContext, TNode_ObjectBoilerplateDescription,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_HeapObject_1,
    CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_JSObject_1, CodeAssembler_CheckedNode_JSReceiver_1,
    CodeAssembler_CheckedNode_MaybeObject_1, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_Boolean,
    TypedCodeAssemblerVariable_Float64T, TypedCodeAssemblerVariable_Int32T, TypedCodeAssemblerVariable_IntPtrT,
    TypedCodeAssemblerVariable_JSAny, TypedCodeAssemblerVariable_Number, TypedCodeAssemblerVariable_UintPtrT,
};
use crate::src::builtins::copies::src::zone::zone_containers::ZoneVector_CodeAssemblerVariable_ptr;
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::code_factory::{AllocationSiteOverrideMode, CodeFactory, DISABLE_ALLOCATION_SITES, DONT_OVERRIDE};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, CodeStubAssembler_ForEachDirection, CodeStubAssembler_IndexAdvanceMode,
    code_stub_assembler_allocation_flag, code_stub_assembler_for_each_direction,
    code_stub_assembler_hole_conversion_mode, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayConstructorDescriptor, ArrayConstructorDescriptor_ParameterIndices, ArrayIncludesHoleyDoublesDescriptor,
    ArrayIncludesHoleyDoublesDescriptor_ParameterIndices, ArrayIncludesPackedDoublesDescriptor,
    ArrayIncludesPackedDoublesDescriptor_ParameterIndices, ArrayIncludesSmiDescriptor,
    ArrayIncludesSmiDescriptor_ParameterIndices, ArrayIncludesSmiOrObjectDescriptor,
    ArrayIncludesSmiOrObjectDescriptor_ParameterIndices, ArrayIndexOfHoleyDoublesDescriptor,
    ArrayIndexOfHoleyDoublesDescriptor_ParameterIndices, ArrayIndexOfPackedDoublesDescriptor,
    ArrayIndexOfPackedDoublesDescriptor_ParameterIndices, ArrayIndexOfSmiDescriptor,
    ArrayIndexOfSmiDescriptor_ParameterIndices, ArrayIndexOfSmiOrObjectDescriptor,
    ArrayIndexOfSmiOrObjectDescriptor_ParameterIndices, ArrayNArgumentsConstructorDescriptor,
    ArrayNArgumentsConstructorDescriptor_ParameterIndices, ArrayNoArgumentConstructorDescriptor,
    ArraySingleArgumentConstructorDescriptor, CloneFastJSArrayDescriptor, CloneFastJSArrayDescriptor_ParameterIndices,
    CloneFastJSArrayFillingHolesDescriptor, CloneFastJSArrayFillingHolesDescriptor_ParameterIndices,
    CreateArrayFromSlowBoilerplateDescriptor, CreateArrayFromSlowBoilerplateDescriptor_ParameterIndices,
    CreateFromSlowBoilerplateHelperDescriptor, CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
    CreateObjectFromSlowBoilerplateDescriptor, CreateObjectFromSlowBoilerplateDescriptor_ParameterIndices,
    ExtractFastJSArrayDescriptor, ExtractFastJSArrayDescriptor_ParameterIndices, JSTrampolineDescriptor,
    JSTrampolineDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_Boolean, TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_HeapObject,
    TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArray, TNode_JSArrayBufferView,
    TNode_JSFunction, TNode_JSObject, TNode_JSTypedArray, TNode_Map, TNode_MaybeObject, TNode_Object, TNode_Oddball,
    TNode_Smi, TNode_String_, TNode_TaggedIndex, TNode_Uint32T, TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{
    AllocationSiteMode, DONT_TRACK_ALLOCATION_SITE, TRACK_ALLOCATION_SITE, branch_hint, goto_hint, iteration_kind,
    kMaxSafeInteger, kMaxUInt32, kTaggedSize, keyed_access_store_mode, typed_array_access_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, TypedCodeAssemblerVariable_Object,
    check_bounds,
};
use crate::src::copies::lib::__optional::optional::{optional_MachineType, optional_TNode_Object};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::handles::handles::Handle_Name;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS,
    FLOAT64_ELEMENTS, GetCorrespondingNonRabGsabElementsKind, GetFastElementsKindFromSequenceIndex,
    GetHoleyElementsKind, GetInitialFastElementsKind, GetSequenceIndexFromFastElementsKind, HOLEY_DOUBLE_ELEMENTS,
    HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsBigIntTypedArrayElementsKind,
    IsRabGsabTypedArrayElementsKind, LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND, LAST_FAST_ELEMENTS_KIND, NO_ELEMENTS,
    PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND,
    UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::instance_type::{JS_ARRAY_ITERATOR_TYPE, JS_ARRAY_TYPE, JS_DETACHED_TYPED_ARRAY_TYPE};
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use std::mem::offset_of;

impl ArrayBuiltinsAssembler {
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        (*this).callbackfn_ = TNode_Object::new();
        (*this).o_ = TNode_JSReceiver::new();
        (*this).this_arg_ = TNode_JSAny::new();
        (*this).len_ = TNode_UintPtrT::new();
        (*this).context_ = TNode_Context::new();
        (*this).receiver_ = TNode_JSAny::new();
        (*this).argc_ = TNode_IntPtrT::new();
        (*this).fast_typed_array_target_ = TNode_BoolT::new();
        (*this).name_ = std::ptr::null::<i8>();
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut (*this).k_, this as *mut CodeAssembler);
        TypedCodeAssemblerVariable_JSAny::ctor(&raw mut (*this).a_, this as *mut CodeAssembler);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut (*this).fully_spec_compliant_,
            this as *mut CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut (*this).k_ as *mut CodeAssemblerVariable,
                    &raw mut (*this).a_ as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        (*this).source_elements_kind_ = NO_ELEMENTS;
    }

    pub unsafe fn TypedArrayMapResultGenerator(this: *mut Self) {
        // 6. Let A be ? TypedArraySpeciesCreate(O, len).
        let original_array = CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSTypedArray_JSTypedArray(
            &mut CodeAssembler::Cast_JSReceiver(this as *mut CodeAssembler, Self::o(this), rt::EMPTY.as_ptr()),
        );
        let method_name: *const i8 = c"%TypedArray%.prototype.map".as_ptr();
        let a = TorqueGeneratedExportedMacrosAssembler::TypedArraySpeciesCreateByLength(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            Self::context(this),
            method_name,
            original_array,
            Self::len(this),
            typed_array_access_mode::kWrite,
        );
        // TODO(v8:11111): Make storing fast when the elements kinds only differ
        // because of their RAB/GSABness.
        (*this).fast_typed_array_target_ = CodeAssembler::Word32Equal_TNode_Word32T(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::LoadElementsKind(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSTypedArray(original_array),
            )),
            TNode_Word32T::new_Int32T(CodeStubAssembler::LoadElementsKind(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSTypedArray(a),
            )),
        );
        TypedCodeAssemblerVariable_JSAny::op_assign(&raw mut (*this).a_, TNode_JSAny::new_JSTypedArray(a));
    }

    // See https://tc39.es/ecma262/#sec-%typedarray%.prototype.map.
    pub unsafe fn TypedArrayMapProcessor(this: *mut Self, k_value: TNode_Object, k: TNode_UintPtrT) -> TNode_JSAny {
        // 7c. Let mapped_value be ? Call(callbackfn, T, « kValue, k, O »).
        let k_number = CodeStubAssembler::ChangeUintPtrToTagged(this as *mut CodeStubAssembler, k);
        let mapped_value = CodeStubAssembler::Call_Object_b2b5(
            this as *mut CodeStubAssembler,
            Self::context(this),
            Self::callbackfn(this),
            Self::this_arg(this),
            k_value,
            k_number,
            Self::o(this),
        );
        let mut fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut fast, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fast = rt::guard(&raw mut fast);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut slow, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _slow = rt::guard(&raw mut slow);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        let mut bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut bailout, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _bailout = rt::guard(&raw mut bailout);
        // 7d. Perform ? Set(A, Pk, mapped_value, true).
        // Since we know that A is a TypedArray, this always ends up in
        // https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-set-p-v-receiver
        // and then https://tc39.es/ecma262/#sec-integerindexedelementset .
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT((*this).fast_typed_array_target_),
            &raw mut fast,
            &raw mut slow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fast);
        // https://tc39.es/ecma262/#sec-integerindexedelementset
        // 2. If arrayTypeName is "BigUint64Array" or "BigInt64Array", let
        // numValue be ? ToBigInt(v).
        // 3. Otherwise, let numValue be ? ToNumber(value).
        let mut num_value = TNode_Object::new();
        if IsBigIntTypedArrayElementsKind((*this).source_elements_kind_) {
            num_value = TNode_Object::new_BigInt(CodeStubAssembler::ToBigInt(
                this as *mut CodeStubAssembler,
                Self::context(this),
                TNode_Object::new_JSAny(mapped_value),
            ));
        } else {
            num_value = TNode_Object::new_Number(CodeStubAssembler::ToNumber_Inline(
                this as *mut CodeStubAssembler,
                Self::context(this),
                TNode_Object::new_JSAny(mapped_value),
            ));
        }
        // This can bailout if ValidateArray with kWrite fails (i.e., on a detached,
        // out of bounds, or immutable buffer).
        CodeStubAssembler::EmitElementStore(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_JSAny(
                this as *mut CodeAssembler,
                Self::a(this),
                rt::EMPTY.as_ptr(),
            )),
            TNode_Object::new_Number(k_number),
            num_value,
            (*this).source_elements_kind_,
            keyed_access_store_mode::kInBounds,
            &raw mut bailout,
            Self::context(this),
            std::ptr::null_mut::<TypedCodeAssemblerVariable_Object>(),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow);
        CodeStubAssembler::SetPropertyStrict(
            this as *mut CodeStubAssembler,
            Self::context(this),
            Self::a(this),
            TNode_Object::new_Number(k_number),
            TNode_Object::new_JSAny(mapped_value),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut bailout);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            (*this).context_,
            message_template::kTypedArrayValidateWriteErrorOperation,
            (*this).name_,
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        Self::a(this)
    }

    pub unsafe fn ReturnFromBuiltin(this: *mut Self, value: TNode_Object) {
        if (*this).argc_.to_Node_ptr().is_null() {
            CodeAssembler::Return_TNode_Object(this as *mut CodeAssembler, value);
        } else {
            let mut args = rt::room!(CodeStubArguments);
            CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
                &raw mut args,
                this as *mut CodeStubAssembler,
                Self::argc(this),
            );
            CodeAssembler::PopAndReturn(
                this as *mut CodeAssembler,
                CodeStubArguments::GetLengthWithReceiver(&raw const args).to_Node_ptr(),
                value.to_Node_ptr(),
            );
        }
    }

    pub unsafe fn InitIteratingArrayBuiltinBody(
        this: *mut Self,
        context: TNode_Context,
        receiver: TNode_JSAny,
        callbackfn: TNode_Object,
        this_arg: TNode_JSAny,
        argc: TNode_IntPtrT,
    ) {
        (*this).context_ = context;
        (*this).receiver_ = receiver;
        (*this).callbackfn_ = callbackfn;
        (*this).this_arg_ = this_arg;
        (*this).argc_ = argc;
    }

    pub unsafe fn GenerateIteratingTypedArrayBuiltinBody(
        this: *mut Self,
        name: *const i8,
        generator: *const __Cr_function_fn_50cb8,
        processor: *const __Cr_function_fn_7e19f,
        direction: CodeStubAssembler_ForEachDirection,
    ) {
        (*this).name_ = name;
        let mut throw_not_typed_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut throw_not_typed_array,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_not_typed_array = rt::guard(&raw mut throw_not_typed_array);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny((*this).receiver_),
            )),
            &raw mut throw_not_typed_array,
            goto_hint::kNone,
        );
        let typed_array_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                this as *mut CodeAssembler,
                (*this).receiver_,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayMap(
                this as *mut CodeStubAssembler,
                typed_array_map,
            )),
            &raw mut throw_not_typed_array,
            goto_hint::kNone,
        );
        let typed_array = CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSTypedArray_JSTypedArray(
            &mut CodeAssembler::Cast_JSAny(this as *mut CodeAssembler, (*this).receiver_, rt::EMPTY.as_ptr()),
        );
        (*this).o_ = TNode_JSReceiver::new_JSTypedArray(typed_array);
        let mut throw_detached = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut throw_detached, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_detached = rt::guard(&raw mut throw_detached);
        (*this).len_ = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            typed_array,
            typed_array_access_mode::kRead,
            &raw mut throw_detached,
            optional_TNode_Int32T::new(nullopt),
        );
        let mut throw_not_callable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut throw_not_callable,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_not_callable = rt::guard(&raw mut throw_not_callable);
        let mut distinguish_types = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut distinguish_types,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _distinguish_types = rt::guard(&raw mut distinguish_types);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object((*this).callbackfn_),
            )),
            &raw mut throw_not_callable,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallableMap(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            this as *mut CodeAssembler,
                            (*this).callbackfn_,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            )),
            &raw mut distinguish_types,
            &raw mut throw_not_callable,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_not_typed_array);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            (*this).context_,
            message_template::kNotTypedArray,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_not_callable);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            (*this).context_,
            message_template::kCalledNonCallable,
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda((*this).callbackfn_),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_detached);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            (*this).context_,
            message_template::kTypedArrayValidateErrorOperation,
            (*this).name_,
            std::ptr::null::<i8>(),
        );
        let mut unexpected_instance_type = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut unexpected_instance_type,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _unexpected_instance_type = rt::guard(&raw mut unexpected_instance_type);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut unexpected_instance_type);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
        let mut elements_kinds = rt::room!(vector_i32);
        vector_i32::ctor_initializer_list_i32(
            &raw mut elements_kinds,
            initializer_list_i32 {
                __begin_: &[
                    UINT8_ELEMENTS as i32,
                    INT8_ELEMENTS as i32,
                    UINT16_ELEMENTS as i32,
                    INT16_ELEMENTS as i32,
                    UINT32_ELEMENTS as i32,
                    INT32_ELEMENTS as i32,
                    BIGUINT64_ELEMENTS as i32,
                    BIGINT64_ELEMENTS as i32,
                    UINT8_CLAMPED_ELEMENTS as i32,
                    FLOAT32_ELEMENTS as i32,
                    FLOAT64_ELEMENTS as i32,
                    FLOAT16_ELEMENTS as i32,
                    RAB_GSAB_UINT8_ELEMENTS as i32,
                    RAB_GSAB_INT8_ELEMENTS as i32,
                    RAB_GSAB_UINT16_ELEMENTS as i32,
                    RAB_GSAB_INT16_ELEMENTS as i32,
                    RAB_GSAB_UINT32_ELEMENTS as i32,
                    RAB_GSAB_INT32_ELEMENTS as i32,
                    RAB_GSAB_BIGUINT64_ELEMENTS as i32,
                    RAB_GSAB_BIGINT64_ELEMENTS as i32,
                    RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
                    RAB_GSAB_FLOAT32_ELEMENTS as i32,
                    RAB_GSAB_FLOAT64_ELEMENTS as i32,
                    RAB_GSAB_FLOAT16_ELEMENTS as i32,
                ] as *const [i32; 24] as *const i32,
                __size_: 24,
            },
        );
        let _elements_kinds = rt::guard(&raw mut elements_kinds);
        let mut labels = rt::room!(list_CodeAssemblerLabel);
        list_CodeAssemblerLabel::ctor(&raw mut labels);
        let _labels = rt::guard(&raw mut labels);
        let mut i: usize = 0;
        while i < vector_i32::size(&raw const elements_kinds) {
            list_CodeAssemblerLabel::emplace_back_ArrayBuiltinsAssembler_ptr(&raw mut labels, &mut { this });
            i = i.wrapping_add(1);
        }
        let mut label_ptrs = vector_CodeAssemblerLabel_ptr::new();
        let _label_ptrs = rt::guard(&raw mut label_ptrs);
        let mut begin_1 = list_CodeAssemblerLabel::begin(&raw mut labels);
        let end_1 = list_CodeAssemblerLabel::end(&raw mut labels);
        while op_ne(begin_1, end_1) {
            let label: *mut CodeAssemblerLabel = begin_1.op_deref();
            vector_CodeAssemblerLabel_ptr::push_back(&raw mut label_ptrs, &mut { label });
            __list_iterator_CodeAssemblerLabel_void_ptr::op_inc(&raw mut begin_1);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut distinguish_types);
        __Cr_function_fn_50cb8::call(generator, this);
        let array_buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
            this as *mut CodeStubAssembler,
            TNode_JSArrayBufferView::new_JSTypedArray(typed_array),
        );
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, typed_array_map);
        CodeAssembler::Switch(
            this as *mut CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut unexpected_instance_type,
            vector_i32::data(&raw mut elements_kinds),
            vector_CodeAssemblerLabel_ptr::data(&raw mut label_ptrs),
            list_CodeAssemblerLabel::size(&raw const labels),
        );
        let mut i: usize = 0;
        let mut it = list_CodeAssemblerLabel::begin(&raw mut labels);
        while op_ne(it, list_CodeAssemblerLabel::end(&raw mut labels)) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, it.op_deref());
            (*this).source_elements_kind_ = *vector_i32::op_index(&raw mut elements_kinds, i) as ElementsKind;
            Self::VisitAllTypedArrayElements(this, array_buffer, processor, direction, typed_array);
            Self::ReturnFromBuiltin(
                this,
                TNode_Object::new_JSAny(TypedCodeAssemblerVariable_JSAny::value(&raw const (*this).a_)),
            );
            i = i.wrapping_add(1);
            __list_iterator_CodeAssemblerLabel_void_ptr::op_inc(&raw mut it);
        }
    }

    pub unsafe fn VisitAllTypedArrayElements(
        this: *mut Self,
        mut array_buffer: TNode_JSArrayBuffer,
        processor: *const __Cr_function_fn_7e19f,
        direction: CodeStubAssembler_ForEachDirection,
        mut typed_array: TNode_JSTypedArray,
    ) {
        let list = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut (*this).a_ as *mut CodeAssemblerVariable,
                    &raw mut (*this).k_ as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssembler::zone(this as *const CodeAssembler),
        );
        let mut start = CodeAssembler::UintPtrConstant(this as *mut CodeAssembler, 0);
        let mut end = (*this).len_;
        let mut advance_mode: CodeStubAssembler_IndexAdvanceMode = code_stub_assembler_index_advance_mode::kPost;
        let mut incr: i32 = 1;
        if direction == code_stub_assembler_for_each_direction::kReverse {
            swap_TNode_UintPtrT(&raw mut start, &raw mut end);
            advance_mode = code_stub_assembler_index_advance_mode::kPre;
            incr = -1;
        }
        TypedCodeAssemblerVariable_UintPtrT::op_assign(&raw mut (*this).k_, start);
        // TODO(v8:11111): Only RAB-backed TAs need special handling here since the
        // backing store can shrink mid-iteration. This implementation has an
        // overzealous check for GSAB-backed length-tracking TAs. Then again, the
        // non-RAB/GSAB code also has an overzealous detached check for SABs.
        let mut effective_elements_kind = (*this).source_elements_kind_;
        let mut is_rab_gsab = IsRabGsabTypedArrayElementsKind(effective_elements_kind);
        if is_rab_gsab {
            effective_elements_kind = GetCorrespondingNonRabGsabElementsKind(effective_elements_kind);
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_d1ffb);
            CodeStubAssembler::BuildFastLoop_UintPtrT(
                this as *mut CodeStubAssembler,
                &raw const list,
                start,
                end,
                {
                    __Cr_function_fn_d1ffb::ctor_Lambda_void(
                        t_1.p(),
                        ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda {
                            this_: this,
                            is_rab_gsab: &raw mut is_rab_gsab,
                            typed_array: &raw mut typed_array,
                            array_buffer: &raw mut array_buffer,
                            effective_elements_kind: &raw mut effective_elements_kind,
                            processor,
                        },
                    );
                    t_1.live()
                },
                incr,
                CodeStubAssembler::kNoLoopUnrolling,
                advance_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda {
    pub this_: *mut ArrayBuiltinsAssembler,
    pub is_rab_gsab: *mut bool,
    pub typed_array: *mut TNode_JSTypedArray,
    pub array_buffer: *mut TNode_JSArrayBuffer,
    pub effective_elements_kind: *mut ElementsKind,
    pub processor: *const __Cr_function_fn_7e19f,
}

impl ArrayBuiltinsAssembler_VisitAllTypedArrayElements_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_UintPtrT) {
        let mut value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut value, (*this).this_ as *mut CodeAssembler);
        let _value = rt::guard(&raw mut value);
        let mut detached = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut detached, (*this).this_ as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _detached = rt::guard(&raw mut detached);
        let mut process = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut process,
            (*this).this_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _process = rt::guard(&raw mut process);
        if *(*this).is_rab_gsab {
            // If `index` is out of bounds, Get returns undefined.
            CodeStubAssembler::CheckIsValidIntegerIndex(
                (*this).this_ as *mut CodeStubAssembler,
                *(*this).typed_array,
                index,
                &raw mut detached,
            );
        } else {
            CodeAssembler::GotoIf(
                (*this).this_ as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                    &raw mut (*(*this).this_).base.base_TorqueGeneratedExportedMacrosAssembler,
                    *(*this).array_buffer,
                )),
                &raw mut detached,
                goto_hint::kNone,
            );
        }
        let data_ptr =
            CodeStubAssembler::LoadJSTypedArrayDataPtr((*this).this_ as *mut CodeStubAssembler, *(*this).typed_array);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut value,
            TNode_Object::new_Numeric(CodeStubAssembler::LoadFixedTypedArrayElementAsTagged(
                (*this).this_ as *mut CodeStubAssembler,
                data_ptr,
                index,
                *(*this).effective_elements_kind,
            )),
        );
        CodeAssembler::Goto((*this).this_ as *mut CodeAssembler, &raw mut process);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut detached);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut value,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto((*this).this_ as *mut CodeAssembler, &raw mut process);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut process);
        TypedCodeAssemblerVariable_UintPtrT::op_assign(&raw mut (*(*this).this_).k_, index);
        TypedCodeAssemblerVariable_JSAny::op_assign(
            &raw mut (*(*this).this_).a_,
            __Cr_function_fn_7e19f::call(
                (*this).processor,
                (*this).this_,
                TypedCodeAssemblerVariable_Object::value(&raw const value),
                index,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePopAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ArrayPrototypePopAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypePopAssembler) { ArrayPrototypePopAssembler::dtor(this) }
}

impl ArrayPrototypePopAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateArrayPrototypePopImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_ArrayPrototypePop_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ArrayPrototypePop_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c109.p() }),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, this as *mut CodeStubAssembler, argc);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fast,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fast = rt::guard(&raw mut fast);
        // 1) Check that the array has fast elements.
        TorqueGeneratedExportedMacrosAssembler::BranchIfFastJSArray(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            context,
            &raw mut fast,
            &raw mut runtime,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fast);
        {
            let array_receiver = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, receiver, rt::EMPTY.as_ptr()),
            );
            let length = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSArray(array_receiver),
                offset_of!(JSArray, length_) as i32,
            );
            let mut pop_and_return_undefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut pop_and_return_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _pop_and_return_undefined = rt::guard(&raw mut pop_and_return_undefined);
            let mut return_undefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut return_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_undefined = rt::guard(&raw mut return_undefined);
            let mut fast_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut fast_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _fast_elements = rt::guard(&raw mut fast_elements);
            // 2) Ensure that the length is writable.
            TorqueGeneratedExportedMacrosAssembler::EnsureArrayLengthWritable(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSArray(array_receiver),
                ),
                &raw mut runtime,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(length),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut return_undefined,
                goto_hint::kNone,
            );
            // 3) Check that the elements backing store isn't copy-on-write.
            let elements = CodeStubAssembler::LoadElements(
                this as *mut CodeStubAssembler,
                TNode_JSObject::new_JSArray(array_receiver),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Map(CodeStubAssembler::LoadMap(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_FixedArrayBase(elements),
                    )),
                    TNode_0ae0::new_ReadOnly_Map(CodeStubAssembler::FixedCOWArrayMapConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a8b8f.p() }),
                )),
                &raw mut runtime,
                goto_hint::kNone,
            );
            let new_length = CodeAssembler::Int32Sub(
                &raw mut (*this).base.base_CodeAssembler,
                length,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
            );
            // 4) Check that we're not supposed to shrink the backing store, as
            //    implemented in elements.cc:ElementsAccessorBase::SetLengthImpl.
            let capacity =
                CodeStubAssembler::LoadFixedArrayBaseLengthAsUint32(this as *mut CodeStubAssembler, elements);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Int32Add(&raw mut (*this).base.base_CodeAssembler, new_length, new_length),
                        CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            JSObject::kMinAddedElementsCapacity as i32,
                        ),
                    )),
                    TNode_Word32T::new_Uint32T(capacity),
                )),
                &raw mut runtime,
                goto_hint::kNone,
            );
            let new_length_intptr =
                CodeStubAssembler::ChangePositiveInt32ToIntPtr(this as *mut CodeStubAssembler, new_length);
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSArray(array_receiver),
                offset_of!(JSArray, length_) as i32,
                CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, new_length_intptr),
            );
            let elements_kind = CodeStubAssembler::LoadElementsKind(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSArray(array_receiver),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(elements_kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        TERMINAL_FAST_ELEMENTS_KIND as i32,
                    )),
                )),
                &raw mut fast_elements,
                goto_hint::kNone,
            );
            let elements_known_double_array = CodeAssembler::ReinterpretCast_FixedDoubleArray(
                &raw mut (*this).base.base_CodeAssembler,
                elements.to_Node_ptr(),
            );
            let value = CodeStubAssembler::LoadFixedDoubleArrayElement(
                this as *mut CodeStubAssembler,
                elements_known_double_array,
                new_length_intptr,
                &raw mut pop_and_return_undefined,
                &raw mut return_undefined,
                MachineType::Float64(),
            );
            CodeStubAssembler::StoreFixedDoubleArrayHole(
                this as *mut CodeStubAssembler,
                elements_known_double_array,
                new_length_intptr,
            );
            CodeStubArguments::PopAndReturn(
                &raw mut args,
                TNode_JSAny::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                    this as *mut CodeStubAssembler,
                    value,
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut pop_and_return_undefined);
            CodeStubAssembler::StoreFixedDoubleArrayHole(
                this as *mut CodeStubAssembler,
                elements_known_double_array,
                new_length_intptr,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_undefined);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fast_elements);
            let elements_known_fixed_array = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base_CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let value = CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                this as *mut CodeStubAssembler,
                elements_known_fixed_array,
                new_length_intptr,
                0,
                check_bounds::kAlways,
            );
            CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
                this as *mut CodeStubAssembler,
                elements_known_fixed_array,
                new_length_intptr,
                TNode_Object::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(this as *mut CodeStubAssembler)),
                UPDATE_WRITE_BARRIER,
                0,
                check_bounds::kAlways,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(value),
                    TNode_0ae0::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a90c2.p() }),
                )),
                &raw mut return_undefined,
                goto_hint::kNone,
            );
            CodeStubArguments::PopAndReturn(
                &raw mut args,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_undefined);
            CodeStubArguments::PopAndReturn(
                &raw mut args,
                TNode_JSAny::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        // We are not using Parameter(Descriptor::kJSTarget) and loading the value
        // from the current frame here in order to reduce register pressure on the
        // fast path.
        let target = TorqueGeneratedExportedMacrosAssembler::LoadTargetFromFrame(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
        );
        CodeAssembler::TailCallJSBuiltin(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ArrayPop,
            TNode_Object::new_Context(context),
            TNode_Object::new_JSFunction(target),
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            argc,
            CodeStubAssembler::InvalidDispatchHandleConstant(this as *mut CodeStubAssembler),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ArrayPrototypePop(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayPrototypePopAssembler);
        ArrayPrototypePopAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayPrototypePop".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            276,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ArrayPrototypePop);
        ArrayPrototypePopAssembler::GenerateArrayPrototypePopImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePushAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ArrayPrototypePushAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypePushAssembler) { ArrayPrototypePushAssembler::dtor(this) }
}

impl ArrayPrototypePushAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateArrayPrototypePushImpl(this: *mut Self) {
        let mut arg_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut arg_index, &raw mut (*this).base.base_CodeAssembler);
        let _arg_index = rt::guard(&raw mut arg_index);
        let mut default_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut default_label,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut arg_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _default_label = rt::guard(&raw mut default_label);
        let mut smi_transition = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut smi_transition,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _smi_transition = rt::guard(&raw mut smi_transition);
        let mut object_push_pre = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut object_push_pre,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _object_push_pre = rt::guard(&raw mut object_push_pre);
        let mut object_push = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut object_push,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut arg_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _object_push = rt::guard(&raw mut object_push);
        let mut double_push = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut double_push,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut arg_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _double_push = rt::guard(&raw mut double_push);
        let mut double_transition = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut double_transition,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _double_transition = rt::guard(&raw mut double_transition);
        let mut holey_double_push = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut holey_double_push,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut arg_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _holey_double_push = rt::guard(&raw mut holey_double_push);
        let mut holey_double_transition = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut holey_double_transition,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _holey_double_transition = rt::guard(&raw mut holey_double_transition);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_ArrayPrototypePush_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ArrayPrototypePush_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4578.p() }),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, this as *mut CodeStubAssembler, argc);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let mut array_receiver = TNode_JSArray::new();
        let mut kind = TNode_Int32T::new();
        let mut fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fast,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fast = rt::guard(&raw mut fast);
        TorqueGeneratedExportedMacrosAssembler::BranchIfFastJSArray(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            context,
            &raw mut fast,
            &raw mut runtime,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fast);
        array_receiver = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            receiver,
            rt::EMPTY.as_ptr(),
        ));
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut arg_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        kind = CodeStubAssembler::EnsureArrayPushable(
            this as *mut CodeStubAssembler,
            context,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSArray(array_receiver)),
            &raw mut runtime,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindGreaterThan(
                this as *mut CodeStubAssembler,
                kind,
                HOLEY_SMI_ELEMENTS,
            )),
            &raw mut object_push_pre,
            goto_hint::kNone,
        );
        let new_length = CodeStubAssembler::BuildAppendJSArray_CodeStubArguments_ptr(
            this as *mut CodeStubAssembler,
            PACKED_SMI_ELEMENTS,
            array_receiver,
            &raw mut args,
            &raw mut arg_index,
            &raw mut smi_transition,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_Smi(new_length));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut smi_transition);
        let arg = TNode_Object::new_JSAny(CodeStubArguments::AtIndex_TNode_IntPtrT(
            &raw const args,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const arg_index),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(arg),
            )),
            &raw mut default_label,
            goto_hint::kNone,
        );
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            array_receiver,
        );
        // TODO(danno): Use the KeyedStoreGeneric stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        CodeStubAssembler::SetPropertyStrict(
            this as *mut CodeStubAssembler,
            context,
            TNode_JSAny::new_JSArray(array_receiver),
            TNode_Object::new_Number(length),
            arg,
        );
        CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut arg_index, 1);
        // The runtime SetProperty call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArray(array_receiver),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    DICTIONARY_ELEMENTS as i32,
                )),
            )),
            &raw mut default_label,
            goto_hint::kNone,
        );
        CodeStubAssembler::GotoIfNotNumberOrUndefined(this as *mut CodeStubAssembler, arg, &raw mut object_push);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindGreaterThan(
                this as *mut CodeStubAssembler,
                elements_kind,
                PACKED_DOUBLE_ELEMENTS,
            )),
            &raw mut holey_double_push,
            &raw mut double_push,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut object_push_pre);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    HOLEY_DOUBLE_ELEMENTS as i32,
                )),
            )),
            &raw mut holey_double_push,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindGreaterThan(
                this as *mut CodeStubAssembler,
                kind,
                HOLEY_ELEMENTS,
            )),
            &raw mut double_push,
            &raw mut object_push,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut object_push);
        let new_length = CodeStubAssembler::BuildAppendJSArray_CodeStubArguments_ptr(
            this as *mut CodeStubAssembler,
            PACKED_ELEMENTS,
            array_receiver,
            &raw mut args,
            &raw mut arg_index,
            &raw mut default_label,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_Smi(new_length));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut double_push);
        let new_length = CodeStubAssembler::BuildAppendJSArray_CodeStubArguments_ptr(
            this as *mut CodeStubAssembler,
            PACKED_DOUBLE_ELEMENTS,
            array_receiver,
            &raw mut args,
            &raw mut arg_index,
            &raw mut double_transition,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_Smi(new_length));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut double_transition);
        let arg = TNode_Object::new_JSAny(CodeStubArguments::AtIndex_TNode_IntPtrT(
            &raw const args,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const arg_index),
        ));
        CodeStubAssembler::GotoIfNumber(this as *mut CodeStubAssembler, arg, &raw mut default_label);
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            array_receiver,
        );
        // TODO(danno): Use the KeyedStoreGeneric stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        CodeStubAssembler::SetPropertyStrict(
            this as *mut CodeStubAssembler,
            context,
            TNode_JSAny::new_JSArray(array_receiver),
            TNode_Object::new_Number(length),
            arg,
        );
        CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut arg_index, 1);
        // The runtime SetProperty call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArray(array_receiver),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    DICTIONARY_ELEMENTS as i32,
                )),
            )),
            &raw mut default_label,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    HOLEY_DOUBLE_ELEMENTS as i32,
                )),
            )),
            &raw mut holey_double_push,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut object_push);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut holey_double_push);
        let new_length = CodeStubAssembler::BuildAppendJSArray_CodeStubArguments_ptr(
            this as *mut CodeStubAssembler,
            HOLEY_DOUBLE_ELEMENTS,
            array_receiver,
            &raw mut args,
            &raw mut arg_index,
            &raw mut holey_double_transition,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_Smi(new_length));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut holey_double_transition);
        let arg = TNode_Object::new_JSAny(CodeStubArguments::AtIndex_TNode_IntPtrT(
            &raw const args,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const arg_index),
        ));
        CodeStubAssembler::GotoIfNumberOrUndefined(this as *mut CodeStubAssembler, arg, &raw mut default_label);
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            array_receiver,
        );
        // TODO(danno): Use the KeyedStoreGeneric stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        CodeStubAssembler::SetPropertyStrict(
            this as *mut CodeStubAssembler,
            context,
            TNode_JSAny::new_JSArray(array_receiver),
            TNode_Object::new_Number(length),
            arg,
        );
        CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut arg_index, 1);
        // The runtime SetProperty call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArray(array_receiver),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    DICTIONARY_ELEMENTS as i32,
                )),
            )),
            &raw mut default_label,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut object_push);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut default_label);
        {
            rt::large_temp!(t_1, __Cr_function_fn_12ddf);
            __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_6a42b(
                t_1.p(),
                ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda {
                    this_: this,
                    array_receiver,
                    context,
                },
            );
            CodeStubArguments::ForEach(
                &raw const args,
                t_1.live(),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const arg_index),
                TNode_IntPtrT::new(),
            );
        }
        CodeStubArguments::PopAndReturn(
            &raw mut args,
            TNode_JSAny::new_Number(TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                array_receiver,
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        // We are not using Parameter(Descriptor::kJSTarget) and loading the value
        // from the current frame here in order to reduce register pressure on the
        // fast path.
        let target = TorqueGeneratedExportedMacrosAssembler::LoadTargetFromFrame(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
        );
        CodeAssembler::TailCallJSBuiltin(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ArrayPush,
            TNode_Object::new_Context(context),
            TNode_Object::new_JSFunction(target),
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            argc,
            CodeStubAssembler::InvalidDispatchHandleConstant(this as *mut CodeStubAssembler),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ArrayPrototypePush(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayPrototypePushAssembler);
        ArrayPrototypePushAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayPrototypePush".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            383,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ArrayPrototypePush);
        ArrayPrototypePushAssembler::GenerateArrayPrototypePushImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda {
    pub this_: *mut ArrayPrototypePushAssembler,
    pub array_receiver: TNode_JSArray,
    pub context: TNode_Context,
}

impl ArrayPrototypePushAssembler_GenerateArrayPrototypePushImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode_Object) {
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*(*this).this_).base.base_TorqueGeneratedExportedMacrosAssembler,
            (*this).array_receiver,
        );
        CodeStubAssembler::SetPropertyStrict(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            TNode_JSAny::new_JSArray((*this).array_receiver),
            TNode_Object::new_Number(length),
            arg,
        );
    }
}

impl Generate {
    pub unsafe fn ExtractFastJSArray(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ExtractFastJSArrayAssembler);
        ExtractFastJSArrayAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExtractFastJSArray".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            557,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ExtractFastJSArray);
        ExtractFastJSArrayAssembler::GenerateExtractFastJSArrayImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtractFastJSArrayAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ExtractFastJSArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtractFastJSArrayAssembler) { ExtractFastJSArrayAssembler::dtor(this) }
}

impl ExtractFastJSArrayAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateExtractFastJSArrayImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ExtractFastJSArrayDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8a8b6.p() }),
        );
        let array = Self::Parameter_JSArray(
            this,
            ExtractFastJSArrayDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8147d.p() }),
        );
        let begin = CodeStubAssembler::SmiToBInt(
            this as *mut CodeStubAssembler,
            Self::Parameter_Smi(
                this,
                ExtractFastJSArrayDescriptor::kBegin,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ceca4.p() }),
            ),
        );
        let count = CodeStubAssembler::SmiToBInt(
            this as *mut CodeStubAssembler,
            Self::Parameter_Smi(
                this,
                ExtractFastJSArrayDescriptor::kCount,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8fd20.p() }),
            ),
        );
        CodeAssembler::Return_TNode_Object(
            this as *mut CodeAssembler,
            TNode_Object::new_JSArray(CodeStubAssembler::ExtractFastJSArray(
                this as *mut CodeStubAssembler,
                context,
                array,
                begin,
                count,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ExtractFastJSArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSArray(
        this: *mut Self,
        index: ExtractFastJSArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSArray {
        CodeAssembler::Parameter_JSArray(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ExtractFastJSArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn CloneFastJSArray(state: *mut CodeAssemblerState) {
        rt::large!(assembler, CloneFastJSArrayAssembler);
        CloneFastJSArrayAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CloneFastJSArray".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            568,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::CloneFastJSArray);
        CloneFastJSArrayAssembler::GenerateCloneFastJSArrayImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneFastJSArrayAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for CloneFastJSArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneFastJSArrayAssembler) { CloneFastJSArrayAssembler::dtor(this) }
}

impl CloneFastJSArrayAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCloneFastJSArrayImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CloneFastJSArrayDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3356b.p() }),
        );
        let array = Self::Parameter_JSArray(
            this,
            CloneFastJSArrayDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc02c.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            this as *mut CodeAssembler,
            TNode_Object::new_JSArray(CodeStubAssembler::CloneFastJSArray(
                this as *mut CodeStubAssembler,
                context,
                array,
                optional_TNode_AllocationSite::new(nullopt),
                code_stub_assembler_hole_conversion_mode::kDontConvert,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CloneFastJSArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSArray(
        this: *mut Self,
        index: CloneFastJSArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSArray {
        CodeAssembler::Parameter_JSArray(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn CloneFastJSArrayFillingHoles(state: *mut CodeAssemblerState) {
        rt::large!(assembler, CloneFastJSArrayFillingHolesAssembler);
        CloneFastJSArrayFillingHolesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CloneFastJSArrayFillingHoles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            587,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::CloneFastJSArrayFillingHoles,
        );
        CloneFastJSArrayFillingHolesAssembler::GenerateCloneFastJSArrayFillingHolesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneFastJSArrayFillingHolesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for CloneFastJSArrayFillingHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneFastJSArrayFillingHolesAssembler) {
        CloneFastJSArrayFillingHolesAssembler::dtor(this)
    }
}

impl CloneFastJSArrayFillingHolesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCloneFastJSArrayFillingHolesImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CloneFastJSArrayFillingHolesDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b28f9.p() }),
        );
        let array = Self::Parameter_JSArray(
            this,
            CloneFastJSArrayFillingHolesDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9dc5.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            this as *mut CodeAssembler,
            TNode_Object::new_JSArray(CodeStubAssembler::CloneFastJSArray(
                this as *mut CodeStubAssembler,
                context,
                array,
                optional_TNode_AllocationSite::new(nullopt),
                code_stub_assembler_hole_conversion_mode::kConvertToUndefined,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CloneFastJSArrayFillingHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSArray(
        this: *mut Self,
        index: CloneFastJSArrayFillingHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSArray {
        CodeAssembler::Parameter_JSArray(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn TypedArrayPrototypeMap(state: *mut CodeAssemblerState) {
        rt::large!(assembler, TypedArrayPrototypeMapAssembler);
        TypedArrayPrototypeMapAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeMap".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::TypedArrayPrototypeMap);
        TypedArrayPrototypeMapAssembler::GenerateTypedArrayPrototypeMapImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeMapAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayPrototypeMapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeMapAssembler) { TypedArrayPrototypeMapAssembler::dtor(this) }
}

impl TypedArrayPrototypeMapAssembler {
    pub unsafe fn GenerateTypedArrayPrototypeMapImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_TypedArrayPrototypeMap_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            this as *mut CodeStubAssembler,
            argc,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_TypedArrayPrototypeMap_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ec896.p() }),
        );
        let receiver = CodeStubArguments::GetReceiver(&raw const args);
        let callbackfn = CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 0);
        let this_arg = CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 1);
        ArrayBuiltinsAssembler::InitIteratingArrayBuiltinBody(
            this as *mut ArrayBuiltinsAssembler,
            context,
            receiver,
            TNode_Object::new_JSAny(callbackfn),
            this_arg,
            argc,
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_50cb8);
            rt::large_temp!(t_2, __Cr_function_fn_7e19f);
            ArrayBuiltinsAssembler::GenerateIteratingTypedArrayBuiltinBody(
                this as *mut ArrayBuiltinsAssembler,
                c"%TypedArray%.prototype.map".as_ptr(),
                {
                    __Cr_function_fn_50cb8::ctor_member_void(
                        t_1.p(),
                        rt::MemberFn::new(
                            ArrayBuiltinsAssembler::TypedArrayMapResultGenerator
                                as unsafe fn(*mut ArrayBuiltinsAssembler),
                        ),
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_7e19f::ctor_member_void(
                        t_2.p(),
                        rt::MemberFn::new(
                            ArrayBuiltinsAssembler::TypedArrayMapProcessor_plain
                                as unsafe fn(*mut ArrayBuiltinsAssembler, usize, usize) -> TNode_JSAny,
                        ),
                    );
                    t_2.live()
                },
                code_stub_assembler_for_each_direction::kForward,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(this as *mut CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesIndexofAssembler {
    pub base: CodeStubAssembler,
    // Use SIMD code for arrays larger than kSIMDThreshold (in builtins that have
    // SIMD implementations).
    pub kSIMDThreshold: i32,
    pub kCanVectorize: bool,
}

impl ArrayIncludesIndexofAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        (*this).kSIMDThreshold = 48;
        (*this).kCanVectorize = true;
    }
}

pub type ArrayIncludesIndexofAssembler_SearchVariant = u32;
impl ArrayIncludesIndexofAssembler {
    pub const kIncludes: ArrayIncludesIndexofAssembler_SearchVariant = 0;
    pub const kIndexOf: ArrayIncludesIndexofAssembler_SearchVariant = 1;
}

pub type ArrayIncludesIndexofAssembler_SimpleElementKind = i32;
pub mod array_includes_indexof_assembler_simple_element_kind {
    pub const kSmiOrHole: i32 = 0;
    pub const kAny: i32 = 1;
}

impl ArrayIncludesIndexofAssembler {
    #[inline]
    pub unsafe fn ReturnIfEmpty(this: *mut Self, length: TNode_Smi, value: TNode_Object) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiGreaterThan(
                this as *mut CodeStubAssembler,
                length,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn Generate(
        this: *mut Self,
        variant: ArrayIncludesIndexofAssembler_SearchVariant,
        argc: TNode_IntPtrT,
        context: TNode_Context,
    ) {
        let kSearchElementArg: i32 = 0;
        let kFromIndexArg: i32 = 1;
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            this as *mut CodeStubAssembler,
            argc,
        );
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let search_element =
            TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kSearchElementArg));
        let intptr_zero = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0);
        let mut init_index = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut init_index,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _init_index = rt::guard(&raw mut init_index);
        let mut return_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_not_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_not_found = rt::guard(&raw mut return_not_found);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        // Take slow path if not a JSArray, if retrieving elements requires
        // traversing prototype, or if access checks are required.
        TorqueGeneratedExportedMacrosAssembler::BranchIfFastJSArrayForRead(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            context,
            &raw mut init_index,
            &raw mut call_runtime,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut init_index);
        let mut index_var = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut index_var,
            intptr_zero,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _index_var = rt::guard(&raw mut index_var);
        let array = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            receiver,
            rt::EMPTY.as_ptr(),
        ));
        let array_length = CodeStubAssembler::LoadFastJSArrayLength(this as *mut CodeStubAssembler, array);
        let array_length_untagged = CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, array_length);
        {
            // Initialize fromIndex.
            let mut is_smi = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_smi = rt::guard(&raw mut is_smi);
            let mut is_nonsmi = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut is_nonsmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_nonsmi = rt::guard(&raw mut is_nonsmi);
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            // If no fromIndex was passed, default to 0.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubArguments::GetLengthWithoutReceiver(&raw const args)),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kFromIndexArg as isize,
                    )),
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            let start_from = TNode_Object::new_JSAny(CodeStubArguments::AtIndex(&raw const args, kFromIndexArg));
            // Handle Smis and undefined here and everything else in runtime.
            // We must be very careful with side effects from the ToInteger conversion,
            // as the side effects might render previously checked assumptions about
            // the receiver being a fast JSArray and its length invalid.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(start_from),
                )),
                &raw mut is_smi,
                &raw mut is_nonsmi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_nonsmi);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    start_from,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87fac.p() }),
                )),
                &raw mut call_runtime,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_smi);
            let intptr_start_from = CodeStubAssembler::SmiUntag(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    start_from,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut index_var, intptr_start_from);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(intptr_zero),
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            // The fromIndex is negative: add it to the array's length.
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut index_var,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    array_length_untagged,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                ),
            );
            // Clamp negative results at zero.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(intptr_zero),
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut index_var, intptr_zero);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        }
        // Fail early if startIndex >= array.length.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                TNode_WordT::new_IntPtrT(array_length_untagged),
            )),
            &raw mut return_not_found,
            goto_hint::kNone,
        );
        let mut if_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi = rt::guard(&raw mut if_smi);
        let mut if_smiorobjects = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_smiorobjects,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smiorobjects = rt::guard(&raw mut if_smiorobjects);
        let mut if_packed_doubles = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_packed_doubles,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_packed_doubles = rt::guard(&raw mut if_packed_doubles);
        let mut if_holey_doubles = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_holey_doubles,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_holey_doubles = rt::guard(&raw mut if_holey_doubles);
        let elements_kind =
            CodeStubAssembler::LoadElementsKind(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSArray(array));
        let elements =
            CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, TNode_JSObject::new_JSArray(array));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                this as *mut CodeStubAssembler,
                elements_kind,
                HOLEY_SMI_ELEMENTS,
            )),
            &raw mut if_smi,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                this as *mut CodeStubAssembler,
                elements_kind,
                HOLEY_ELEMENTS,
            )),
            &raw mut if_smiorobjects,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::ElementsKindEqual_TNode_Int32T(
                this as *mut CodeStubAssembler,
                elements_kind,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, PACKED_DOUBLE_ELEMENTS as i32),
            )),
            &raw mut if_packed_doubles,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::ElementsKindEqual_TNode_Int32T(
                this as *mut CodeStubAssembler,
                elements_kind,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, HOLEY_DOUBLE_ELEMENTS as i32),
            )),
            &raw mut if_holey_doubles,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                this as *mut CodeStubAssembler,
                elements_kind,
                LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
            )),
            &raw mut if_smiorobjects,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_not_found);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smi);
        let builtin: Builtin =
            if variant as i32 == Self::kIncludes as i32 { builtin::ArrayIncludesSmi } else { builtin::ArrayIndexOfSmi };
        let result = CodeAssembler::CallBuiltin_JSAny_1991(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::SmiTag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
            ),
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smiorobjects);
        let builtin: Builtin = if variant as i32 == Self::kIncludes as i32 {
            builtin::ArrayIncludesSmiOrObject
        } else {
            builtin::ArrayIndexOfSmiOrObject
        };
        let result = CodeAssembler::CallBuiltin_JSAny_1991(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::SmiTag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
            ),
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_packed_doubles);
        let builtin: Builtin = if variant as i32 == Self::kIncludes as i32 {
            builtin::ArrayIncludesPackedDoubles
        } else {
            builtin::ArrayIndexOfPackedDoubles
        };
        let result = CodeAssembler::CallBuiltin_JSAny_1991(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::SmiTag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
            ),
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_holey_doubles);
        let builtin: Builtin = if variant as i32 == Self::kIncludes as i32 {
            builtin::ArrayIncludesHoleyDoubles
        } else {
            builtin::ArrayIndexOfHoleyDoubles
        };
        let result = CodeAssembler::CallBuiltin_JSAny_1991(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::SmiTag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
            ),
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_not_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeStubArguments::PopAndReturn(
                &raw mut args,
                TNode_JSAny::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeStubArguments::PopAndReturn(
                &raw mut args,
                TNode_JSAny::new_Number(CodeAssembler::NumberConstant(&raw mut (*this).base.base_CodeAssembler, -1.0)),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        let start_from =
            TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kFromIndexArg));
        let function: Runtime_FunctionId = if variant as i32 == Self::kIncludes as i32 {
            Runtime::kArrayIncludes_Slow
        } else {
            Runtime::kArrayIndexOf
        };
        CodeStubArguments::PopAndReturn(
            &raw mut args,
            CodeAssembler::CallRuntime_JSAny_448c(
                &raw mut (*this).base.base_CodeAssembler,
                function,
                TNode_Object::new_Context(context),
                array,
                search_element,
                start_from,
            ),
        );
    }

    pub unsafe fn GenerateSmiOrObject(
        this: *mut Self,
        variant: ArrayIncludesIndexofAssembler_SearchVariant,
        context: TNode_Context,
        elements: TNode_FixedArray,
        search_element: TNode_Object,
        array_length: TNode_Smi,
        from_index: TNode_Smi,
        array_kind: ArrayIncludesIndexofAssembler_SimpleElementKind,
    ) {
        let mut index_var = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut index_var,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, from_index),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _index_var = rt::guard(&raw mut index_var);
        let mut search_num = rt::room!(TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(&raw mut search_num, &raw mut (*this).base.base_CodeAssembler);
        let _search_num = rt::guard(&raw mut search_num);
        let array_length_untagged = CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, array_length);
        let mut ident_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut ident_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _ident_loop = rt::guard(&raw mut ident_loop);
        let mut heap_num_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut heap_num_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut search_num as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _heap_num_loop = rt::guard(&raw mut heap_num_loop);
        let mut string_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut string_loop,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _string_loop = rt::guard(&raw mut string_loop);
        let mut bigint_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut bigint_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _bigint_loop = rt::guard(&raw mut bigint_loop);
        let mut undef_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut undef_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _undef_loop = rt::guard(&raw mut undef_loop);
        let mut not_smi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_smi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_smi = rt::guard(&raw mut not_smi);
        let mut not_heap_num = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_heap_num,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_heap_num = rt::guard(&raw mut not_heap_num);
        let mut return_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_found = rt::guard(&raw mut return_found);
        let mut return_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_not_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_not_found = rt::guard(&raw mut return_not_found);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(search_element),
            )),
            &raw mut not_smi,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeStubAssembler::SmiToFloat64(
                this as *mut CodeStubAssembler,
                CodeAssembler::UncheckedCast_Smi_Object(&raw mut (*this).base.base_CodeAssembler, search_element),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut heap_num_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_smi);
        let ho_search_element =
            CodeAssembler::UncheckedCast_HeapObject_Object(&raw mut (*this).base.base_CodeAssembler, search_element);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(ho_search_element),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8a5a.p() }),
                )),
                &raw mut undef_loop,
                goto_hint::kNone,
            );
        }
        let map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, ho_search_element);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsHeapNumberMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1dff.p() }),
            )),
            &raw mut not_heap_num,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeStubAssembler::LoadHeapNumberValue(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_HeapNumber(CodeAssembler::UncheckedCast_HeapNumber_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    ho_search_element,
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut heap_num_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_heap_num);
        let search_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(search_type),
            )),
            &raw mut string_loop,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigIntInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(search_type),
            )),
            &raw mut bigint_loop,
            goto_hint::kNone,
        );
        // Use UniqueInt32Constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Int32T(CodeAssembler::UniqueInt32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                (*this).kCanVectorize as i32,
            )),
            &raw mut ident_loop,
            goto_hint::kNone,
        );
        {
            let mut simd_call = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut simd_call,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _simd_call = rt::guard(&raw mut simd_call);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (*this).kSIMDThreshold as isize,
                    )),
                )),
                &raw mut ident_loop,
                &raw mut simd_call,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut simd_call);
            let simd_function = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::array_indexof_includes_smi_or_object(),
            );
            let result = CodeAssembler::UncheckedCast_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallCFunction_ebe2(
                    &raw mut (*this).base.base_CodeAssembler,
                    simd_function.to_Node_ptr(),
                    optional_MachineType::new_MachineType_0(MachineType::UintPtr()),
                    make_pair_MachineType_TNode_FixedArray_ref(MachineType::TaggedPointer(), elements),
                    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                        MachineType::UintPtr(),
                        array_length_untagged,
                    ),
                    make_pair_MachineType_TNode_IntPtrT(
                        MachineType::UintPtr(),
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                    ),
                    make_pair_MachineType_TNode_Object_ref(MachineType::TaggedPointer(), search_element),
                ),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut index_var,
                CodeAssembler::ReinterpretCast_IntPtrT(&raw mut (*this).base.base_CodeAssembler, result.to_Node_ptr()),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut return_not_found,
                &raw mut return_found,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ident_loop);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                TNode_WordT::new_IntPtrT(array_length_untagged),
            )),
            &raw mut return_not_found,
            goto_hint::kNone,
        );
        let element_k = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
            this as *mut CodeStubAssembler,
            elements,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
            0,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(element_k),
                TNode_0ae0::new_Object(search_element),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2037.p() }),
            )),
            &raw mut return_found,
            goto_hint::kNone,
        );
        CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut ident_loop);
        if variant as i32 == Self::kIncludes as i32 {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut undef_loop);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            let element_k = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                0,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTheHole(
                    this as *mut CodeStubAssembler,
                    element_k,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e3a7.p() }),
                )),
                &raw mut return_found,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    element_k,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36623.p() }),
                )),
                &raw mut return_found,
                goto_hint::kNone,
            );
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut undef_loop);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut heap_num_loop);
        {
            let mut nan_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut nan_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _nan_loop = rt::guard(&raw mut nan_loop);
            let mut not_nan_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut not_nan_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _not_nan_loop = rt::guard(&raw mut not_nan_loop);
            let nan_handling: *mut CodeAssemblerLabel =
                if variant as i32 == Self::kIncludes as i32 { &raw mut nan_loop } else { &raw mut return_not_found };
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Float64Equal(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
                    TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
                )),
                nan_handling,
                goto_hint::kNone,
            );
            // Use UniqueInt32Constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_Int32T(CodeAssembler::UniqueInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ((*this).kCanVectorize
                        && array_kind == array_includes_indexof_assembler_simple_element_kind::kSmiOrHole)
                        as i32,
                )),
                &raw mut not_nan_loop,
                goto_hint::kNone,
            );
            {
                let mut smi_check = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut smi_check,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _smi_check = rt::guard(&raw mut smi_check);
                let mut simd_call = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut simd_call,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _simd_call_2 = rt::guard(&raw mut simd_call);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(array_length_untagged),
                        TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            (*this).kSIMDThreshold as isize,
                        )),
                    )),
                    &raw mut not_nan_loop,
                    &raw mut smi_check,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut smi_check);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(search_element),
                    )),
                    &raw mut simd_call,
                    &raw mut not_nan_loop,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut simd_call);
                let simd_function = CodeAssembler::ExternalConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ExternalReference::array_indexof_includes_smi_or_object(),
                );
                let result = CodeAssembler::UncheckedCast_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallCFunction_ebe2(
                        &raw mut (*this).base.base_CodeAssembler,
                        simd_function.to_Node_ptr(),
                        optional_MachineType::new_MachineType_0(MachineType::UintPtr()),
                        make_pair_MachineType_TNode_FixedArray_ref(MachineType::TaggedPointer(), elements),
                        __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                            MachineType::UintPtr(),
                            array_length_untagged,
                        ),
                        make_pair_MachineType_TNode_IntPtrT(
                            MachineType::UintPtr(),
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                        ),
                        make_pair_MachineType_TNode_Object_ref(MachineType::TaggedPointer(), search_element),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut index_var,
                    CodeAssembler::ReinterpretCast_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        result.to_Node_ptr(),
                    ),
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                        TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            0,
                        )),
                    )),
                    &raw mut return_not_found,
                    &raw mut return_found,
                    branch_hint::kNone,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_nan_loop);
            {
                let mut continue_loop = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut continue_loop,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _continue_loop = rt::guard(&raw mut continue_loop);
                let mut element_k_not_smi = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut element_k_not_smi,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _element_k_not_smi = rt::guard(&raw mut element_k_not_smi);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                        TNode_WordT::new_IntPtrT(array_length_untagged),
                    )),
                    &raw mut return_not_found,
                    goto_hint::kNone,
                );
                let element_k = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    elements,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                    0,
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(element_k),
                    )),
                    &raw mut element_k_not_smi,
                    goto_hint::kNone,
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Float64Equal(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
                        CodeStubAssembler::SmiToFloat64(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                element_k,
                                rt::EMPTY.as_ptr(),
                            )),
                        ),
                    )),
                    &raw mut return_found,
                    &raw mut continue_loop,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut element_k_not_smi);
                let ho_element_k =
                    CodeAssembler::UncheckedCast_HeapObject_Object(&raw mut (*this).base.base_CodeAssembler, element_k);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        ho_element_k,
                    )),
                    &raw mut continue_loop,
                    goto_hint::kNone,
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Float64Equal(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
                        CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, ho_element_k),
                    )),
                    &raw mut return_found,
                    &raw mut continue_loop,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
                CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut not_nan_loop);
            }
            // Array.p.includes uses SameValueZero comparisons, where NaN == NaN.
            if variant as i32 == Self::kIncludes as i32 {
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut nan_loop);
                let mut continue_loop = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut continue_loop,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _continue_loop_2 = rt::guard(&raw mut continue_loop);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                        TNode_WordT::new_IntPtrT(array_length_untagged),
                    )),
                    &raw mut return_not_found,
                    goto_hint::kNone,
                );
                let element_k = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    elements,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                    0,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(element_k),
                    )),
                    &raw mut continue_loop,
                    goto_hint::kNone,
                );
                let ho_element_k =
                    CodeAssembler::UncheckedCast_HeapObject_Object(&raw mut (*this).base.base_CodeAssembler, element_k);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        ho_element_k,
                    )),
                    &raw mut continue_loop,
                    goto_hint::kNone,
                );
                CodeStubAssembler::BranchIfFloat64IsNaN(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, ho_element_k),
                    &raw mut return_found,
                    &raw mut continue_loop,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
                CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut nan_loop);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut string_loop);
        {
            let search_element_string =
                CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                ));
            let mut continue_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_loop,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_loop_3 = rt::guard(&raw mut continue_loop);
            let mut next_iteration = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut next_iteration,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_iteration = rt::guard(&raw mut next_iteration);
            let mut slow_compare = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut slow_compare,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _slow_compare = rt::guard(&raw mut slow_compare);
            let mut runtime = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut runtime,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _runtime = rt::guard(&raw mut runtime);
            let search_length =
                CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, search_element_string);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next_iteration);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next_iteration);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            let element_k = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                0,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(element_k),
                )),
                &raw mut continue_loop,
                goto_hint::kNone,
            );
            let ho_element_k =
                CodeAssembler::UncheckedCast_HeapObject_Object(&raw mut (*this).base.base_CodeAssembler, element_k);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_String_(search_element_string),
                    TNode_0ae0::new_HeapObject(ho_element_k),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41136.p() }),
                )),
                &raw mut return_found,
                goto_hint::kNone,
            );
            let element_k_type = CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, ho_element_k);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(element_k_type),
                )),
                &raw mut continue_loop,
                goto_hint::kNone,
            );
            let string_element_k =
                CodeAssembler::UncheckedCast_String__HeapObject(&raw mut (*this).base.base_CodeAssembler, ho_element_k);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(search_length),
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::LoadStringLengthAsWord(
                        this as *mut CodeStubAssembler,
                        string_element_k,
                    )),
                )),
                &raw mut slow_compare,
                &raw mut continue_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow_compare);
            let mut string_asm = rt::room!(StringBuiltinsAssembler);
            StringBuiltinsAssembler::ctor(
                &raw mut string_asm,
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            );
            let _string_asm = rt::guard(&raw mut string_asm);
            StringBuiltinsAssembler::StringEqual_Core(
                &raw mut string_asm,
                search_element_string,
                TNode_Word32T::new_Uint16T(search_type),
                string_element_k,
                TNode_Word32T::new_Uint16T(element_k_type),
                search_length,
                &raw mut return_found,
                &raw mut continue_loop,
                &raw mut runtime,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
            let result = CodeAssembler::CallRuntime_Object_3cbf(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStringEqual,
                TNode_Object::new_Context(context),
                search_element_string,
                element_k,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(result),
                    TNode_0ae0::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c928.p() }),
                )),
                &raw mut return_found,
                &raw mut continue_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next_iteration);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut bigint_loop);
        {
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            let element_k = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                0,
            );
            let mut continue_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_loop,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_loop_4 = rt::guard(&raw mut continue_loop);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(element_k),
                )),
                &raw mut continue_loop,
                goto_hint::kNone,
            );
            let ho_element_k =
                CodeAssembler::UncheckedCast_HeapObject_Object(&raw mut (*this).base.base_CodeAssembler, element_k);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTheHole(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(ho_element_k),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e0147.p() }),
                )),
                &raw mut continue_loop,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigInt(this as *mut CodeStubAssembler, ho_element_k)),
                &raw mut continue_loop,
                goto_hint::kNone,
            );
            let result = CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kBigIntEqualToBigInt,
                TNode_Object::new_Context(context),
                search_element,
                element_k,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(result),
                    TNode_0ae0::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f406b.p() }),
                )),
                &raw mut return_found,
                &raw mut continue_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut bigint_loop);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_not_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Number(CodeAssembler::NumberConstant(&raw mut (*this).base.base_CodeAssembler, -1.0)),
            );
        }
    }

    pub unsafe fn GeneratePackedDoubles(
        this: *mut Self,
        variant: ArrayIncludesIndexofAssembler_SearchVariant,
        elements: TNode_FixedDoubleArray,
        search_element: TNode_Object,
        array_length: TNode_Smi,
        from_index: TNode_Smi,
    ) {
        let mut index_var = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut index_var,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, from_index),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _index_var = rt::guard(&raw mut index_var);
        let array_length_untagged = CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, array_length);
        let mut nan_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut nan_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _nan_loop = rt::guard(&raw mut nan_loop);
        let mut not_nan_case = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_nan_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_nan_case = rt::guard(&raw mut not_nan_case);
        let mut not_nan_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut not_nan_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_nan_loop = rt::guard(&raw mut not_nan_loop);
        let mut hole_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut hole_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _hole_loop = rt::guard(&raw mut hole_loop);
        let mut search_notnan = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut search_notnan,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _search_notnan = rt::guard(&raw mut search_notnan);
        let mut return_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_found = rt::guard(&raw mut return_found);
        let mut return_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_not_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_not_found = rt::guard(&raw mut return_not_found);
        let mut search_num = rt::room!(TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(&raw mut search_num, &raw mut (*this).base.base_CodeAssembler);
        let _search_num = rt::guard(&raw mut search_num);
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeAssembler::Float64Constant(&raw mut (*this).base.base_CodeAssembler, 0.0),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(search_element),
            )),
            &raw mut search_notnan,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeStubAssembler::SmiToFloat64(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut not_nan_case);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut search_notnan);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut return_not_found,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeStubAssembler::LoadHeapNumberValue(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let nan_handling: *mut CodeAssemblerLabel =
            if variant as i32 == Self::kIncludes as i32 { &raw mut nan_loop } else { &raw mut return_not_found };
        CodeStubAssembler::BranchIfFloat64IsNaN(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
            nan_handling,
            &raw mut not_nan_case,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_nan_case);
        // Use UniqueInt32Constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Int32T(CodeAssembler::UniqueInt32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                (*this).kCanVectorize as i32,
            )),
            &raw mut not_nan_loop,
            goto_hint::kNone,
        );
        {
            let mut simd_call = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut simd_call,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _simd_call = rt::guard(&raw mut simd_call);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (*this).kSIMDThreshold as isize,
                    )),
                )),
                &raw mut not_nan_loop,
                &raw mut simd_call,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut simd_call);
            let simd_function = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::array_indexof_includes_double(),
            );
            let result = CodeAssembler::UncheckedCast_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallCFunction_1805(
                    &raw mut (*this).base.base_CodeAssembler,
                    simd_function.to_Node_ptr(),
                    optional_MachineType::new_MachineType_0(MachineType::UintPtr()),
                    make_pair_MachineType_b79b(MachineType::TaggedPointer(), elements),
                    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                        MachineType::UintPtr(),
                        array_length_untagged,
                    ),
                    make_pair_MachineType_TNode_IntPtrT(
                        MachineType::UintPtr(),
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                    ),
                    make_pair_MachineType_TNode_Object_ref(MachineType::TaggedPointer(), search_element),
                ),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut index_var,
                CodeAssembler::ReinterpretCast_IntPtrT(&raw mut (*this).base.base_CodeAssembler, result.to_Node_ptr()),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut return_not_found,
                &raw mut return_found,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_nan_loop);
        {
            let mut continue_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_loop,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_loop = rt::guard(&raw mut continue_loop);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            let element_k = CodeStubAssembler::LoadFixedDoubleArrayElement(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                MachineType::Float64(),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Float64Equal(
                    &raw mut (*this).base.base_CodeAssembler,
                    element_k,
                    TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
                )),
                &raw mut return_found,
                &raw mut continue_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut not_nan_loop);
        }
        // Array.p.includes uses SameValueZero comparisons, where NaN == NaN.
        if variant as i32 == Self::kIncludes as i32 {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut nan_loop);
            let mut continue_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_loop,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_loop_2 = rt::guard(&raw mut continue_loop);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            let element_k = CodeStubAssembler::LoadFixedDoubleArrayElement(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                MachineType::Float64(),
            );
            CodeStubAssembler::BranchIfFloat64IsNaN(
                this as *mut CodeStubAssembler,
                element_k,
                &raw mut return_found,
                &raw mut continue_loop,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut nan_loop);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_not_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Number(CodeAssembler::NumberConstant(&raw mut (*this).base.base_CodeAssembler, -1.0)),
            );
        }
    }

    pub unsafe fn GenerateHoleyDoubles(
        this: *mut Self,
        variant: ArrayIncludesIndexofAssembler_SearchVariant,
        elements: TNode_FixedDoubleArray,
        search_element: TNode_Object,
        array_length: TNode_Smi,
        from_index: TNode_Smi,
    ) {
        let mut index_var = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut index_var,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, from_index),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _index_var = rt::guard(&raw mut index_var);
        let array_length_untagged = CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, array_length);
        let mut nan_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut nan_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _nan_loop = rt::guard(&raw mut nan_loop);
        let mut not_nan_case = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_nan_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_nan_case = rt::guard(&raw mut not_nan_case);
        let mut not_nan_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut not_nan_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_nan_loop = rt::guard(&raw mut not_nan_loop);
        let mut hole_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut hole_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut index_var as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _hole_loop = rt::guard(&raw mut hole_loop);
        let mut search_notnan = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut search_notnan,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _search_notnan = rt::guard(&raw mut search_notnan);
        let mut return_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_found = rt::guard(&raw mut return_found);
        let mut return_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_not_found,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_not_found = rt::guard(&raw mut return_not_found);
        let mut search_num = rt::room!(TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(&raw mut search_num, &raw mut (*this).base.base_CodeAssembler);
        let _search_num = rt::guard(&raw mut search_num);
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeAssembler::Float64Constant(&raw mut (*this).base.base_CodeAssembler, 0.0),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(search_element),
            )),
            &raw mut search_notnan,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeStubAssembler::SmiToFloat64(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut not_nan_case);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut search_notnan);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                search_element,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_da136.p() }),
            )),
            &raw mut hole_loop,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut return_not_found,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            &raw mut search_num,
            CodeStubAssembler::LoadHeapNumberValue(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let nan_handling: *mut CodeAssemblerLabel =
            if variant as i32 == Self::kIncludes as i32 { &raw mut nan_loop } else { &raw mut return_not_found };
        CodeStubAssembler::BranchIfFloat64IsNaN(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
            nan_handling,
            &raw mut not_nan_case,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_nan_case);
        // Use UniqueInt32Constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Int32T(CodeAssembler::UniqueInt32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                (*this).kCanVectorize as i32,
            )),
            &raw mut not_nan_loop,
            goto_hint::kNone,
        );
        {
            let mut simd_call = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut simd_call,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _simd_call = rt::guard(&raw mut simd_call);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (*this).kSIMDThreshold as isize,
                    )),
                )),
                &raw mut not_nan_loop,
                &raw mut simd_call,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut simd_call);
            let simd_function = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::array_indexof_includes_double(),
            );
            let result = CodeAssembler::UncheckedCast_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallCFunction_1805(
                    &raw mut (*this).base.base_CodeAssembler,
                    simd_function.to_Node_ptr(),
                    optional_MachineType::new_MachineType_0(MachineType::UintPtr()),
                    make_pair_MachineType_b79b(MachineType::TaggedPointer(), elements),
                    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                        MachineType::UintPtr(),
                        array_length_untagged,
                    ),
                    make_pair_MachineType_TNode_IntPtrT(
                        MachineType::UintPtr(),
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                    ),
                    make_pair_MachineType_TNode_Object_ref(MachineType::TaggedPointer(), search_element),
                ),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut index_var,
                CodeAssembler::ReinterpretCast_IntPtrT(&raw mut (*this).base.base_CodeAssembler, result.to_Node_ptr()),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut return_not_found,
                &raw mut return_found,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_nan_loop);
        {
            let mut continue_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_loop,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_loop = rt::guard(&raw mut continue_loop);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            // No need for hole checking here; the following Float64Equal will
            // return 'not equal' for holes anyway.
            let element_k = CodeStubAssembler::LoadFixedDoubleArrayElement(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                MachineType::Float64(),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Float64Equal(
                    &raw mut (*this).base.base_CodeAssembler,
                    element_k,
                    TypedCodeAssemblerVariable_Float64T::value(&raw const search_num),
                )),
                &raw mut return_found,
                &raw mut continue_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut not_nan_loop);
        }
        // Array.p.includes uses SameValueZero comparisons, where NaN == NaN.
        if variant as i32 == Self::kIncludes as i32 {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut nan_loop);
            let mut continue_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_loop,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_loop_2 = rt::guard(&raw mut continue_loop);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                    TNode_WordT::new_IntPtrT(array_length_untagged),
                )),
                &raw mut return_not_found,
                goto_hint::kNone,
            );
            // Load double value or continue if it's the hole NaN.
            let element_k = CodeStubAssembler::LoadFixedDoubleArrayElement(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                &raw mut continue_loop,
                &raw mut continue_loop,
                MachineType::Float64(),
            );
            CodeStubAssembler::BranchIfFloat64IsNaN(
                this as *mut CodeStubAssembler,
                element_k,
                &raw mut return_found,
                &raw mut continue_loop,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_loop);
            CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut nan_loop);
        }
        // Array.p.includes treats the hole as undefined.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut hole_loop);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var)),
                TNode_WordT::new_IntPtrT(array_length_untagged),
            )),
            &raw mut return_not_found,
            goto_hint::kNone,
        );
        // Try to find undefined. If we find an explicit double encoded undefined,
        // go to `return_found`. For double holes, go to `return_found` only if we
        // check for existance of undefined. When computing the index, holes are
        // ignored (we don't pass a label).
        CodeStubAssembler::LoadFixedDoubleArrayElement(
            this as *mut CodeStubAssembler,
            elements,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
            &raw mut return_found,
            if variant as i32 == Self::kIncludes as i32 {
                &raw mut return_found
            } else {
                std::ptr::null_mut::<CodeAssemblerLabel>()
            },
            MachineType::None_(),
        );
        CodeStubAssembler::Increment_IntPtrT(this as *mut CodeStubAssembler, &raw mut index_var, 1);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut hole_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const index_var),
                )),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_not_found);
        if variant as i32 == Self::kIncludes as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Number(CodeAssembler::NumberConstant(&raw mut (*this).base.base_CodeAssembler, -1.0)),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIncludesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesAssembler) { ArrayIncludesAssembler::dtor(this) }
}

impl ArrayIncludesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIncludesImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_ArrayIncludes_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ArrayIncludes_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2849f.p() }),
        );
        ArrayIncludesIndexofAssembler::Generate(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIncludes,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIncludes(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIncludesAssembler);
        ArrayIncludesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIncludes".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1325,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIncludes);
        ArrayIncludesAssembler::GenerateArrayIncludesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesSmiAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIncludesSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesSmiAssembler) { ArrayIncludesSmiAssembler::dtor(this) }
}

impl ArrayIncludesSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIncludesSmiImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ArrayIncludesSmiDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3162f.p() }),
        );
        let elements = Self::Parameter_FixedArray(
            this,
            ArrayIncludesSmiDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e609e.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIncludesSmiDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6f9e8.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIncludesSmiDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b1d3.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIncludesSmiDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d26a0.p() }),
        );
        ArrayIncludesIndexofAssembler::GenerateSmiOrObject(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIncludes,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            array_includes_indexof_assembler_simple_element_kind::kSmiOrHole,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ArrayIncludesSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FixedArray(
        this: *mut Self,
        index: ArrayIncludesSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArray {
        CodeAssembler::Parameter_FixedArray(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIncludesSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIncludesSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIncludesSmi(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIncludesSmiAssembler);
        ArrayIncludesSmiAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIncludesSmi".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1333,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIncludesSmi);
        ArrayIncludesSmiAssembler::GenerateArrayIncludesSmiImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesSmiOrObjectAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIncludesSmiOrObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesSmiOrObjectAssembler) { ArrayIncludesSmiOrObjectAssembler::dtor(this) }
}

impl ArrayIncludesSmiOrObjectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIncludesSmiOrObjectImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ArrayIncludesSmiOrObjectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7092f.p() }),
        );
        let elements = Self::Parameter_FixedArray(
            this,
            ArrayIncludesSmiOrObjectDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65500.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIncludesSmiOrObjectDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ef5c6.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIncludesSmiOrObjectDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_adf25.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIncludesSmiOrObjectDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9e709.p() }),
        );
        ArrayIncludesIndexofAssembler::GenerateSmiOrObject(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIncludes,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            array_includes_indexof_assembler_simple_element_kind::kAny,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ArrayIncludesSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FixedArray(
        this: *mut Self,
        index: ArrayIncludesSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArray {
        CodeAssembler::Parameter_FixedArray(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIncludesSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIncludesSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIncludesSmiOrObject(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIncludesSmiOrObjectAssembler);
        ArrayIncludesSmiOrObjectAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIncludesSmiOrObject".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1344,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIncludesSmiOrObject);
        ArrayIncludesSmiOrObjectAssembler::GenerateArrayIncludesSmiOrObjectImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesPackedDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIncludesPackedDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesPackedDoublesAssembler) {
        ArrayIncludesPackedDoublesAssembler::dtor(this)
    }
}

impl ArrayIncludesPackedDoublesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIncludesPackedDoublesImpl(this: *mut Self) {
        let elements = Self::Parameter_FixedArrayBase(
            this,
            ArrayIncludesPackedDoublesDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6525.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIncludesPackedDoublesDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_43c8f.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIncludesPackedDoublesDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf5f4.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIncludesPackedDoublesDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_15031.p() }),
        );
        ArrayIncludesIndexofAssembler::ReturnIfEmpty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut (*this).base.base)),
        );
        ArrayIncludesIndexofAssembler::GeneratePackedDoubles(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIncludes,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn Parameter_FixedArrayBase(
        this: *mut Self,
        index: ArrayIncludesPackedDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArrayBase {
        CodeAssembler::Parameter_FixedArrayBase(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIncludesPackedDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIncludesPackedDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIncludesPackedDoubles(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIncludesPackedDoublesAssembler);
        ArrayIncludesPackedDoublesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIncludesPackedDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1355,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIncludesPackedDoubles);
        ArrayIncludesPackedDoublesAssembler::GenerateArrayIncludesPackedDoublesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesHoleyDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIncludesHoleyDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesHoleyDoublesAssembler) { ArrayIncludesHoleyDoublesAssembler::dtor(this) }
}

impl ArrayIncludesHoleyDoublesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIncludesHoleyDoublesImpl(this: *mut Self) {
        let elements = Self::Parameter_FixedArrayBase(
            this,
            ArrayIncludesHoleyDoublesDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aefb9.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIncludesHoleyDoublesDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c22e3.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIncludesHoleyDoublesDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5c88.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIncludesHoleyDoublesDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4fb5d.p() }),
        );
        ArrayIncludesIndexofAssembler::ReturnIfEmpty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut (*this).base.base)),
        );
        ArrayIncludesIndexofAssembler::GenerateHoleyDoubles(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIncludes,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn Parameter_FixedArrayBase(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArrayBase {
        CodeAssembler::Parameter_FixedArrayBase(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIncludesHoleyDoubles(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIncludesHoleyDoublesAssembler);
        ArrayIncludesHoleyDoublesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIncludesHoleyDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1366,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIncludesHoleyDoubles);
        ArrayIncludesHoleyDoublesAssembler::GenerateArrayIncludesHoleyDoublesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIndexOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfAssembler) { ArrayIndexOfAssembler::dtor(this) }
}

impl ArrayIndexOfAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIndexOfImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_ArrayIndexOf_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ArrayIndexOf_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b90df.p() }),
        );
        ArrayIncludesIndexofAssembler::Generate(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIndexOf,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIndexOf(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIndexOfAssembler);
        ArrayIndexOfAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIndexOf".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1378,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIndexOf);
        ArrayIndexOfAssembler::GenerateArrayIndexOfImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfSmiAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIndexOfSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfSmiAssembler) { ArrayIndexOfSmiAssembler::dtor(this) }
}

impl ArrayIndexOfSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIndexOfSmiImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ArrayIndexOfSmiDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_12500.p() }),
        );
        let elements = Self::Parameter_FixedArray(
            this,
            ArrayIndexOfSmiDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1cea.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIndexOfSmiDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee405.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIndexOfSmiDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0f070.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIndexOfSmiDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fbcd.p() }),
        );
        ArrayIncludesIndexofAssembler::GenerateSmiOrObject(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIndexOf,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            array_includes_indexof_assembler_simple_element_kind::kSmiOrHole,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ArrayIndexOfSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FixedArray(
        this: *mut Self,
        index: ArrayIndexOfSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArray {
        CodeAssembler::Parameter_FixedArray(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIndexOfSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIndexOfSmiDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIndexOfSmi(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIndexOfSmiAssembler);
        ArrayIndexOfSmiAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIndexOfSmi".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1386,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIndexOfSmi);
        ArrayIndexOfSmiAssembler::GenerateArrayIndexOfSmiImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfSmiOrObjectAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIndexOfSmiOrObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfSmiOrObjectAssembler) { ArrayIndexOfSmiOrObjectAssembler::dtor(this) }
}

impl ArrayIndexOfSmiOrObjectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIndexOfSmiOrObjectImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ArrayIndexOfSmiOrObjectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99a36.p() }),
        );
        let elements = Self::Parameter_FixedArray(
            this,
            ArrayIndexOfSmiOrObjectDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f00dd.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIndexOfSmiOrObjectDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50267.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIndexOfSmiOrObjectDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b40e1.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIndexOfSmiOrObjectDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4795.p() }),
        );
        ArrayIncludesIndexofAssembler::GenerateSmiOrObject(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIndexOf,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            array_includes_indexof_assembler_simple_element_kind::kAny,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ArrayIndexOfSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FixedArray(
        this: *mut Self,
        index: ArrayIndexOfSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArray {
        CodeAssembler::Parameter_FixedArray(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIndexOfSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIndexOfSmiOrObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIndexOfSmiOrObject(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIndexOfSmiOrObjectAssembler);
        ArrayIndexOfSmiOrObjectAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIndexOfSmiOrObject".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1397,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIndexOfSmiOrObject);
        ArrayIndexOfSmiOrObjectAssembler::GenerateArrayIndexOfSmiOrObjectImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfPackedDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIndexOfPackedDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfPackedDoublesAssembler) { ArrayIndexOfPackedDoublesAssembler::dtor(this) }
}

impl ArrayIndexOfPackedDoublesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIndexOfPackedDoublesImpl(this: *mut Self) {
        let elements = Self::Parameter_FixedArrayBase(
            this,
            ArrayIndexOfPackedDoublesDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6df24.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIndexOfPackedDoublesDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_48dc5.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIndexOfPackedDoublesDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_38e60.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIndexOfPackedDoublesDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e48b7.p() }),
        );
        ArrayIncludesIndexofAssembler::ReturnIfEmpty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode_Object::new_Number(CodeAssembler::NumberConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                -1.0,
            )),
        );
        ArrayIncludesIndexofAssembler::GeneratePackedDoubles(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIndexOf,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn Parameter_FixedArrayBase(
        this: *mut Self,
        index: ArrayIndexOfPackedDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArrayBase {
        CodeAssembler::Parameter_FixedArrayBase(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIndexOfPackedDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIndexOfPackedDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIndexOfPackedDoubles(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIndexOfPackedDoublesAssembler);
        ArrayIndexOfPackedDoublesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIndexOfPackedDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1408,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIndexOfPackedDoubles);
        ArrayIndexOfPackedDoublesAssembler::GenerateArrayIndexOfPackedDoublesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfHoleyDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

impl rt::Destroy for ArrayIndexOfHoleyDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfHoleyDoublesAssembler) { ArrayIndexOfHoleyDoublesAssembler::dtor(this) }
}

impl ArrayIndexOfHoleyDoublesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::ctor(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    pub unsafe fn GenerateArrayIndexOfHoleyDoublesImpl(this: *mut Self) {
        let elements = Self::Parameter_FixedArrayBase(
            this,
            ArrayIndexOfHoleyDoublesDescriptor::kElements,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bbaed.p() }),
        );
        let search_element = Self::Parameter_Object(
            this,
            ArrayIndexOfHoleyDoublesDescriptor::kSearchElement,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cbdab.p() }),
        );
        let array_length = Self::Parameter_Smi(
            this,
            ArrayIndexOfHoleyDoublesDescriptor::kLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9827f.p() }),
        );
        let from_index = Self::Parameter_Smi(
            this,
            ArrayIndexOfHoleyDoublesDescriptor::kFromIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45e05.p() }),
        );
        ArrayIncludesIndexofAssembler::ReturnIfEmpty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode_Object::new_Number(CodeAssembler::NumberConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                -1.0,
            )),
        );
        ArrayIncludesIndexofAssembler::GenerateHoleyDoubles(
            this as *mut ArrayIncludesIndexofAssembler,
            ArrayIncludesIndexofAssembler::kIndexOf,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn Parameter_FixedArrayBase(
        this: *mut Self,
        index: ArrayIndexOfHoleyDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FixedArrayBase {
        CodeAssembler::Parameter_FixedArrayBase(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayIndexOfHoleyDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ArrayIndexOfHoleyDoublesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayIncludesIndexofAssembler::dtor(this as *mut ArrayIncludesIndexofAssembler);
    }
}

impl Generate {
    pub unsafe fn ArrayIndexOfHoleyDoubles(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIndexOfHoleyDoublesAssembler);
        ArrayIndexOfHoleyDoublesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIndexOfHoleyDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1419,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ArrayIndexOfHoleyDoubles);
        ArrayIndexOfHoleyDoublesAssembler::GenerateArrayIndexOfHoleyDoublesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeValuesAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ArrayPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeValuesAssembler) { ArrayPrototypeValuesAssembler::dtor(this) }
}

impl ArrayPrototypeValuesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateArrayPrototypeValuesImpl(this: *mut Self) {
        let context = Self::Parameter_NativeContext(
            this,
            Builtin_ArrayPrototypeValues_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e2c2a.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_ArrayPrototypeValues_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bfd1b.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSArrayIterator(TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                CodeStubAssembler::ToObject_Inline(
                    this as *mut CodeStubAssembler,
                    TNode_Context::new_NativeContext(context),
                    receiver,
                ),
                iteration_kind::kValues,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(
        this: *mut Self,
        index: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_NativeContext {
        CodeAssembler::Parameter_NativeContext(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ArrayPrototypeValues(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayPrototypeValuesAssembler);
        ArrayPrototypeValuesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayPrototypeValues".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1431,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ArrayPrototypeValues);
        ArrayPrototypeValuesAssembler::GenerateArrayPrototypeValuesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeEntriesAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ArrayPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeEntriesAssembler) { ArrayPrototypeEntriesAssembler::dtor(this) }
}

impl ArrayPrototypeEntriesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateArrayPrototypeEntriesImpl(this: *mut Self) {
        let context = Self::Parameter_NativeContext(
            this,
            Builtin_ArrayPrototypeEntries_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_72f72.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_ArrayPrototypeEntries_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_691c0.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSArrayIterator(TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                CodeStubAssembler::ToObject_Inline(
                    this as *mut CodeStubAssembler,
                    TNode_Context::new_NativeContext(context),
                    receiver,
                ),
                iteration_kind::kEntries,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(
        this: *mut Self,
        index: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_NativeContext {
        CodeAssembler::Parameter_NativeContext(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ArrayPrototypeEntries(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayPrototypeEntriesAssembler);
        ArrayPrototypeEntriesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayPrototypeEntries".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1439,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ArrayPrototypeEntries);
        ArrayPrototypeEntriesAssembler::GenerateArrayPrototypeEntriesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeKeysAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ArrayPrototypeKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeKeysAssembler) { ArrayPrototypeKeysAssembler::dtor(this) }
}

impl ArrayPrototypeKeysAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateArrayPrototypeKeysImpl(this: *mut Self) {
        let context = Self::Parameter_NativeContext(
            this,
            Builtin_ArrayPrototypeKeys_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bc4bc.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_ArrayPrototypeKeys_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b59a0.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSArrayIterator(TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                CodeStubAssembler::ToObject_Inline(
                    this as *mut CodeStubAssembler,
                    TNode_Context::new_NativeContext(context),
                    receiver,
                ),
                iteration_kind::kKeys,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(
        this: *mut Self,
        index: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_NativeContext {
        CodeAssembler::Parameter_NativeContext(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ArrayPrototypeKeys(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayPrototypeKeysAssembler);
        ArrayPrototypeKeysAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayPrototypeKeys".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1447,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ArrayPrototypeKeys);
        ArrayPrototypeKeysAssembler::GenerateArrayPrototypeKeysImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIteratorPrototypeNextAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ArrayIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIteratorPrototypeNextAssembler) {
        ArrayIteratorPrototypeNextAssembler::dtor(this)
    }
}

impl ArrayIteratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateArrayIteratorPrototypeNextImpl(this: *mut Self) {
        let method_name: *const i8 = c"Array Iterator.prototype.next".as_ptr();
        let context = Self::Parameter_Context(
            this,
            Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2d7cb.p() }),
        );
        let maybe_iterator = Self::Parameter_Object(
            this,
            Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6d8b6.p() }),
        );
        let mut var_done = rt::room!(TypedCodeAssemblerVariable_Boolean);
        TypedCodeAssemblerVariable_Boolean::ctor_TNode_Boolean(
            &raw mut var_done,
            TNode_Boolean::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_done = rt::guard(&raw mut var_done);
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_value,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(&raw mut var_value);
        let mut allocate_entry_if_needed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocate_entry_if_needed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate_entry_if_needed = rt::guard(&raw mut allocate_entry_if_needed);
        let mut allocate_iterator_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocate_iterator_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate_iterator_result = rt::guard(&raw mut allocate_iterator_result);
        let mut if_typedarray = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_typedarray,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_typedarray = rt::guard(&raw mut if_typedarray);
        let mut if_other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_other,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_other = rt::guard(&raw mut if_other);
        let mut if_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array = rt::guard(&raw mut if_array);
        let mut if_generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_generic = rt::guard(&raw mut if_generic);
        let mut set_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut set_done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _set_done = rt::guard(&raw mut set_done);
        // If O does not have all of the internal slots of an Array Iterator Instance
        // (22.1.5.3), throw a TypeError exception
        CodeStubAssembler::ThrowIfNotInstanceType(
            this as *mut CodeStubAssembler,
            context,
            maybe_iterator,
            JS_ARRAY_ITERATOR_TYPE,
            method_name,
        );
        let iterator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArrayIterator_JSArrayIterator(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_iterator,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Let a be O.[[IteratedObject]].
        let array = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayIteratorIteratedObject(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            iterator,
        );
        // Let index be O.[[ArrayIteratorNextIndex]].
        let index = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            iterator,
        );
        let mut var_max_length = rt::room!(TypedCodeAssemblerVariable_Number);
        TypedCodeAssemblerVariable_Number::ctor_TNode_Number(
            &raw mut var_max_length,
            CodeAssembler::NumberConstant(&raw mut (*this).base.base_CodeAssembler, kMaxSafeInteger),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_max_length = rt::guard(&raw mut var_max_length);
        // Dispatch based on the type of the {array}.
        let array_map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSReceiver(array));
        let array_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, array_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(array_type),
                JS_ARRAY_TYPE as i32,
            )),
            &raw mut if_array,
            goto_hint::kNone,
        );
        CodeStubAssembler::GotoIfNumberGreaterThanOrEqual(
            this as *mut CodeStubAssembler,
            index,
            TypedCodeAssemblerVariable_Number::value(&raw const var_max_length),
            &raw mut allocate_iterator_result,
        );
        // For performance we don't check against the detached instance type here, as
        // this is a very uncommon case. Instead it will be handled in if_oob.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayInstanceTypeMaybeFalseIfDetached(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(array_type),
            )),
            &raw mut if_typedarray,
            &raw mut if_other,
            branch_hint::kNone,
        );
        let mut if_detached_typed_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_detached_typed_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_detached_typed_array = rt::guard(&raw mut if_detached_typed_array);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_array);
        {
            TypedCodeAssemblerVariable_Number::op_assign(
                &raw mut var_max_length,
                CodeAssembler::NumberConstant(&raw mut (*this).base.base_CodeAssembler, kMaxUInt32 as f64),
            );
            // Check that the {index} is within range for the {array}. We handle all
            // kinds of JSArray's here, so we do the computation on Uint32.
            let index32 = CodeStubAssembler::ChangeNonNegativeNumberToUint32(this as *mut CodeStubAssembler, index);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(index32),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kMaxUInt32,
                    )),
                )),
                &raw mut allocate_iterator_result,
                goto_hint::kNone,
            );
            let length32 = CodeStubAssembler::ChangeNonNegativeNumberToUint32(
                this as *mut CodeStubAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSArray_JSArray(
                        &mut CodeAssembler::Cast_JSReceiver(
                            &raw mut (*this).base.base_CodeAssembler,
                            array,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(index32),
                    TNode_Word32T::new_Uint32T(length32),
                )),
                &raw mut set_done,
                goto_hint::kNone,
            );
            TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                iterator,
                CodeStubAssembler::ChangeUint32ToTagged(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        index32,
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                ),
            );
            TypedCodeAssemblerVariable_Boolean::op_assign(
                &raw mut var_done,
                TNode_Boolean::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            );
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_value, TNode_Object::new_Number(index));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_JSArrayIterator(iterator),
                        offset_of!(JSArrayIterator, kind_) as i32,
                    )),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        iteration_kind::kKeys,
                    )),
                )),
                &raw mut allocate_iterator_result,
                goto_hint::kNone,
            );
            let mut if_hole = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_hole,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_hole = rt::guard(&raw mut if_hole);
            let elements_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, array_map);
            let elements = CodeStubAssembler::LoadElements(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSObject_JSObject(
                    &mut CodeAssembler::Cast_JSReceiver(
                        &raw mut (*this).base.base_CodeAssembler,
                        array,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, &raw mut if_generic);
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_value,
                CodeStubAssembler::LoadFixedArrayBaseElementAsTagged(
                    this as *mut CodeStubAssembler,
                    elements,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_Word32T::new_Uint32T(index32),
                        )),
                    ),
                    elements_kind,
                    &raw mut if_generic,
                    &raw mut if_hole,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocate_entry_if_needed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_hole);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                    this as *mut CodeStubAssembler,
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPrototypeInitialArrayPrototype(
                    this as *mut CodeStubAssembler,
                    context,
                    array_map,
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_value,
                TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocate_entry_if_needed);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_other);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(array_type),
                JS_DETACHED_TYPED_ARRAY_TYPE as i32,
            )),
            &raw mut if_detached_typed_array,
            goto_hint::kNone,
        );
        // Check that the {index} is within the bounds of the {array}s "length".
        let length = CodeAssembler_CheckedNode_Object_1::to_TNode_Number_Number(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_TNode_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ToLength,
                TNode_Object::new_Context(context),
                CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    TNode_JSAny::new_JSReceiver(array),
                    Handle_Name::new_InternalizedString(FactoryBase_Factory::length_string(CodeAssembler::factory(
                        &raw const (*this).base.base_CodeAssembler,
                    )
                        as *mut FactoryBase_Factory)),
                ),
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::GotoIfNumberGreaterThanOrEqual(
            this as *mut CodeStubAssembler,
            index,
            length,
            &raw mut set_done,
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            iterator,
            CodeStubAssembler::NumberInc(this as *mut CodeStubAssembler, index),
        );
        TypedCodeAssemblerVariable_Boolean::op_assign(
            &raw mut var_done,
            TNode_Boolean::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_value, TNode_Object::new_Number(index));
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSArrayIterator(iterator),
                    offset_of!(JSArrayIterator, kind_) as i32,
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    iteration_kind::kKeys,
                )),
            )),
            &raw mut allocate_iterator_result,
            &raw mut if_generic,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut set_done);
        // Change the [[ArrayIteratorNextIndex]] such that the {iterator} will
        // never produce values anymore, because it will always fail the bounds
        // check. Note that this is different from what the specification does,
        // which is changing the [[IteratedObject]] to undefined, because leaving
        // [[IteratedObject]] alone helps TurboFan to generate better code with
        // the inlining in JSCallReducer::ReduceArrayIteratorPrototypeNext().
        //
        // The terminal value we chose here depends on the type of the {array},
        // for JSArray's we use kMaxUInt32 so that TurboFan can always use
        // Word32 representation for fast-path indices (and this is safe since
        // the "length" of JSArray's is limited to Unsigned32 range).
        // And TypedArray does have JSArrayBuffer::kMaxSafeInteger also. For other
        // JSReceiver's we have to use kMaxSafeInteger, since the "length" can
        // be any arbitrary value in the safe integer range.
        TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            iterator,
            TypedCodeAssemblerVariable_Number::value(&raw const var_max_length),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocate_iterator_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_generic);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_value,
            TNode_Object::new_JSAny(CodeStubAssembler::GetProperty_TNode_Object(
                this as *mut CodeStubAssembler,
                context,
                TNode_JSAny::new_JSReceiver(array),
                TNode_Object::new_Number(index),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocate_entry_if_needed);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_typedarray);
        // Overflowing uintptr range also means end of iteration.
        let index_uintptr = TorqueGeneratedExportedMacrosAssembler::ChangeSafeIntegerNumberToUintPtr(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            index,
            &raw mut allocate_iterator_result,
        );
        // If we go outside of the {length}, we don't need to update the
        // [[ArrayIteratorNextIndex]] anymore, since a JSTypedArray's
        // length cannot change anymore, so this {iterator} will never
        // produce values again anyways.
        let length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSTypedArray_JSTypedArray(
                &mut CodeAssembler::Cast_JSReceiver(
                    &raw mut (*this).base.base_CodeAssembler,
                    array,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            typed_array_access_mode::kRead,
            &raw mut if_detached_typed_array,
            optional_TNode_Int32T::new(nullopt),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index_uintptr),
                TNode_WordT::new_UintPtrT(length),
            )),
            &raw mut set_done,
            goto_hint::kNone,
        );
        // TODO(v8:4153): Consider storing next index as uintptr. Update this and
        // the relevant TurboFan code.
        TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            iterator,
            CodeStubAssembler::ChangeUintPtrToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::UintPtrAdd(
                    &raw mut (*this).base.base_CodeAssembler,
                    index_uintptr,
                    CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                ),
            ),
        );
        TypedCodeAssemblerVariable_Boolean::op_assign(
            &raw mut var_done,
            TNode_Boolean::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_value, TNode_Object::new_Number(index));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSArrayIterator(iterator),
                    offset_of!(JSArrayIterator, kind_) as i32,
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    iteration_kind::kKeys,
                )),
            )),
            &raw mut allocate_iterator_result,
            goto_hint::kNone,
        );
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, array_map);
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSTypedArray_JSTypedArray(
                &mut CodeAssembler::Cast_JSReceiver(
                    &raw mut (*this).base.base_CodeAssembler,
                    array,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_value,
            TNode_Object::new_Numeric(CodeStubAssembler::LoadFixedTypedArrayElementAsTagged_TNode_Int32T(
                this as *mut CodeStubAssembler,
                data_ptr,
                index_uintptr,
                elements_kind,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocate_entry_if_needed);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_detached_typed_array);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kTypedArrayValidateErrorOperation,
            method_name,
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut allocate_entry_if_needed);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSArrayIterator(iterator),
                    offset_of!(JSArrayIterator, kind_) as i32,
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    iteration_kind::kValues,
                )),
            )),
            &raw mut allocate_iterator_result,
            goto_hint::kNone,
        );
        let result = CodeStubAssembler::AllocateJSIteratorResultForEntry(
            this as *mut CodeStubAssembler,
            context,
            TNode_Object::new_Number(index),
            TypedCodeAssemblerVariable_Object::value(&raw const var_value),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut allocate_iterator_result);
        let result = CodeStubAssembler::AllocateJSIteratorResult(
            this as *mut CodeStubAssembler,
            context,
            TypedCodeAssemblerVariable_Object::value(&raw const var_value),
            TypedCodeAssemblerVariable_Boolean::value(&raw const var_done),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ArrayIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ArrayIteratorPrototypeNextAssembler);
        ArrayIteratorPrototypeNextAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1455,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ArrayIteratorPrototypeNext);
        ArrayIteratorPrototypeNextAssembler::GenerateArrayIteratorPrototypeNextImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConstructorAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConstructorAssembler) { ArrayConstructorAssembler::dtor(this) }
}

impl ArrayConstructorAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayConstructorImpl(this: *mut Self) {
        // This is a trampoline to ArrayConstructorImpl which just adds
        // allocation_site parameter value and sets new_target if necessary.
        let context = Self::Parameter_Context(
            this,
            JSTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5648.p() }),
        );
        let function = Self::Parameter_JSFunction(
            this,
            JSTrampolineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ab40.p() }),
        );
        let mut new_target = Self::Parameter_Object(
            this,
            JSTrampolineDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe17a.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, JSTrampolineDescriptor::kActualArgumentsCount);
        // If new_target is undefined, then this is the 'Call' case, so set new_target
        // to function.
        new_target = CodeStubAssembler::SelectConstant_Object(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97ba5.p() }),
            ),
            TNode_Object::new_JSFunction(function),
            new_target,
        );
        // Run the native code for the Array function called as a normal function.
        let no_gc_site =
            TNode_Oddball::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler));
        CodeAssembler::TailCallBuiltin_TNode_JSFunction_629d(
            this as *mut CodeAssembler,
            builtin::ArrayConstructorImpl,
            TNode_Object::new_Context(context),
            function,
            new_target,
            argc,
            no_gc_site,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(this as *mut CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayConstructor(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayConstructorAssembler);
        ArrayConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayConstructor".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1656,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ArrayConstructor);
        ArrayConstructorAssembler::GenerateArrayConstructorImpl(assembler);
    }
}

impl ArrayBuiltinsAssembler {
    pub unsafe fn TailCallArrayConstructorStub(
        this: *mut Self,
        callable: *const Callable,
        context: TNode_Context,
        target: TNode_JSFunction,
        allocation_site_or_undefined: TNode_HeapObject,
        argc: TNode_Int32T,
    ) {
        let code = CodeAssembler::HeapConstantNoHole_Code(this as *mut CodeAssembler, (*callable).code());
        // We are going to call here ArrayNoArgumentsConstructor or
        // ArraySingleArgumentsConstructor which in addition to the register arguments
        // also expect some number of arguments on the expression stack.
        // Since
        // 1) incoming JS arguments are still on the stack,
        // 2) the ArrayNoArgumentsConstructor, ArraySingleArgumentsConstructor and
        //    ArrayNArgumentsConstructor are defined so that the register arguments
        //    are passed on the same registers,
        // in order to be able to generate a tail call to those builtins we do the
        // following trick here: we tail call to the constructor builtin using
        // ArrayNArgumentsConstructorDescriptor, so the tail call instruction
        // pops the current frame but leaves all the incoming JS arguments on the
        // expression stack so that the target builtin can still find them where it
        // expects.
        CodeAssembler::TailCallStub_TNode_JSFunction_f2ce(
            this as *mut CodeAssembler,
            &ArrayNArgumentsConstructorDescriptor::new().base.base,
            code,
            TNode_Object::new_Context(context),
            target,
            allocation_site_or_undefined,
            argc,
        );
    }

    pub unsafe fn CreateArrayDispatchNoArgument(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSFunction,
        argc: TNode_Int32T,
        mode: AllocationSiteOverrideMode,
        mut allocation_site: optional_TNode_AllocationSite,
    ) {
        if mode as i32 == DISABLE_ALLOCATION_SITES as i32 {
            let callable = CodeFactory::ArrayNoArgumentConstructor(
                CodeAssembler::isolate(this as *const CodeAssembler),
                GetInitialFastElementsKind(),
                mode,
            );
            Self::TailCallArrayConstructorStub(
                this,
                &raw const callable,
                context,
                target,
                TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
                argc,
            );
        } else {
            let elements_kind = CodeStubAssembler::LoadElementsKind_TNode_AllocationSite(
                this as *mut CodeStubAssembler,
                *optional_TNode_AllocationSite::op_deref(&raw mut allocation_site),
            );
            // TODO(ishell): Compute the builtin index dynamically instead of
            // iterating over all expected elements kinds.
            let last_index = GetSequenceIndexFromFastElementsKind(TERMINAL_FAST_ELEMENTS_KIND);
            let mut i: i32 = 0;
            while i <= last_index {
                {
                    let mut next = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut next,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _next = rt::guard(&raw mut next);
                    let kind = GetFastElementsKindFromSequenceIndex(i);
                    CodeAssembler::GotoIfNot(
                        this as *mut CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                            this as *mut CodeAssembler,
                            TNode_Word32T::new_Int32T(elements_kind),
                            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                                this as *mut CodeAssembler,
                                kind as i32,
                            )),
                        )),
                        &raw mut next,
                        goto_hint::kNone,
                    );
                    let callable = CodeFactory::ArrayNoArgumentConstructor(
                        CodeAssembler::isolate(this as *const CodeAssembler),
                        kind,
                        mode,
                    );
                    Self::TailCallArrayConstructorStub(
                        this,
                        &raw const callable,
                        context,
                        target,
                        TNode_HeapObject::new_AllocationSite(*optional_TNode_AllocationSite::op_deref(
                            &raw mut allocation_site,
                        )),
                        argc,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
                }
                i = i.wrapping_add(1);
            }
            // If we reached this point there is a problem.
            CodeStubAssembler::Abort(
                this as *mut CodeStubAssembler,
                abort_reason::kUnexpectedElementsKindInArrayConstructor,
            );
        }
    }

    pub unsafe fn CreateArrayDispatchSingleArgument(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSFunction,
        argc: TNode_Int32T,
        mode: AllocationSiteOverrideMode,
        mut allocation_site: optional_TNode_AllocationSite,
    ) {
        if mode as i32 == DISABLE_ALLOCATION_SITES as i32 {
            let initial = GetInitialFastElementsKind();
            let holey_initial = GetHoleyElementsKind(initial);
            let callable = CodeFactory::ArraySingleArgumentConstructor(
                CodeAssembler::isolate(this as *const CodeAssembler),
                holey_initial,
                mode,
            );
            Self::TailCallArrayConstructorStub(
                this,
                &raw const callable,
                context,
                target,
                TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
                argc,
            );
        } else {
            let transition_info = CodeStubAssembler::LoadTransitionInfo(
                this as *mut CodeStubAssembler,
                *optional_TNode_AllocationSite::op_deref(&raw mut allocation_site),
            );
            // Least significant bit in fast array elements kind means holeyness.
            let mut normal_sequence = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut normal_sequence,
                this as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _normal_sequence = rt::guard(&raw mut normal_sequence);
            let mut var_elements_kind = rt::room!(TypedCodeAssemblerVariable_Int32T);
            TypedCodeAssemblerVariable_Int32T::ctor_TNode_Int32T(
                &raw mut var_elements_kind,
                CodeAssembler::Signed_TNode_Word32T(
                    this as *mut CodeAssembler,
                    TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32_BitField_ElementsKind_0_6(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::SmiToInt32(
                            this as *mut CodeStubAssembler,
                            transition_info,
                        )),
                    )),
                ),
                this as *mut CodeAssembler,
            );
            let _var_elements_kind = rt::guard(&raw mut var_elements_kind);
            // Is the low bit set? If so, we are holey and that is good.
            let fast_elements_kind_holey_mask = BitField_ElementsKind_0_6::encode(1) as i32;
            CodeAssembler::GotoIf(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetSmi(
                    this as *mut CodeStubAssembler,
                    transition_info,
                    fast_elements_kind_holey_mask,
                )),
                &raw mut normal_sequence,
                goto_hint::kNone,
            );
            // Make elements kind holey and update elements kind in the type info.
            TypedCodeAssemblerVariable_Int32T::op_assign(
                &raw mut var_elements_kind,
                CodeAssembler::Word32Or_TNode_Int32T(
                    this as *mut CodeAssembler,
                    TypedCodeAssemblerVariable_Int32T::value(&raw const var_elements_kind),
                    CodeAssembler::Int32Constant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_AllocationSite(*optional_TNode_AllocationSite::op_deref(
                    &raw mut allocation_site,
                )),
                offset_of!(AllocationSite, transition_info_or_boilerplate_) as i32,
                CodeStubAssembler::SmiOr(
                    this as *mut CodeStubAssembler,
                    transition_info,
                    CodeAssembler::SmiConstant(this as *mut CodeAssembler, fast_elements_kind_holey_mask),
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut normal_sequence);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut normal_sequence);
            // TODO(ishell): Compute the builtin index dynamically instead of
            // iterating over all expected elements kinds.
            // TODO(ishell): Given that the code above ensures that the elements kind
            // is holey we can skip checking with non-holey elements kinds.
            let last_index = GetSequenceIndexFromFastElementsKind(TERMINAL_FAST_ELEMENTS_KIND);
            let mut i: i32 = 0;
            while i <= last_index {
                {
                    let mut next = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut next,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _next = rt::guard(&raw mut next);
                    let kind = GetFastElementsKindFromSequenceIndex(i);
                    CodeAssembler::GotoIfNot(
                        this as *mut CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                            this as *mut CodeAssembler,
                            TNode_Word32T::new_Int32T(TypedCodeAssemblerVariable_Int32T::value(
                                &raw const var_elements_kind,
                            )),
                            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                                this as *mut CodeAssembler,
                                kind as i32,
                            )),
                        )),
                        &raw mut next,
                        goto_hint::kNone,
                    );
                    let callable = CodeFactory::ArraySingleArgumentConstructor(
                        CodeAssembler::isolate(this as *const CodeAssembler),
                        kind,
                        mode,
                    );
                    Self::TailCallArrayConstructorStub(
                        this,
                        &raw const callable,
                        context,
                        target,
                        TNode_HeapObject::new_AllocationSite(*optional_TNode_AllocationSite::op_deref(
                            &raw mut allocation_site,
                        )),
                        argc,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
                }
                i = i.wrapping_add(1);
            }
            // If we reached this point there is a problem.
            CodeStubAssembler::Abort(
                this as *mut CodeStubAssembler,
                abort_reason::kUnexpectedElementsKindInArrayConstructor,
            );
        }
    }

    pub unsafe fn GenerateDispatchToArrayStub(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSFunction,
        argc: TNode_Int32T,
        mode: AllocationSiteOverrideMode,
        allocation_site: optional_TNode_AllocationSite,
    ) {
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, this as *mut CodeStubAssembler, argc);
        let mut check_one_case = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut check_one_case, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _check_one_case = rt::guard(&raw mut check_one_case);
        let mut fallthrough = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut fallthrough, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fallthrough = rt::guard(&raw mut fallthrough);
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubArguments::GetLengthWithoutReceiver(&raw const args)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut check_one_case,
            goto_hint::kNone,
        );
        Self::CreateArrayDispatchNoArgument(this, context, target, argc, mode, allocation_site);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_one_case);
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubArguments::GetLengthWithoutReceiver(&raw const args)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1)),
            )),
            &raw mut fallthrough,
            goto_hint::kNone,
        );
        Self::CreateArrayDispatchSingleArgument(this, context, target, argc, mode, allocation_site);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fallthrough);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConstructorImplAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayConstructorImplAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConstructorImplAssembler) { ArrayConstructorImplAssembler::dtor(this) }
}

impl ArrayConstructorImplAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayConstructorImplImpl(this: *mut Self) {
        let target = Self::Parameter_JSFunction(
            this,
            ArrayConstructorDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_887b8.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            ArrayConstructorDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d101a.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, ArrayConstructorDescriptor::kActualArgumentsCount);
        let maybe_allocation_site = Self::Parameter_HeapObject(
            this,
            ArrayConstructorDescriptor::kAllocationSite,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44062.p() }),
        );
        // "Enter" the context of the Array function.
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSFunction(target),
                offset_of!(JSFunction, context_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _runtime = rt::guard(&raw mut runtime);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_JSFunction(target),
                TNode_0ae0::new_Object(new_target),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca323.p() }),
            )),
            &raw mut runtime,
            goto_hint::kNone,
        );
        let mut no_info = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut no_info, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_info = rt::guard(&raw mut no_info);
        // If the feedback vector is the undefined value call an array constructor
        // that doesn't use AllocationSites.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(maybe_allocation_site),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05b81.p() }),
            )),
            &raw mut no_info,
            goto_hint::kNone,
        );
        ArrayBuiltinsAssembler::GenerateDispatchToArrayStub(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            argc,
            DONT_OVERRIDE,
            optional_TNode_AllocationSite::new_CheckedNode_HeapObject_1_0(&mut CodeAssembler::Cast_HeapObject(
                this as *mut CodeAssembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut runtime);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_info);
        ArrayBuiltinsAssembler::GenerateDispatchToArrayStub(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            argc,
            DISABLE_ALLOCATION_SITES,
            optional_TNode_AllocationSite::new(nullopt),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut runtime);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        ArrayBuiltinsAssembler::GenerateArrayNArgumentsConstructor(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            new_target,
            argc,
            maybe_allocation_site,
        );
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: ArrayConstructorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_HeapObject {
        CodeAssembler::Parameter_HeapObject(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: ArrayConstructorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ArrayConstructorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(this as *mut CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: ArrayConstructorDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(this as *mut CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayConstructorImpl(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayConstructorImplAssembler);
        ArrayConstructorImplAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayConstructorImpl".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1826,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ArrayConstructorImpl);
        ArrayConstructorImplAssembler::GenerateArrayConstructorImplImpl(assembler);
    }
}

impl ArrayBuiltinsAssembler {
    pub unsafe fn GenerateConstructor(
        this: *mut Self,
        context: TNode_Context,
        array_function: TNode_JSAnyNotSmi,
        array_map: TNode_Map,
        array_size: TNode_Object,
        allocation_site: TNode_HeapObject,
        elements_kind: ElementsKind,
        mode: AllocationSiteMode,
    ) {
        let mut ok = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(&raw mut ok);
        let mut smi_size = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut smi_size, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _smi_size = rt::guard(&raw mut smi_size);
        let mut small_smi_size = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut small_smi_size, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _small_smi_size = rt::guard(&raw mut small_smi_size);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut call_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(&raw mut call_runtime);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(array_size),
            )),
            &raw mut smi_size,
            &raw mut call_runtime,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut smi_size);
        let array_size_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            array_size,
            rt::EMPTY.as_ptr(),
        ));
        if CodeStubAssembler::IsFastPackedElementsKind(this as *mut CodeStubAssembler, elements_kind) {
            let mut abort = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut abort, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _abort = rt::guard(&raw mut abort);
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    array_size_smi,
                    CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0),
                )),
                &raw mut small_smi_size,
                &raw mut abort,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut abort);
            let reason = CodeAssembler::SmiConstant_AbortReason(
                this as *mut CodeAssembler,
                abort_reason::kAllocatingNonEmptyPackedArray,
            );
            CodeAssembler::TailCallRuntime_TNode_Smi(
                this as *mut CodeAssembler,
                Runtime::kAbort,
                TNode_Object::new_Context(context),
                reason,
            );
        } else {
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiAboveOrEqual(
                    this as *mut CodeStubAssembler,
                    array_size_smi,
                    CodeAssembler::SmiConstant(this as *mut CodeAssembler, JSArray::kInitialMaxFastElementArray),
                )),
                &raw mut call_runtime,
                &raw mut small_smi_size,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut small_smi_size);
        let array: TNode_JSArray = {
            let mut t_1 = rt::room!(CodeAssembler_CheckedNode_HeapObject_1);
            CodeStubAssembler::AllocateJSArray_optional_TNode_AllocationSite(
                this as *mut CodeStubAssembler,
                elements_kind,
                array_map,
                array_size_smi,
                array_size_smi,
                if mode as i32 == DONT_TRACK_ALLOCATION_SITE as i32 {
                    optional_TNode_AllocationSite::new(nullopt)
                } else {
                    t_1 =
                        CodeAssembler::Cast_HeapObject(this as *mut CodeAssembler, allocation_site, rt::EMPTY.as_ptr());
                    optional_TNode_AllocationSite::new_CheckedNode_HeapObject_1_0(&raw mut t_1)
                },
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            )
        };
        CodeAssembler::Return_TNode_Object(this as *mut CodeAssembler, TNode_Object::new_JSArray(array));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        CodeStubAssembler::TailCallRuntimeNewArray(
            this as *mut CodeStubAssembler,
            context,
            TNode_JSAny::new_JSAnyNotSmi(array_function),
            array_size,
            TNode_Object::new_JSAnyNotSmi(array_function),
            TNode_Object::new_HeapObject(allocation_site),
        );
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor(
        this: *mut Self,
        kind: ElementsKind,
        mode: AllocationSiteOverrideMode,
    ) {
        let native_context = CodeStubAssembler::LoadObjectField_NativeContext(
            this as *mut CodeStubAssembler,
            CodeAssembler::Parameter_HeapObject(
                this as *mut CodeAssembler,
                ArrayNoArgumentConstructorDescriptor::kFunction,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4d8a.p() }),
            ),
            offset_of!(JSFunction, context_) as i32,
        );
        let track_allocation_site: bool =
            AllocationSite::ShouldTrack(kind) && mode as i32 != DISABLE_ALLOCATION_SITES as i32;
        let allocation_site: optional_TNode_AllocationSite = if track_allocation_site {
            optional_TNode_AllocationSite::new_TNode_AllocationSite_0(CodeAssembler::Parameter_AllocationSite(
                this as *mut CodeAssembler,
                ArrayNoArgumentConstructorDescriptor::kAllocationSite,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4c073.p() }),
            ))
        } else {
            optional_TNode_AllocationSite::new(nullopt)
        };
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(this as *mut CodeStubAssembler, kind, native_context);
        let array = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__909cd(
            this as *mut CodeStubAssembler,
            kind,
            array_map,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, JSArray::kPreallocatedArrayElements as isize),
            CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0),
            allocation_site,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeAssembler::Return_TNode_Object(this as *mut CodeAssembler, TNode_Object::new_JSArray(array));
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor(
        this: *mut Self,
        kind: ElementsKind,
        mode: AllocationSiteOverrideMode,
    ) {
        let context = CodeAssembler::Parameter_Context(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d01bb.p() }),
        );
        let function = CodeAssembler::Parameter_JSAnyNotSmi(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2690.p() }),
        );
        let native_context =
            CodeAssembler_CheckedNode_Object_1::to_TNode_NativeContext_NativeContext(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSAnyNotSmi(function),
                    offset_of!(JSFunction, context_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(this as *mut CodeStubAssembler, kind, native_context);
        let mut allocation_site_mode: AllocationSiteMode = DONT_TRACK_ALLOCATION_SITE;
        if mode as i32 == DONT_OVERRIDE as i32 {
            allocation_site_mode =
                if AllocationSite::ShouldTrack(kind) { TRACK_ALLOCATION_SITE } else { DONT_TRACK_ALLOCATION_SITE };
        }
        let array_size = CodeAssembler::Parameter_Object(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptor::kArraySizeSmiParameter,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3c3f4.p() }),
        );
        // allocation_site can be Undefined or an AllocationSite
        let allocation_site = CodeAssembler::Parameter_HeapObject(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptor::kAllocationSite,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5aab6.p() }),
        );
        Self::GenerateConstructor(
            this,
            context,
            function,
            array_map,
            array_size,
            allocation_site,
            kind,
            allocation_site_mode,
        );
    }

    pub unsafe fn GenerateArrayNArgumentsConstructor(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSFunction,
        new_target: TNode_Object,
        mut argc: TNode_Int32T,
        maybe_allocation_site: TNode_HeapObject,
    ) {
        // Replace incoming JS receiver argument with the target.
        // TODO(ishell): Avoid replacing the target on the stack and just add it
        // as another additional parameter for Runtime::kNewArray.
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, this as *mut CodeStubAssembler, argc);
        CodeStubArguments::SetReceiver(&raw const args, TNode_JSAny::new_JSFunction(target));
        // Adjust arguments count for the runtime call:
        // +2 for new_target and maybe_allocation_site.
        argc = CodeAssembler::Int32Add(
            this as *mut CodeAssembler,
            CodeStubAssembler::TruncateIntPtrToInt32(
                this as *mut CodeStubAssembler,
                CodeStubArguments::GetLengthWithReceiver(&raw const args),
            ),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, 2),
        );
        CodeAssembler::TailCallRuntime_TNode_Object_TNode_HeapObject(
            this as *mut CodeAssembler,
            Runtime::kNewArray,
            argc,
            TNode_Object::new_Context(context),
            new_target,
            maybe_allocation_site,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNArgumentsConstructorAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNArgumentsConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNArgumentsConstructorAssembler) {
        ArrayNArgumentsConstructorAssembler::dtor(this)
    }
}

impl ArrayNArgumentsConstructorAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNArgumentsConstructorImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ArrayNArgumentsConstructorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a9aa.p() }),
        );
        let target = Self::Parameter_JSFunction(
            this,
            ArrayNArgumentsConstructorDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_59944.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, ArrayNArgumentsConstructorDescriptor::kActualArgumentsCount);
        let maybe_allocation_site = Self::Parameter_HeapObject(
            this,
            ArrayNArgumentsConstructorDescriptor::kAllocationSite,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fef24.p() }),
        );
        ArrayBuiltinsAssembler::GenerateArrayNArgumentsConstructor(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            TNode_Object::new_JSFunction(target),
            argc,
            maybe_allocation_site,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ArrayNArgumentsConstructorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: ArrayNArgumentsConstructorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_HeapObject {
        CodeAssembler::Parameter_HeapObject(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: ArrayNArgumentsConstructorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(this as *mut CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: ArrayNArgumentsConstructorDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(this as *mut CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNArgumentsConstructor(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNArgumentsConstructorAssembler);
        ArrayNArgumentsConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNArgumentsConstructor".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1973,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ArrayNArgumentsConstructor);
        ArrayNArgumentsConstructorAssembler::GenerateArrayNArgumentsConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler) {
        ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_PackedSmi_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_SMI_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_PackedSmi_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler);
        ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_PackedSmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1993,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedSmi_DontOverride,
        );
        ArrayNoArgumentConstructor_PackedSmi_DontOverrideAssembler::GenerateArrayNoArgumentConstructor_PackedSmi_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler) {
        ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_HoleySmi_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_SMI_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_HoleySmi_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler);
        ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_HoleySmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1995,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleySmi_DontOverride,
        );
        ArrayNoArgumentConstructor_HoleySmi_DontOverrideAssembler::GenerateArrayNoArgumentConstructor_HoleySmi_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_Packed_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_Packed_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_Packed_DontOverrideAssembler) {
        ArrayNoArgumentConstructor_Packed_DontOverrideAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_Packed_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_Packed_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_Packed_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_Packed_DontOverrideAssembler);
        ArrayNoArgumentConstructor_Packed_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_Packed_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1997,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_Packed_DontOverride,
        );
        ArrayNoArgumentConstructor_Packed_DontOverrideAssembler::GenerateArrayNoArgumentConstructor_Packed_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler) {
        ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_PackedDouble_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_DOUBLE_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_PackedDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler);
        ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_PackedDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1999,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedDouble_DontOverride,
        );
        ArrayNoArgumentConstructor_PackedDouble_DontOverrideAssembler::GenerateArrayNoArgumentConstructor_PackedDouble_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler) {
        ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_HoleyDouble_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_DOUBLE_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_HoleyDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler);
        ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_HoleyDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2001,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleyDouble_DontOverride,
        );
        ArrayNoArgumentConstructor_HoleyDouble_DontOverrideAssembler::GenerateArrayNoArgumentConstructor_HoleyDouble_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_SMI_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler);
        ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2003,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites,
        );
        ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler::GenerateArrayNoArgumentConstructor_PackedSmi_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_SMI_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler);
        ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2005,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites,
        );
        ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler::GenerateArrayNoArgumentConstructor_HoleySmi_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_Packed_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_Packed_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler);
        ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_Packed_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2007,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_Packed_DisableAllocationSites,
        );
        ArrayNoArgumentConstructor_Packed_DisableAllocationSitesAssembler::GenerateArrayNoArgumentConstructor_Packed_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_Holey_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_Holey_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler);
        ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_Holey_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2009,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_Holey_DisableAllocationSites,
        );
        ArrayNoArgumentConstructor_Holey_DisableAllocationSitesAssembler::GenerateArrayNoArgumentConstructor_Holey_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_DOUBLE_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler);
        ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2011,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites,
        );
        ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler::GenerateArrayNoArgumentConstructor_PackedDouble_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArrayNoArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_DOUBLE_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler);
        ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2013,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites,
        );
        ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler::GenerateArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler) {
        ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_PackedSmi_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_SMI_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_PackedSmi_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler);
        ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_PackedSmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2017,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedSmi_DontOverride,
        );
        ArraySingleArgumentConstructor_PackedSmi_DontOverrideAssembler::GenerateArraySingleArgumentConstructor_PackedSmi_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler) {
        ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_HoleySmi_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_SMI_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_HoleySmi_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler);
        ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_HoleySmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2019,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleySmi_DontOverride,
        );
        ArraySingleArgumentConstructor_HoleySmi_DontOverrideAssembler::GenerateArraySingleArgumentConstructor_HoleySmi_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_Packed_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_Packed_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_Packed_DontOverrideAssembler) {
        ArraySingleArgumentConstructor_Packed_DontOverrideAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_Packed_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_Packed_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_Packed_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_Packed_DontOverrideAssembler);
        ArraySingleArgumentConstructor_Packed_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_Packed_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2021,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_Packed_DontOverride,
        );
        ArraySingleArgumentConstructor_Packed_DontOverrideAssembler::GenerateArraySingleArgumentConstructor_Packed_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler) {
        ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_PackedDouble_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_DOUBLE_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_PackedDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler);
        ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_PackedDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2023,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedDouble_DontOverride,
        );
        ArraySingleArgumentConstructor_PackedDouble_DontOverrideAssembler::GenerateArraySingleArgumentConstructor_PackedDouble_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler) {
        ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_HoleyDouble_DontOverrideImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_DOUBLE_ELEMENTS,
            DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_HoleyDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler);
        ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_HoleyDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2025,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleyDouble_DontOverride,
        );
        ArraySingleArgumentConstructor_HoleyDouble_DontOverrideAssembler::GenerateArraySingleArgumentConstructor_HoleyDouble_DontOverrideImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_SMI_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler);
        ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2027,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites,
        );
        ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesAssembler::GenerateArraySingleArgumentConstructor_PackedSmi_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_SMI_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler);
        ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2029,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites,
        );
        ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesAssembler::GenerateArraySingleArgumentConstructor_HoleySmi_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_Packed_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_Packed_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler);
        ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_Packed_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2031,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_Packed_DisableAllocationSites,
        );
        ArraySingleArgumentConstructor_Packed_DisableAllocationSitesAssembler::GenerateArraySingleArgumentConstructor_Packed_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_Holey_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_Holey_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler);
        ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_Holey_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2033,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_Holey_DisableAllocationSites,
        );
        ArraySingleArgumentConstructor_Holey_DisableAllocationSitesAssembler::GenerateArraySingleArgumentConstructor_Holey_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            PACKED_DOUBLE_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler);
        ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2035,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites,
        );
        ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesAssembler::GenerateArraySingleArgumentConstructor_PackedDouble_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

impl rt::Destroy for ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler::dtor(this)
    }
}

impl ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::ctor(this as *mut ArrayBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesImpl(this: *mut Self) {
        ArrayBuiltinsAssembler::GenerateArraySingleArgumentConstructor(
            this as *mut ArrayBuiltinsAssembler,
            HOLEY_DOUBLE_ELEMENTS,
            DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuiltinsAssembler::dtor(this as *mut ArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::large!(assembler, ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler);
        ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2037,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites,
        );
        ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesAssembler::GenerateArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSitesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlowBoilerplateCloneAssembler {
    pub base: CodeStubAssembler,
}

impl SlowBoilerplateCloneAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    // If `item` is an object or an array, deep-clone it and jump to `cloned`.
    #[inline]
    pub unsafe fn CloneIfObjectOrArray(
        this: *mut Self,
        item: TNode_Object,
        clone: *mut TypedCodeAssemblerVariable_Object,
        current_allocation_site: *mut TypedCodeAssemblerVariable_Object,
        context: TNode_Context,
        cloned: *mut CodeAssemblerLabel,
        not_cloned: *mut CodeAssemblerLabel,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let mut is_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut is_object,
            &raw mut (*this).base.base_CodeAssembler,
            current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_object = rt::guard(&raw mut is_object);
        let mut is_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut is_array,
            &raw mut (*this).base.base_CodeAssembler,
            current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_array = rt::guard(&raw mut is_array);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(item),
            )),
            not_cloned,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSArray(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    item,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut is_array,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSObject(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    item,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut is_object,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, not_cloned);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_array);
        // Consume the next AllocationSite. All objects inside this array, as well
        // as all sibling objects (until a new array is encountered) will use this
        // AllocationSite. E.g., in [1, 2, {a: 3}, [4, 5], {b: 6}], the object {a:
        // 3} uses the topmost AllocationSite, and the object {b: 6} uses the
        // AllocationSite of [4, 5].
        TypedCodeAssemblerVariable_Object::op_assign(
            current_allocation_site,
            CodeStubAssembler::LoadNestedAllocationSite(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_AllocationSite_AllocationSite(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Object::value(current_allocation_site),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            ),
        );
        let clone_and_next_allocation_site = CodeAssembler::CallBuiltin_ad6c(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CreateArrayFromSlowBoilerplateHelper,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(current_allocation_site),
            item,
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            clone,
            CodeAssembler::Projection_0_Object_Object(
                &raw mut (*this).base.base_CodeAssembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Object::value(clone),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd0f6.p() }),
            )),
            bailout,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            current_allocation_site,
            CodeAssembler::Projection_1_Object_Object(
                &raw mut (*this).base.base_CodeAssembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, cloned);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_object);
        let clone_and_next_allocation_site = CodeAssembler::CallBuiltin_ad6c(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::CreateObjectFromSlowBoilerplateHelper,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(current_allocation_site),
            item,
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            clone,
            CodeAssembler::Projection_0_Object_Object(
                &raw mut (*this).base.base_CodeAssembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Object::value(clone),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aaeb0.p() }),
            )),
            bailout,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            current_allocation_site,
            CodeAssembler::Projection_1_Object_Object(
                &raw mut (*this).base.base_CodeAssembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, cloned);
    }

    #[inline]
    pub unsafe fn CloneElementsOfFixedArray(
        this: *mut Self,
        mut elements: TNode_FixedArrayBase,
        length: TNode_Uint32T,
        elements_kind: TNode_Int32T,
        current_allocation_site: *mut TypedCodeAssemblerVariable_Object,
        mut context: TNode_Context,
        done: *mut CodeAssemblerLabel,
        mut bailout: *mut CodeAssemblerLabel,
    ) {
        let loop_body = SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda {
            this_: this,
            current_allocation_site,
            elements: &raw mut elements,
            context: &raw mut context,
            bailout: &raw mut bailout,
        };
        let loop_vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[current_allocation_site as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                this as *mut CodeStubAssembler,
                &raw const loop_vars,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                CodeAssembler::Signed(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(length),
                    )),
                ),
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_d4f7c(t_1.p(), loop_body);
                    t_1.live()
                },
                1,
                CodeStubAssembler::kLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda {
    pub this_: *mut SlowBoilerplateCloneAssembler,
    pub current_allocation_site: *mut TypedCodeAssemblerVariable_Object,
    pub elements: *mut TNode_FixedArrayBase,
    pub context: *mut TNode_Context,
    pub bailout: *mut *mut CodeAssemblerLabel,
}

impl SlowBoilerplateCloneAssembler_CloneElementsOfFixedArray_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let mut clone = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut clone, &raw mut (*(*this).this_).base.base_CodeAssembler);
        let _clone = rt::guard(&raw mut clone);
        let mut cloned = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut cloned,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            &raw mut clone as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _cloned = rt::guard(&raw mut cloned);
        let mut done_with_element = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done_with_element,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*this).current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_with_element = rt::guard(&raw mut done_with_element);
        let element = CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    *(*this).elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            index,
            0,
            check_bounds::kAlways,
        );
        SlowBoilerplateCloneAssembler::CloneIfObjectOrArray(
            (*this).this_,
            element,
            &raw mut clone,
            (*this).current_allocation_site,
            *(*this).context,
            &raw mut cloned,
            &raw mut done_with_element,
            *(*this).bailout,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut cloned);
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    *(*this).elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            index,
            TypedCodeAssemblerVariable_Object::value(&raw const clone),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, &raw mut done_with_element);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut done_with_element);
    }
}

impl Generate {
    pub unsafe fn CreateArrayFromSlowBoilerplate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateArrayFromSlowBoilerplateAssembler);
        CreateArrayFromSlowBoilerplateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateArrayFromSlowBoilerplate".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2132,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CreateArrayFromSlowBoilerplate);
        CreateArrayFromSlowBoilerplateAssembler::GenerateCreateArrayFromSlowBoilerplateImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromSlowBoilerplateAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

impl rt::Destroy for CreateArrayFromSlowBoilerplateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromSlowBoilerplateAssembler) {
        CreateArrayFromSlowBoilerplateAssembler::dtor(this)
    }
}

impl CreateArrayFromSlowBoilerplateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::ctor(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    pub unsafe fn GenerateCreateArrayFromSlowBoilerplateImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CreateArrayFromSlowBoilerplateDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e3cc5.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CreateArrayFromSlowBoilerplateDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2158.p() }),
        );
        let slot = Self::Parameter_TaggedIndex(
            this,
            CreateArrayFromSlowBoilerplateDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_82cab.p() }),
        );
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let maybe_allocation_site =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    &raw mut (*this).base.base,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::HasBoilerplate(
                &raw mut (*this).base.base,
                maybe_allocation_site,
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        let allocation_site = CodeAssembler_CheckedNode_Object_1::to_TNode_AllocationSite_AllocationSite(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ),
        );
        let boilerplate =
            CodeAssembler_CheckedNode_JSObject_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_JSObject(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadBoilerplate(&raw mut (*this).base.base, allocation_site),
                rt::EMPTY.as_ptr(),
            ));
        let clone_and_next_allocation_site = CodeAssembler::CallBuiltin_1ed4(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CreateArrayFromSlowBoilerplateHelper,
            TNode_Object::new_Context(context),
            allocation_site,
            boilerplate,
        );
        let result = CodeAssembler::Projection_0_Object_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            clone_and_next_allocation_site,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                result,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3ce59.p() }),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_runtime);
        let boilerplate_descriptor = Self::Parameter_ArrayBoilerplateDescription(
            this,
            CreateArrayFromSlowBoilerplateDescriptor::kBoilerplateDescriptor,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97c23.p() }),
        );
        let flags = Self::Parameter_Smi(
            this,
            CreateArrayFromSlowBoilerplateDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bfdac.p() }),
        );
        let result = CodeAssembler::CallRuntime_Object_4b0c(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kCreateArrayLiteral,
            TNode_Object::new_Context(context),
            feedback_vector,
            slot,
            boilerplate_descriptor,
            flags,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_ArrayBoilerplateDescription(
        this: *mut Self,
        index: CreateArrayFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_ArrayBoilerplateDescription {
        CodeAssembler::Parameter_ArrayBoilerplateDescription(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateArrayFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CreateArrayFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: CreateArrayFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_TaggedIndex(
        this: *mut Self,
        index: CreateArrayFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SlowBoilerplateCloneAssembler::dtor(this as *mut SlowBoilerplateCloneAssembler);
    }
}

impl Generate {
    pub unsafe fn CreateObjectFromSlowBoilerplate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateObjectFromSlowBoilerplateAssembler);
        CreateObjectFromSlowBoilerplateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateObjectFromSlowBoilerplate".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2168,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CreateObjectFromSlowBoilerplate);
        CreateObjectFromSlowBoilerplateAssembler::GenerateCreateObjectFromSlowBoilerplateImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

impl rt::Destroy for CreateObjectFromSlowBoilerplateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectFromSlowBoilerplateAssembler) {
        CreateObjectFromSlowBoilerplateAssembler::dtor(this)
    }
}

impl CreateObjectFromSlowBoilerplateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::ctor(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    pub unsafe fn GenerateCreateObjectFromSlowBoilerplateImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CreateObjectFromSlowBoilerplateDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7453c.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CreateObjectFromSlowBoilerplateDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ce87.p() }),
        );
        let slot = Self::Parameter_TaggedIndex(
            this,
            CreateObjectFromSlowBoilerplateDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a60fd.p() }),
        );
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let maybe_allocation_site =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    &raw mut (*this).base.base,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::HasBoilerplate(
                &raw mut (*this).base.base,
                maybe_allocation_site,
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        let allocation_site = CodeAssembler_CheckedNode_Object_1::to_TNode_AllocationSite_AllocationSite(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ),
        );
        let boilerplate = CodeStubAssembler::LoadBoilerplate(&raw mut (*this).base.base, allocation_site);
        let clone_and_next_allocation_site = CodeAssembler::CallBuiltin_3b01(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CreateObjectFromSlowBoilerplateHelper,
            TNode_Object::new_Context(context),
            allocation_site,
            boilerplate,
        );
        let result = CodeAssembler::Projection_0_Object_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            clone_and_next_allocation_site,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                result,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0e32.p() }),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_runtime);
        let boilerplate_descriptor = Self::Parameter_ObjectBoilerplateDescription(
            this,
            CreateObjectFromSlowBoilerplateDescriptor::kBoilerplateDescriptor,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d5186.p() }),
        );
        let flags = Self::Parameter_Smi(
            this,
            CreateObjectFromSlowBoilerplateDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe7b5.p() }),
        );
        let result = CodeAssembler::CallRuntime_Object_18e4(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kCreateObjectLiteral,
            TNode_Object::new_Context(context),
            feedback_vector,
            slot,
            boilerplate_descriptor,
            flags,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateObjectFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CreateObjectFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_ObjectBoilerplateDescription(
        this: *mut Self,
        index: CreateObjectFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_ObjectBoilerplateDescription {
        CodeAssembler::Parameter_ObjectBoilerplateDescription(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: CreateObjectFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_TaggedIndex(
        this: *mut Self,
        index: CreateObjectFromSlowBoilerplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_TaggedIndex {
        CodeAssembler::Parameter_TaggedIndex(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SlowBoilerplateCloneAssembler::dtor(this as *mut SlowBoilerplateCloneAssembler);
    }
}

impl Generate {
    pub unsafe fn CreateArrayFromSlowBoilerplateHelper(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateArrayFromSlowBoilerplateHelperAssembler);
        CreateArrayFromSlowBoilerplateHelperAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateArrayFromSlowBoilerplateHelper".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2205,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CreateArrayFromSlowBoilerplateHelper,
        );
        CreateArrayFromSlowBoilerplateHelperAssembler::GenerateCreateArrayFromSlowBoilerplateHelperImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromSlowBoilerplateHelperAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

impl rt::Destroy for CreateArrayFromSlowBoilerplateHelperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromSlowBoilerplateHelperAssembler) {
        CreateArrayFromSlowBoilerplateHelperAssembler::dtor(this)
    }
}

impl CreateArrayFromSlowBoilerplateHelperAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::ctor(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    pub unsafe fn GenerateCreateArrayFromSlowBoilerplateHelperImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CreateFromSlowBoilerplateHelperDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_384f4.p() }),
        );
        let allocation_site = Self::Parameter_AllocationSite(
            this,
            CreateFromSlowBoilerplateHelperDescriptor::kAllocationSite,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f662a.p() }),
        );
        let boilerplate = Self::Parameter_JSArray(
            this,
            CreateFromSlowBoilerplateHelperDescriptor::kBoilerplate,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d60a6.p() }),
        );
        CodeStubAssembler::PerformStackCheck(&raw mut (*this).base.base, context);
        let boilerplate_elements =
            CodeStubAssembler::LoadElements(&raw mut (*this).base.base, TNode_JSObject::new_JSArray(boilerplate));
        let length =
            CodeStubAssembler::LoadFixedArrayBaseLengthAsUint32(&raw mut (*this).base.base, boilerplate_elements);
        let mut current_allocation_site = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(
            &raw mut current_allocation_site,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _current_allocation_site = rt::guard(&raw mut current_allocation_site);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut current_allocation_site,
            TNode_Object::new_AllocationSite(allocation_site),
        );
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw mut current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut bailout,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw mut current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kDeferred,
        );
        let _bailout = rt::guard(&raw mut bailout);
        // Keep in sync with ArrayLiteralBoilerplateBuilder::IsFastCloningSupported.
        // TODO(42204675): Detect this in advance when constructing the boilerplate.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(length),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    ConstructorBuiltins::kMaximumClonedShallowArrayElements as u32,
                )),
            )),
            &raw mut bailout,
            goto_hint::kNone,
        );
        // First clone the array as if was a simple, shallow array:
        let mut array = TNode_JSArray::new();
        array = CodeStubAssembler::CloneFastJSArray(
            &raw mut (*this).base.base,
            context,
            boilerplate,
            optional_TNode_AllocationSite::new_TNode_AllocationSite_ref_0(allocation_site),
            code_stub_assembler_hole_conversion_mode::kDontConvert,
        );
        // Then fix up each element by cloning it (if it's an object or an array).
        let elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, TNode_JSObject::new_JSArray(array));
        // If the boilerplate array is COW, it won't contain objects or arrays.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_Map(CodeStubAssembler::LoadMap(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_FixedArrayBase(elements),
                )),
                TNode_0ae0::new_ReadOnly_Map(CodeStubAssembler::FixedCOWArrayMapConstant(&raw mut (*this).base.base)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dba50.p() }),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        // If the elements kind is not between PACKED_ELEMENTS and HOLEY_ELEMENTS, it
        // cannot contain objects or arrays.
        let elements_kind =
            CodeStubAssembler::LoadElementsKind(&raw mut (*this).base.base, TNode_HeapObject::new_JSArray(boilerplate));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Sub(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        elements_kind,
                        CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            PACKED_ELEMENTS as i32,
                        ),
                    )),
                )),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    (HOLEY_ELEMENTS as i32 - PACKED_ELEMENTS as i32) as u32,
                )),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(length),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        SlowBoilerplateCloneAssembler::CloneElementsOfFixedArray(
            this as *mut SlowBoilerplateCloneAssembler,
            elements,
            length,
            elements_kind,
            &raw mut current_allocation_site,
            context,
            &raw mut done,
            &raw mut bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(array),
            TypedCodeAssemblerVariable_Object::value(&raw const current_allocation_site),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut bailout);
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_AllocationSite(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_AllocationSite {
        CodeAssembler::Parameter_AllocationSite(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSArray(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSArray {
        CodeAssembler::Parameter_JSArray(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SlowBoilerplateCloneAssembler::dtor(this as *mut SlowBoilerplateCloneAssembler);
    }
}

impl Generate {
    pub unsafe fn CreateObjectFromSlowBoilerplateHelper(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateObjectFromSlowBoilerplateHelperAssembler);
        CreateObjectFromSlowBoilerplateHelperAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateObjectFromSlowBoilerplateHelper".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2266,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CreateObjectFromSlowBoilerplateHelper,
        );
        CreateObjectFromSlowBoilerplateHelperAssembler::GenerateCreateObjectFromSlowBoilerplateHelperImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateHelperAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

impl rt::Destroy for CreateObjectFromSlowBoilerplateHelperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectFromSlowBoilerplateHelperAssembler) {
        CreateObjectFromSlowBoilerplateHelperAssembler::dtor(this)
    }
}

impl CreateObjectFromSlowBoilerplateHelperAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::ctor(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    pub unsafe fn GenerateCreateObjectFromSlowBoilerplateHelperImpl(this: *mut Self) {
        let mut context = Self::Parameter_Context(
            this,
            CreateFromSlowBoilerplateHelperDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_428dc.p() }),
        );
        let allocation_site = Self::Parameter_AllocationSite(
            this,
            CreateFromSlowBoilerplateHelperDescriptor::kAllocationSite,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ddc52.p() }),
        );
        let boilerplate = Self::Parameter_JSObject(
            this,
            CreateFromSlowBoilerplateHelperDescriptor::kBoilerplate,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae4b9.p() }),
        );
        CodeStubAssembler::PerformStackCheck(&raw mut (*this).base.base, context);
        let mut current_allocation_site = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(
            &raw mut current_allocation_site,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _current_allocation_site = rt::guard(&raw mut current_allocation_site);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut current_allocation_site,
            TNode_Object::new_AllocationSite(allocation_site),
        );
        let mut bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut bailout,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw mut current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _bailout = rt::guard(&raw mut bailout);
        // Keep in sync with ObjectLiteralBoilerplateBuilder::IsFastCloningSupported.
        // The property count needs to be below
        // ConstructorBuiltins::kMaximumClonedShallowObjectProperties.
        // CreateShallowObjectLiteral already bails out if all properties don't fit
        // in-object, so we don't need to check the property count here.
        // TODO(42204675): Detect this in advance when constructing the boilerplate.
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(boilerplate),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    LAST_FAST_ELEMENTS_KIND as i32,
                )),
            )),
            &raw mut bailout,
            goto_hint::kNone,
        );
        let kBailoutIfDictionaryPropertiesTrue: bool = true;
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        let mut object =
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base.base_CodeAssembler,
                ConstructorBuiltinsAssembler::CreateShallowObjectLiteral(
                    &raw mut constructor_assembler,
                    boilerplate,
                    &raw mut bailout,
                    kBailoutIfDictionaryPropertiesTrue,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // In-object properties:
        let loop_body =
            CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda {
                this_: this,
                current_allocation_site: &raw mut current_allocation_site,
                object: &raw mut object,
                context: &raw mut context,
                bailout: &raw mut bailout,
            };
        let boilerplate_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSObject(boilerplate));
        let instance_size = CodeStubAssembler::TimesTaggedSize_TNode_IntPtrT(
            &raw mut (*this).base.base,
            CodeStubAssembler::LoadMapInstanceSizeInWords(&raw mut (*this).base.base, boilerplate_map),
        );
        let loop_vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut current_allocation_site as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base.base_CodeAssembler),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                &raw mut (*this).base.base,
                &raw const loop_vars,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    JSObject::kHeaderSize as isize,
                ),
                instance_size,
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_e3394(t_1.p(), loop_body);
                    t_1.live()
                },
                kTaggedSize,
                CodeStubAssembler::kLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        // Elements:
        {
            let mut done_with_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done_with_elements,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_with_elements = rt::guard(&raw mut done_with_elements);
            let elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                    &raw mut (*this).base.base,
                    TNode_Object::new_FixedArrayBase(elements),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b9db.p() }),
                )),
                &raw mut done_with_elements,
                goto_hint::kNone,
            );
            // Object elements are never COW and never SMI_ELEMENTS etc.
            SlowBoilerplateCloneAssembler::CloneElementsOfFixedArray(
                this as *mut SlowBoilerplateCloneAssembler,
                elements,
                CodeStubAssembler::LoadFixedArrayBaseLengthAsUint32(&raw mut (*this).base.base, elements),
                CodeStubAssembler::LoadElementsKind(&raw mut (*this).base.base, TNode_HeapObject::new_JSObject(object)),
                &raw mut current_allocation_site,
                context,
                &raw mut done_with_elements,
                &raw mut bailout,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done_with_elements);
        }
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSObject(object),
            TypedCodeAssemblerVariable_Object::value(&raw const current_allocation_site),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut bailout);
        // We can't solve this case by calling into Runtime_CreateObjectLiteral,
        // since it's currently not suitable for creating a nested objects (e.g.,
        // doesn't return the next AllocationSite).
        CodeAssembler::Return_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_AllocationSite(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_AllocationSite {
        CodeAssembler::Parameter_AllocationSite(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSObject {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SlowBoilerplateCloneAssembler::dtor(this as *mut SlowBoilerplateCloneAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda {
    pub this_: *mut CreateObjectFromSlowBoilerplateHelperAssembler,
    pub current_allocation_site: *mut TypedCodeAssemblerVariable_Object,
    pub object: *mut TNode_JSObject,
    pub context: *mut TNode_Context,
    pub bailout: *mut CodeAssemblerLabel,
}

impl CreateObjectFromSlowBoilerplateHelperAssembler_GenerateCreateObjectFromSlowBoilerplateHelperImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        let mut clone = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut clone, &raw mut (*(*this).this_).base.base.base_CodeAssembler);
        let _clone = rt::guard(&raw mut clone);
        let mut cloned = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut cloned,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            &raw mut clone as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _cloned = rt::guard(&raw mut cloned);
        let mut done_with_field = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done_with_field,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).current_allocation_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_with_field = rt::guard(&raw mut done_with_field);
        let field = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base,
            TNode_HeapObject::new_JSObject(*(*this).object),
            offset,
        );
        SlowBoilerplateCloneAssembler::CloneIfObjectOrArray(
            (*this).this_ as *mut SlowBoilerplateCloneAssembler,
            field,
            &raw mut clone,
            (*this).current_allocation_site,
            *(*this).context,
            &raw mut cloned,
            &raw mut done_with_field,
            (*this).bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, &raw mut cloned);
        CodeStubAssembler::StoreObjectField_TNode_HeapObject_TNode_IntPtrT_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode_HeapObject::new_JSObject(*(*this).object),
            offset,
            TypedCodeAssemblerVariable_Object::value(&raw const clone),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, &raw mut done_with_field);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, &raw mut done_with_field);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuiltinsAssembler {
    pub base: CodeStubAssembler,
    pub callbackfn_: TNode_Object,
    pub o_: TNode_JSReceiver,
    pub this_arg_: TNode_JSAny,
    pub len_: TNode_UintPtrT,
    pub context_: TNode_Context,
    pub receiver_: TNode_JSAny,
    pub argc_: TNode_IntPtrT,
    pub fast_typed_array_target_: TNode_BoolT,
    pub name_: *const i8,
    pub k_: TypedCodeAssemblerVariable_UintPtrT,
    pub a_: TypedCodeAssemblerVariable_JSAny,
    pub fully_spec_compliant_: CodeAssemblerLabel,
    pub source_elements_kind_: ElementsKind,
}

impl rt::Destroy for ArrayBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBuiltinsAssembler) { ArrayBuiltinsAssembler::dtor(this) }
}

impl ArrayBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerLabel::dtor(&raw mut (*this).fully_spec_compliant_);
        TypedCodeAssemblerVariable_JSAny::dtor(&raw mut (*this).a_);
        TypedCodeAssemblerVariable_UintPtrT::dtor(&raw mut (*this).k_);
        CodeStubAssembler::dtor(this as *mut CodeStubAssembler);
    }

    pub unsafe fn TypedArrayMapProcessor_plain(p0: *mut Self, p1: usize, p2: usize) -> TNode_JSAny {
        Self::TypedArrayMapProcessor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn CallJSArrayArrayJoinConcatToSequentialString(
        this: *mut Self,
        fixed_array: TNode_FixedArray,
        length: TNode_IntPtrT,
        sep: TNode_String_,
        dest: TNode_String_,
    ) -> TNode_String_ {
        let func = CodeAssembler::ExternalConstant(
            this as *mut CodeAssembler,
            ExternalReference::jsarray_array_join_concat_to_sequential_string(),
        );
        let isolate_ptr =
            CodeAssembler::ExternalConstant(this as *mut CodeAssembler, ExternalReference::isolate_address());
        CodeAssembler::UncheckedCast_String_(
            this as *mut CodeAssembler,
            CodeAssembler::CallCFunction_6425(
                this as *mut CodeAssembler,
                func.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
                make_pair_MachineType_TNode_FixedArray_ref(MachineType::AnyTagged(), fixed_array),
                __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                    MachineType::IntPtr(),
                    length,
                ),
                make_pair_MachineType_TNode_String__ref(MachineType::AnyTagged(), sep),
                make_pair_MachineType_TNode_String__ref(MachineType::AnyTagged(), dest),
            ),
        )
    }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> TNode_Context { (*this).context_ }

    #[inline]
    pub unsafe fn argc(this: *mut Self) -> TNode_IntPtrT { (*this).argc_ }

    #[inline]
    pub unsafe fn o(this: *mut Self) -> TNode_JSReceiver { (*this).o_ }

    #[inline]
    pub unsafe fn len(this: *mut Self) -> TNode_UintPtrT { (*this).len_ }

    #[inline]
    pub unsafe fn callbackfn(this: *mut Self) -> TNode_Object { (*this).callbackfn_ }

    #[inline]
    pub unsafe fn this_arg(this: *mut Self) -> TNode_JSAny { (*this).this_arg_ }

    #[inline]
    pub unsafe fn a(this: *mut Self) -> TNode_JSAny { TypedCodeAssemblerVariable_JSAny::value(&raw const (*this).a_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuiltins {
    pub _empty: u8,
}

pub type ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = u32;
impl ArrayBuiltins {
    pub const kArrayFromAsyncIterableResolveResumeStateStepSlot:
        ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = Context::MIN_CONTEXT_SLOTS;
    pub const kArrayFromAsyncIterableResolveResumeStateAwaitedValueSlot:
        ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 3;
    pub const kArrayFromAsyncIterableResolveResumeStateIndexSlot:
        ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 4;
    pub const kArrayFromAsyncIterableResolvePromiseSlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 5;
    pub const kArrayFromAsyncIterableResolvePromiseFunctionSlot:
        ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 6;
    pub const kArrayFromAsyncIterableResolveOnFulfilledFunctionSlot:
        ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 7;
    pub const kArrayFromAsyncIterableResolveOnRejectedFunctionSlot:
        ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 8;
    pub const kArrayFromAsyncIterableResolveResultArraySlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots =
        9;
    pub const kArrayFromAsyncIterableResolveIteratorSlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 10;
    pub const kArrayFromAsyncIterableResolveNextMethodSlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots =
        11;
    pub const kArrayFromAsyncIterableResolveErrorSlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 12;
    pub const kArrayFromAsyncIterableResolveMapfnSlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 13;
    pub const kArrayFromAsyncIterableResolveThisArgSlot: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 14;
    pub const kArrayFromAsyncIterableResolveLength: ArrayBuiltins_ArrayFromAsyncIterableResolveContextSlots = 15;
}

pub type ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = u32;
impl ArrayBuiltins {
    pub const kArrayFromAsyncArrayLikeResolveResumeStateStepSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = Context::MIN_CONTEXT_SLOTS;
    pub const kArrayFromAsyncArrayLikeResolveResumeStateAwaitedValueSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 3;
    pub const kArrayFromAsyncArrayLikeResolveResumeStateLenSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 4;
    pub const kArrayFromAsyncArrayLikeResolveResumeStateIndexSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 5;
    pub const kArrayFromAsyncArrayLikeResolvePromiseSlot: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 6;
    pub const kArrayFromAsyncArrayLikeResolvePromiseFunctionSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 7;
    pub const kArrayFromAsyncArrayLikeResolveOnFulfilledFunctionSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 8;
    pub const kArrayFromAsyncArrayLikeResolveOnRejectedFunctionSlot:
        ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 9;
    pub const kArrayFromAsyncArrayLikeResolveResultArraySlot: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots =
        10;
    pub const kArrayFromAsyncArrayLikeResolveArrayLikeSlot: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots =
        11;
    pub const kArrayFromAsyncArrayLikeResolveErrorSlot: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 12;
    pub const kArrayFromAsyncArrayLikeResolveMapfnSlot: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 13;
    pub const kArrayFromAsyncArrayLikeResolveThisArgSlot: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 14;
    pub const kArrayFromAsyncArrayLikeResolveLength: ArrayBuiltins_ArrayFromAsyncArrayLikeResolveContextSlots = 15;
}

pub type ArrayBuiltins_ArrayFromAsyncLabels = u32;
impl ArrayBuiltins {
    pub const kGetIteratorStep: ArrayBuiltins_ArrayFromAsyncLabels = 0;
    pub const kCheckIteratorValueAndMapping: ArrayBuiltins_ArrayFromAsyncLabels = 1;
    pub const kIteratorMapping: ArrayBuiltins_ArrayFromAsyncLabels = 2;
    pub const kGetIteratorValueWithMapping: ArrayBuiltins_ArrayFromAsyncLabels = 3;
    pub const kAddIteratorValueToTheArray: ArrayBuiltins_ArrayFromAsyncLabels = 4;
    pub const kGetArrayLikeValue: ArrayBuiltins_ArrayFromAsyncLabels = 5;
    pub const kCheckArrayLikeValueAndMapping: ArrayBuiltins_ArrayFromAsyncLabels = 6;
    pub const kGetArrayLikeValueWithMapping: ArrayBuiltins_ArrayFromAsyncLabels = 7;
    pub const kAddArrayLikeValueToTheArray: ArrayBuiltins_ArrayFromAsyncLabels = 8;
    pub const kDoneAndResolvePromise: ArrayBuiltins_ArrayFromAsyncLabels = 9;
    pub const kCloseAsyncIterator: ArrayBuiltins_ArrayFromAsyncLabels = 10;
    pub const kRejectPromise: ArrayBuiltins_ArrayFromAsyncLabels = 11;
}
