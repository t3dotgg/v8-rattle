// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-constructor-gen.cc, src/builtins/builtins-constructor-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Generate, builtins_call_or_construct_mode, builtins_forward_which_frame};
use crate::src::builtins::builtins_call_gen::CallOrConstructBuiltinsAssembler;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_5185e, __Cr_function_fn_baa93, __Cr_function_fn_dc6de,
};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_AllocationSite, optional_TNode_FixedArray, optional_TNode_HeapObject,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0258f, __Cr_source_location___impl_value_03a9a,
    __Cr_source_location___impl_value_0c6e7, __Cr_source_location___impl_value_0ecad,
    __Cr_source_location___impl_value_1e452, __Cr_source_location___impl_value_1e460,
    __Cr_source_location___impl_value_2299b, __Cr_source_location___impl_value_277e0,
    __Cr_source_location___impl_value_27c50, __Cr_source_location___impl_value_2bf8d,
    __Cr_source_location___impl_value_2c47a, __Cr_source_location___impl_value_31db5,
    __Cr_source_location___impl_value_33b28, __Cr_source_location___impl_value_34f8a,
    __Cr_source_location___impl_value_35f67, __Cr_source_location___impl_value_3945e,
    __Cr_source_location___impl_value_3ec47, __Cr_source_location___impl_value_41c1c,
    __Cr_source_location___impl_value_478bb, __Cr_source_location___impl_value_4c960,
    __Cr_source_location___impl_value_50035, __Cr_source_location___impl_value_5313b,
    __Cr_source_location___impl_value_578d4, __Cr_source_location___impl_value_5a275,
    __Cr_source_location___impl_value_5e3b6, __Cr_source_location___impl_value_5fe5e,
    __Cr_source_location___impl_value_61386, __Cr_source_location___impl_value_6bc31,
    __Cr_source_location___impl_value_7b198, __Cr_source_location___impl_value_7f7f3,
    __Cr_source_location___impl_value_80ae4, __Cr_source_location___impl_value_81d3a,
    __Cr_source_location___impl_value_8b750, __Cr_source_location___impl_value_921b5,
    __Cr_source_location___impl_value_94900, __Cr_source_location___impl_value_a6011,
    __Cr_source_location___impl_value_ab9a0, __Cr_source_location___impl_value_b44fa,
    __Cr_source_location___impl_value_b9350, __Cr_source_location___impl_value_bace4,
    __Cr_source_location___impl_value_bf0d4, __Cr_source_location___impl_value_c6606,
    __Cr_source_location___impl_value_cd72c, __Cr_source_location___impl_value_d74ce,
    __Cr_source_location___impl_value_e2511, __Cr_source_location___impl_value_e2ddd,
    __Cr_source_location___impl_value_ecae4, __Cr_source_location___impl_value_ef71a,
    __Cr_source_location___impl_value_f0f67, __Cr_source_location___impl_value_f3546,
    __Cr_source_location___impl_value_f6016,
};
use crate::src::builtins::copies::src::base::flags::{Flags_AllocationFlag_u8, Flags_ExtractFixedArrayFlag_i32};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_ExposedTrustedObject, TNode_FeedbackVector, TNode_JSReceiver, TNode_JSRegExp, TNode_SharedFunctionInfo,
    TNode_Union_FeedbackVector_Undefined,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_34a6, CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSObject_1,
    CodeAssembler_CheckedNode_JSReceiver_1, CodeAssembler_CheckedNode_MaybeObject_1,
    CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_AllocationSite,
    TypedCodeAssemblerVariable_FixedArrayBase, TypedCodeAssemblerVariable_HeapObject,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_JSObject, TypedCodeAssemblerVariable_JSRegExp,
};
use crate::src::builtins::copies::src::zone::zone_containers::ZoneVector_CodeAssemblerVariable_ptr;
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, CodeStubAssembler_ExtractFixedArrayFlag, code_stub_assembler_allocation_flag,
    code_stub_assembler_extract_fixed_array_flag, code_stub_assembler_hole_conversion_mode,
    code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::interface_descriptors::{
    ConstructForwardAllArgs_BaselineDescriptor, ConstructForwardAllArgs_BaselineDescriptor_ParameterIndices,
    ConstructForwardAllArgs_WithFeedbackDescriptor, ConstructForwardAllArgs_WithFeedbackDescriptor_ParameterIndices,
    ConstructWithArrayLikeDescriptor, ConstructWithArrayLikeDescriptor_ParameterIndices, ConstructWithSpreadDescriptor,
    ConstructWithSpreadDescriptor_ParameterIndices, ConstructWithSpread_BaselineDescriptor,
    ConstructWithSpread_BaselineDescriptor_ParameterIndices, ConstructWithSpread_WithFeedbackDescriptor,
    ConstructWithSpread_WithFeedbackDescriptor_ParameterIndices, Construct_BaselineDescriptor,
    Construct_BaselineDescriptor_ParameterIndices, Construct_WithFeedbackDescriptor,
    Construct_WithFeedbackDescriptor_ParameterIndices, FastNewClosureDescriptor,
    FastNewClosureDescriptor_ParameterIndices, FastNewObjectDescriptor, FastNewObjectDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_FeedbackCell, TNode_FixedArray, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT,
    TNode_IntegralT, TNode_JSAny, TNode_JSArray, TNode_JSFunction, TNode_JSObject, TNode_MaybeObject, TNode_Object,
    TNode_ScopeInfo, TNode_Smi, TNode_TaggedIndex, TNode_Uint32T, TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    AllocationSiteMode, ContextMode, EVAL_SCOPE, FUNCTION_SCOPE, ScopeType, TRACK_ALLOCATION_SITE, branch_hint,
    context_mode, goto_hint, kTaggedSize,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation,
};
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::objects::contexts::{Context, Context_Field};
use crate::src::objects::elements_kind::{GetInitialFastElementsKind, PACKED_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{UpdateFeedbackMode, update_feedback_mode};
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::literal_objects::RegExpBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::kRegExpDataTrustedPointerTag;
use std::mem::offset_of;

impl Generate {
    pub unsafe fn ConstructVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructVarargs(masm, builtin::Construct);
    }

    pub unsafe fn ConstructForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(masm, builtins_call_or_construct_mode::kConstruct, builtin::Construct);
    }

    pub unsafe fn ConstructFunctionForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(
            masm,
            builtins_call_or_construct_mode::kConstruct,
            builtin::ConstructFunction,
        );
    }

    // static
    pub unsafe fn InterpreterForwardAllArgsThenConstruct(masm: *mut MacroAssembler) {
        Self::ConstructForwardAllArgsImpl(masm, builtins_forward_which_frame::kParentFrame);
    }

    // static
    pub unsafe fn ConstructForwardAllArgs(masm: *mut MacroAssembler) {
        Self::ConstructForwardAllArgsImpl(masm, builtins_forward_which_frame::kCurrentFrame);
    }

    pub unsafe fn Construct_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Construct_BaselineAssembler);
        Construct_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Construct_Baseline".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            54,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::Construct_Baseline);
        Construct_BaselineAssembler::GenerateConstruct_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Construct_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Construct_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Construct_BaselineAssembler) { Construct_BaselineAssembler::dtor(this) }
}

impl Construct_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstruct_BaselineImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            Construct_BaselineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94900.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            Construct_BaselineDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41c1c.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, Construct_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter_UintPtrT(this, Construct_BaselineDescriptor::kSlot);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_5185e);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_79f20(
                t_1.p(),
                Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61 { this_: this },
            );
            CallOrConstructBuiltinsAssembler::BuildConstruct(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                argc,
                t_1.live(),
                {
                    __Cr_function_fn_5185e::__Cr_ctor_Lambda_void_Lambda_647_f4914(
                        t_2.p(),
                        Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62 { this_: this },
                    );
                    t_2.live()
                },
                slot,
                update_feedback_mode::kGuaranteedFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Construct_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Construct_BaselineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Construct_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61 {
    pub this_: *mut Construct_BaselineAssembler,
}

impl Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_61 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62 {
    pub this_: *mut Construct_BaselineAssembler,
}

impl Construct_BaselineAssembler_GenerateConstruct_BaselineImpl_Lambda_62 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector {
        CodeStubAssembler::LoadFeedbackVectorFromBaseline(&raw mut (*(*this).this_).base.base)
    }
}

impl Generate {
    pub unsafe fn Construct_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Construct_WithFeedbackAssembler);
        Construct_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Construct_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            66,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::Construct_WithFeedback);
        Construct_WithFeedbackAssembler::GenerateConstruct_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Construct_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Construct_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Construct_WithFeedbackAssembler) { Construct_WithFeedbackAssembler::dtor(this) }
}

impl Construct_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstruct_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            Construct_WithFeedbackDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2c47a.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            Construct_WithFeedbackDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3ec47.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, Construct_WithFeedbackDescriptor::kActualArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            Construct_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bc31.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            Construct_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2299b.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, Construct_WithFeedbackDescriptor::kSlot);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_5185e);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_9bdad(
                t_1.p(),
                Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75 { context },
            );
            CallOrConstructBuiltinsAssembler::BuildConstruct(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                argc,
                t_1.live(),
                {
                    __Cr_function_fn_5185e::__Cr_ctor_Lambda_void_Lambda_647_0a84b(
                        t_2.p(),
                        Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76 {
                            feedback_vector,
                        },
                    );
                    t_2.live()
                },
                slot,
                update_feedback_mode::kOptionalFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Construct_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: Construct_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Construct_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Construct_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Construct_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75 {
    pub context: TNode_Context,
}

impl Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_75 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76 {
    pub feedback_vector: TNode_FeedbackVector,
}

impl Construct_WithFeedbackAssembler_GenerateConstruct_WithFeedbackImpl_Lambda_76 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { (*this).feedback_vector }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn BuildConstruct(
        this: *mut Self,
        target: TNode_JSAny,
        new_target: TNode_JSAny,
        argc: TNode_Int32T,
        context: *const __Cr_function_fn_baa93,
        feedback_vector: *const __Cr_function_fn_5185e,
        slot: TNode_UintPtrT,
        mode: UpdateFeedbackMode,
    ) {
        let mut allocation_site = rt::room!(TypedCodeAssemblerVariable_AllocationSite);
        TypedCodeAssemblerVariable_AllocationSite::ctor(
            &raw mut allocation_site,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _allocation_site = rt::guard(&raw mut allocation_site);
        let mut if_construct_generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_construct_generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_construct_generic = rt::guard(&raw mut if_construct_generic);
        let mut if_construct_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_construct_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_construct_array = rt::guard(&raw mut if_construct_array);
        let eager_context = __Cr_function_fn_baa93::call(context);
        // TODO(42200059): Propagate TaggedIndex usage.
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            eager_context,
            target,
            new_target,
            TNode_Union_FeedbackVector_Undefined::new_Union_Undefined_FeedbackVector(__Cr_function_fn_5185e::call(
                feedback_vector,
            )),
            CodeStubAssembler::IntPtrToTaggedIndex(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(slot)),
            ),
            mode,
            &raw mut if_construct_generic,
            &raw mut if_construct_array,
            &raw mut allocation_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_construct_generic);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_5723(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::Construct,
            TNode_Object::new_Context(eager_context),
            target,
            new_target,
            argc,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_construct_array);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_241b(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ArrayConstructorImpl,
            TNode_Object::new_Context(eager_context),
            target,
            new_target,
            argc,
            TypedCodeAssemblerVariable_AllocationSite::value(&raw const allocation_site),
        );
    }
}

impl Generate {
    pub unsafe fn ConstructWithArrayLike(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ConstructWithArrayLikeAssembler);
        ConstructWithArrayLikeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructWithArrayLike".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            102,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ConstructWithArrayLike);
        ConstructWithArrayLikeAssembler::GenerateConstructWithArrayLikeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithArrayLikeAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for ConstructWithArrayLikeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithArrayLikeAssembler) { ConstructWithArrayLikeAssembler::dtor(this) }
}

impl ConstructWithArrayLikeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstructWithArrayLikeImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            ConstructWithArrayLikeDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_578d4.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            ConstructWithArrayLikeDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e460.p() }),
        );
        let arguments_list = Self::Parameter_Object(
            this,
            ConstructWithArrayLikeDescriptor::kArgumentsList,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_33b28.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ConstructWithArrayLikeDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f7f3.p() }),
        );
        CallOrConstructBuiltinsAssembler::CallOrConstructWithArrayLike(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            optional_TNode_Object::new_TNode_JSAny_ref_0(new_target),
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ConstructWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ConstructWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ConstructWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn ConstructWithSpread(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ConstructWithSpreadAssembler);
        ConstructWithSpreadAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructWithSpread".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            110,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ConstructWithSpread);
        ConstructWithSpreadAssembler::GenerateConstructWithSpreadImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for ConstructWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadAssembler) { ConstructWithSpreadAssembler::dtor(this) }
}

impl ConstructWithSpreadAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstructWithSpreadImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            ConstructWithSpreadDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab9a0.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            ConstructWithSpreadDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80ae4.p() }),
        );
        let spread = Self::Parameter_JSAny(
            this,
            ConstructWithSpreadDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4c960.p() }),
        );
        let args_count = Self::UncheckedParameter_Int32T(this, ConstructWithSpreadDescriptor::kActualArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            ConstructWithSpreadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd72c.p() }),
        );
        CallOrConstructBuiltinsAssembler::CallOrConstructWithSpread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            optional_TNode_Object::new_TNode_JSAny_ref_0(new_target),
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ConstructWithSpreadDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ConstructWithSpreadDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: ConstructWithSpreadDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn ConstructWithSpread_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ConstructWithSpread_BaselineAssembler);
        ConstructWithSpread_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructWithSpread_Baseline".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            120,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ConstructWithSpread_Baseline);
        ConstructWithSpread_BaselineAssembler::GenerateConstructWithSpread_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpread_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for ConstructWithSpread_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpread_BaselineAssembler) {
        ConstructWithSpread_BaselineAssembler::dtor(this)
    }
}

impl ConstructWithSpread_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstructWithSpread_BaselineImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            ConstructWithSpread_BaselineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e2511.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            ConstructWithSpread_BaselineDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e2ddd.p() }),
        );
        let spread = Self::Parameter_JSAny(
            this,
            ConstructWithSpread_BaselineDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34f8a.p() }),
        );
        let args_count =
            Self::UncheckedParameter_Int32T(this, ConstructWithSpread_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter_TaggedIndex(this, ConstructWithSpread_BaselineDescriptor::kSlot);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_5185e);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_6854a(
                t_1.p(),
                ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129 {
                    this_: this,
                },
            );
            CallOrConstructBuiltinsAssembler::BuildConstructWithSpread(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                spread,
                args_count,
                t_1.live(),
                {
                    __Cr_function_fn_5185e::__Cr_ctor_Lambda_void_Lambda_647_5e517(
                        t_2.p(),
                        ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130 {
                            this_: this,
                        },
                    );
                    t_2.live()
                },
                slot,
                update_feedback_mode::kGuaranteedFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ConstructWithSpread_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: ConstructWithSpread_BaselineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_TaggedIndex(
        this: *mut Self,
        index: ConstructWithSpread_BaselineDescriptor_ParameterIndices,
    ) -> TNode_TaggedIndex {
        CodeAssembler::UncheckedParameter_TaggedIndex(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129 {
    pub this_: *mut ConstructWithSpread_BaselineAssembler,
}

impl ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_129 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130 {
    pub this_: *mut ConstructWithSpread_BaselineAssembler,
}

impl ConstructWithSpread_BaselineAssembler_GenerateConstructWithSpread_BaselineImpl_Lambda_130 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector {
        CodeStubAssembler::LoadFeedbackVectorFromBaseline(&raw mut (*(*this).this_).base.base)
    }
}

impl Generate {
    pub unsafe fn ConstructWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ConstructWithSpread_WithFeedbackAssembler);
        ConstructWithSpread_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructWithSpread_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            134,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ConstructWithSpread_WithFeedback);
        ConstructWithSpread_WithFeedbackAssembler::GenerateConstructWithSpread_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpread_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for ConstructWithSpread_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpread_WithFeedbackAssembler) {
        ConstructWithSpread_WithFeedbackAssembler::dtor(this)
    }
}

impl ConstructWithSpread_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstructWithSpread_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            ConstructWithSpread_WithFeedbackDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5313b.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            ConstructWithSpread_WithFeedbackDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_81d3a.p() }),
        );
        let spread = Self::Parameter_JSAny(
            this,
            ConstructWithSpread_WithFeedbackDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bace4.p() }),
        );
        let args_count =
            Self::UncheckedParameter_Int32T(this, ConstructWithSpread_WithFeedbackDescriptor::kActualArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            ConstructWithSpread_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ecae4.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            ConstructWithSpread_WithFeedbackDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_921b5.p() }),
        );
        let slot = Self::UncheckedParameter_TaggedIndex(this, ConstructWithSpread_WithFeedbackDescriptor::kSlot);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_5185e);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_f3906(
                t_1.p(),
                ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145 {
                    context,
                },
            );
            CallOrConstructBuiltinsAssembler::BuildConstructWithSpread(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                spread,
                args_count,
                t_1.live(),
                {
                    __Cr_function_fn_5185e::__Cr_ctor_Lambda_void_Lambda_647_b1727(t_2.p(), ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146 { feedback_vector });
                    t_2.live()
                },
                slot,
                update_feedback_mode::kGuaranteedFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ConstructWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: ConstructWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ConstructWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: ConstructWithSpread_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_TaggedIndex(
        this: *mut Self,
        index: ConstructWithSpread_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_TaggedIndex {
        CodeAssembler::UncheckedParameter_TaggedIndex(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145 {
    pub context: TNode_Context,
}

impl ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_145 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146 {
    pub feedback_vector: TNode_FeedbackVector,
}

impl ConstructWithSpread_WithFeedbackAssembler_GenerateConstructWithSpread_WithFeedbackImpl_Lambda_146 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { (*this).feedback_vector }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn BuildConstructWithSpread(
        this: *mut Self,
        target: TNode_JSAny,
        new_target: TNode_JSAny,
        spread: TNode_JSAny,
        argc: TNode_Int32T,
        context: *const __Cr_function_fn_baa93,
        feedback_vector: *const __Cr_function_fn_5185e,
        slot: TNode_TaggedIndex,
        mode: UpdateFeedbackMode,
    ) {
        let mut allocation_site = rt::room!(TypedCodeAssemblerVariable_AllocationSite);
        TypedCodeAssemblerVariable_AllocationSite::ctor(
            &raw mut allocation_site,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _allocation_site = rt::guard(&raw mut allocation_site);
        let mut if_construct_generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_construct_generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_construct_generic = rt::guard(&raw mut if_construct_generic);
        let mut if_construct_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_construct_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_construct_array = rt::guard(&raw mut if_construct_array);
        let eager_context = __Cr_function_fn_baa93::call(context);
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            eager_context,
            target,
            new_target,
            TNode_Union_FeedbackVector_Undefined::new_Union_Undefined_FeedbackVector(__Cr_function_fn_5185e::call(
                feedback_vector,
            )),
            slot,
            update_feedback_mode::kGuaranteedFeedback,
            &raw mut if_construct_generic,
            &raw mut if_construct_array,
            &raw mut allocation_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_construct_array);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_construct_generic);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_construct_generic);
        Self::CallOrConstructWithSpread(
            this,
            target,
            optional_TNode_Object::new_TNode_JSAny_ref_0(new_target),
            spread,
            argc,
            eager_context,
        );
    }
}

impl Generate {
    pub unsafe fn ConstructForwardAllArgs_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ConstructForwardAllArgs_BaselineAssembler);
        ConstructForwardAllArgs_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructForwardAllArgs_Baseline".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            170,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ConstructForwardAllArgs_Baseline);
        ConstructForwardAllArgs_BaselineAssembler::GenerateConstructForwardAllArgs_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgs_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for ConstructForwardAllArgs_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgs_BaselineAssembler) {
        ConstructForwardAllArgs_BaselineAssembler::dtor(this)
    }
}

impl ConstructForwardAllArgs_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstructForwardAllArgs_BaselineImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            ConstructForwardAllArgs_BaselineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03a9a.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            ConstructForwardAllArgs_BaselineDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50035.p() }),
        );
        let slot = Self::UncheckedParameter_TaggedIndex(this, ConstructForwardAllArgs_BaselineDescriptor::kSlot);
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_5185e);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_06fe1(
                t_1.p(),
                ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176 {
                    this_: this,
                },
            );
            CallOrConstructBuiltinsAssembler::BuildConstructForwardAllArgs(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                t_1.live(),
                {
                    __Cr_function_fn_5185e::__Cr_ctor_Lambda_void_Lambda_647_0927e(t_2.p(), ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177 { this_: this });
                    t_2.live()
                },
                slot,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ConstructForwardAllArgs_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_TaggedIndex(
        this: *mut Self,
        index: ConstructForwardAllArgs_BaselineDescriptor_ParameterIndices,
    ) -> TNode_TaggedIndex {
        CodeAssembler::UncheckedParameter_TaggedIndex(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176 {
    pub this_: *mut ConstructForwardAllArgs_BaselineAssembler,
}

impl ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_176 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177 {
    pub this_: *mut ConstructForwardAllArgs_BaselineAssembler,
}

impl ConstructForwardAllArgs_BaselineAssembler_GenerateConstructForwardAllArgs_BaselineImpl_Lambda_177 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector {
        CodeStubAssembler::LoadFeedbackVectorFromBaseline(&raw mut (*(*this).this_).base.base)
    }
}

impl Generate {
    pub unsafe fn ConstructForwardAllArgs_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ConstructForwardAllArgs_WithFeedbackAssembler);
        ConstructForwardAllArgs_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructForwardAllArgs_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            181,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::ConstructForwardAllArgs_WithFeedback,
        );
        ConstructForwardAllArgs_WithFeedbackAssembler::GenerateConstructForwardAllArgs_WithFeedbackImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgs_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for ConstructForwardAllArgs_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgs_WithFeedbackAssembler) {
        ConstructForwardAllArgs_WithFeedbackAssembler::dtor(this)
    }
}

impl ConstructForwardAllArgs_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateConstructForwardAllArgs_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            ConstructForwardAllArgs_WithFeedbackDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5fe5e.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            ConstructForwardAllArgs_WithFeedbackDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b44fa.p() }),
        );
        let slot = Self::UncheckedParameter_TaggedIndex(this, ConstructForwardAllArgs_WithFeedbackDescriptor::kSlot);
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            ConstructForwardAllArgs_WithFeedbackDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0c6e7.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ConstructForwardAllArgs_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0ecad.p() }),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_5185e);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_7b545(t_1.p(), ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189 { context });
            CallOrConstructBuiltinsAssembler::BuildConstructForwardAllArgs(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                t_1.live(),
                {
                    __Cr_function_fn_5185e::__Cr_ctor_Lambda_void_Lambda_647_53c6e(t_2.p(), ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190 { feedback_vector });
                    t_2.live()
                },
                slot,
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ConstructForwardAllArgs_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: ConstructForwardAllArgs_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ConstructForwardAllArgs_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_TaggedIndex(
        this: *mut Self,
        index: ConstructForwardAllArgs_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_TaggedIndex {
        CodeAssembler::UncheckedParameter_TaggedIndex(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189 {
    pub context: TNode_Context,
}

impl ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_189 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190 {
    pub feedback_vector: TNode_FeedbackVector,
}

impl ConstructForwardAllArgs_WithFeedbackAssembler_GenerateConstructForwardAllArgs_WithFeedbackImpl_Lambda_190 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { (*this).feedback_vector }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn BuildConstructForwardAllArgs(
        this: *mut Self,
        target: TNode_JSAny,
        new_target: TNode_JSAny,
        context: *const __Cr_function_fn_baa93,
        feedback_vector: *const __Cr_function_fn_5185e,
        slot: TNode_TaggedIndex,
    ) {
        let mut allocation_site = rt::room!(TypedCodeAssemblerVariable_AllocationSite);
        TypedCodeAssemblerVariable_AllocationSite::ctor(
            &raw mut allocation_site,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _allocation_site = rt::guard(&raw mut allocation_site);
        let eager_context = __Cr_function_fn_baa93::call(context);
        let mut construct = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut construct,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _construct = rt::guard(&raw mut construct);
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            eager_context,
            target,
            new_target,
            TNode_Union_FeedbackVector_Undefined::new_Union_Undefined_FeedbackVector(__Cr_function_fn_5185e::call(
                feedback_vector,
            )),
            slot,
            update_feedback_mode::kGuaranteedFeedback,
            &raw mut construct,
            &raw mut construct,
            &raw mut allocation_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut construct);
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ConstructForwardAllArgs,
            TNode_Object::new_Context(eager_context),
            target,
            new_target,
        );
    }
}

impl Generate {
    pub unsafe fn FastNewClosure(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(FastNewClosureAssembler);
        FastNewClosureAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FastNewClosure".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            211,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::FastNewClosure);
        FastNewClosureAssembler::GenerateFastNewClosureImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureAssembler {
    pub base: ConstructorBuiltinsAssembler,
}

impl rt::Destroy for FastNewClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastNewClosureAssembler) { FastNewClosureAssembler::dtor(this) }
}

impl FastNewClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ConstructorBuiltinsAssembler::ctor(this as *mut ConstructorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateFastNewClosureImpl(this: *mut Self) {
        let shared_function_info = Self::Parameter_SharedFunctionInfo(
            this,
            FastNewClosureDescriptor::kSharedFunctionInfo,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf0d4.p() }),
        );
        let feedback_cell = Self::Parameter_FeedbackCell(
            this,
            FastNewClosureDescriptor::kFeedbackCell,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_478bb.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            FastNewClosureDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a275.p() }),
        );
        // Bump the closure counter encoded in the {feedback_cell}s map.
        {
            let feedback_cell_map = CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_FeedbackCell(feedback_cell),
            );
            let mut no_closures = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut no_closures,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _no_closures = rt::guard(&raw mut no_closures);
            let mut one_closure = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut one_closure,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _one_closure = rt::guard(&raw mut one_closure);
            let mut cell_done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut cell_done,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _cell_done = rt::guard(&raw mut cell_done);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNoClosuresCellMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(feedback_cell_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_277e0.p() }),
                )),
                &raw mut no_closures,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsOneClosureCellMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(feedback_cell_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0f67.p() }),
                )),
                &raw mut one_closure,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut cell_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut no_closures);
            CodeStubAssembler::StoreMapNoWriteBarrier(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_FeedbackCell(feedback_cell),
                root_index::kOneClosureCellMap,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut cell_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut one_closure);
            // The transition from one to many closures under leap tiering requires
            // making sure that the dispatch_handle's code isn't context specialized for
            // the single closure. This is handled in the runtime.
            //
            // TODO(leszeks): We could fast path this for the case where the dispatch
            // handle either doesn't contain any code, or that code isn't context
            // specialized.
            CodeAssembler::TailCallRuntime_aa47(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kNewClosure,
                TNode_Object::new_Context(context),
                shared_function_info,
                feedback_cell,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut cell_done);
        }
        // The calculation of |function_map_index| must be in sync with
        // SharedFunctionInfo::function_map_index().
        let flags = CodeStubAssembler::LoadObjectField_Uint32T(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_SharedFunctionInfo(shared_function_info),
            offset_of!(SharedFunctionInfo, flags_) as i32,
        );
        let function_map_index = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_u32_13_5(
                    &raw mut (*this).base.base,
                    TNode_Word32T::new_Uint32T(flags),
                )),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Context::FIRST_FUNCTION_MAP_INDEX as isize,
                )),
            ),
        );
        // Get the function map in the current native context and set that
        // as the map of the allocated object.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let function_map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                function_map_index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Create a new closure from the given function info in new space
        let instance_size_in_bytes = CodeStubAssembler::TimesTaggedSize_TNode_IntPtrT(
            &raw mut (*this).base.base,
            CodeStubAssembler::LoadMapInstanceSizeInWords(&raw mut (*this).base.base, function_map),
        );
        let result = CodeStubAssembler::Allocate_TNode_IntPtrT(
            &raw mut (*this).base.base,
            instance_size_in_bytes,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(&raw mut (*this).base.base, result, function_map);
        CodeStubAssembler::InitializeJSObjectBodyNoSlackTracking(
            &raw mut (*this).base.base,
            result,
            function_map,
            instance_size_in_bytes,
            JSFunctionWithoutPrototype::kMinSize,
        );
        // Initialize the rest of the function.
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSObject, elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        {
            // Set function prototype if necessary.
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            let mut init_prototype = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut init_prototype,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _init_prototype = rt::guard(&raw mut init_prototype);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSFunctionWithPrototypeMap(
                    &raw mut (*this).base.base,
                    function_map,
                )),
                &raw mut init_prototype,
                &raw mut done,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut init_prototype);
            CodeStubAssembler::StoreObjectFieldRoot(
                &raw mut (*this).base.base,
                result,
                offset_of!(JSFunctionWithPrototype, prototype_or_initial_map_) as i32,
                root_index::kTheHoleValue,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        }
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_FeedbackCell(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSFunction, feedback_cell_) as i32,
            feedback_cell,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_SharedFunctionInfo(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSFunction, shared_function_info_) as i32,
            shared_function_info,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Context(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSFunction, context_) as i32,
            context,
        );
        let dispatch_handle = CodeStubAssembler::LoadObjectField_JSDispatchHandleT(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_FeedbackCell(feedback_cell),
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_JSDispatchHandleT(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSFunction, dispatch_handle_) as i32,
            dispatch_handle,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_HeapObject(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: FastNewClosureDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackCell(
        this: *mut Self,
        index: FastNewClosureDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackCell {
        CodeAssembler::Parameter_FeedbackCell(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_SharedFunctionInfo(
        this: *mut Self,
        index: FastNewClosureDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_SharedFunctionInfo {
        CodeAssembler::Parameter_SharedFunctionInfo(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConstructorBuiltinsAssembler::dtor(this as *mut ConstructorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn FastNewObject(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(FastNewObjectAssembler);
        FastNewObjectAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FastNewObject".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            309,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::FastNewObject);
        FastNewObjectAssembler::GenerateFastNewObjectImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewObjectAssembler {
    pub base: ConstructorBuiltinsAssembler,
}

impl rt::Destroy for FastNewObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastNewObjectAssembler) { FastNewObjectAssembler::dtor(this) }
}

impl FastNewObjectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ConstructorBuiltinsAssembler::ctor(this as *mut ConstructorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateFastNewObjectImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            FastNewObjectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8b750.p() }),
        );
        let target = Self::Parameter_JSFunction(
            this,
            FastNewObjectDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6016.p() }),
        );
        let new_target = Self::Parameter_JSReceiver(
            this,
            FastNewObjectDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ef71a.p() }),
        );
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let result = ConstructorBuiltinsAssembler::FastNewObject_CodeAssemblerLabel_ptr(
            this as *mut ConstructorBuiltinsAssembler,
            context,
            target,
            new_target,
            &raw mut call_runtime,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_runtime);
        CodeAssembler::TailCallRuntime_TNode_JSFunction_4841(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kNewObject,
            TNode_Object::new_Context(context),
            target,
            new_target,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: FastNewObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: FastNewObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: FastNewObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSReceiver {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConstructorBuiltinsAssembler::dtor(this as *mut ConstructorBuiltinsAssembler);
    }
}

impl ConstructorBuiltinsAssembler {
    pub unsafe fn FastNewObject(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSFunction,
        new_target: TNode_JSReceiver,
    ) -> TNode_JSObject {
        let mut var_obj = rt::room!(TypedCodeAssemblerVariable_JSObject);
        TypedCodeAssemblerVariable_JSObject::ctor(&raw mut var_obj, &raw mut (*this).base.base_CodeAssembler);
        let _var_obj = rt::guard(&raw mut var_obj);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        TypedCodeAssemblerVariable_JSObject::op_assign(
            &raw mut var_obj,
            Self::FastNewObject_CodeAssemblerLabel_ptr(this, context, target, new_target, &raw mut call_runtime),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        TypedCodeAssemblerVariable_JSObject::op_assign(
            &raw mut var_obj,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_fb19(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kNewObject,
                    TNode_Object::new_Context(context),
                    target,
                    new_target,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        TypedCodeAssemblerVariable_JSObject::value(&raw const var_obj)
    }

    pub unsafe fn FastNewObject_CodeAssemblerLabel_ptr(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_JSFunction,
        new_target: TNode_JSReceiver,
        call_runtime: *mut CodeAssemblerLabel,
    ) -> TNode_JSObject {
        // Verify that the new target is a JSFunction.
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSFunctionWithPrototype(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSReceiver(new_target),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        let new_target_func =
            CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSFunctionWithPrototype_JSFunctionWithPrototype(
                &mut CodeAssembler::Cast_JSReceiver(
                    &raw mut (*this).base.base_CodeAssembler,
                    new_target,
                    rt::EMPTY.as_ptr(),
                ),
            );
        // Load the initial map if it was already created.
        let initial_map = CodeStubAssembler::LoadJSFunctionInitialMap(
            this as *mut CodeStubAssembler,
            TNode_JSFunction::new_JSFunctionWithPrototype(new_target_func),
            call_runtime,
        );
        // Fall back to runtime if the target differs from the new target's
        // initial map constructor.
        let new_target_constructor = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Map(initial_map),
            offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_JSFunction(target),
                TNode_0ae0::new_Object(new_target_constructor),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7b198.p() }),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            initial_map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kWithSlackTracking,
        )
    }

    pub unsafe fn FastNewFunctionContext(
        this: *mut Self,
        mut scope_info: TNode_ScopeInfo,
        slots: TNode_Uint32T,
        context: TNode_Context,
        scope_type: ScopeType,
        context_mode: ContextMode,
    ) -> TNode_Context {
        let slots_intptr = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(slots),
            )),
        );
        let size = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            slots_intptr,
            PACKED_ELEMENTS,
            Context::kTodoHeaderSize,
        );
        // Create a new closure from the given function info in new space
        let mut function_context = CodeAssembler::UncheckedCast_Context_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::AllocateInNewSpace_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                size,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let mut index: Context_Field = 0;
        match scope_type {
            EVAL_SCOPE => {
                index = Context::EVAL_CONTEXT_MAP_INDEX;
            }
            FUNCTION_SCOPE => {
                index = Context::FUNCTION_CONTEXT_MAP_INDEX;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                index as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Set up the header.
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context(function_context),
            map,
        );
        let min_context_slots = CodeAssembler::IntPtrConstant(
            &raw mut (*this).base.base_CodeAssembler,
            Context::MIN_CONTEXT_SLOTS as isize,
        );
        // TODO(ishell): for now, length also includes MIN_CONTEXT_SLOTS.
        let length = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            slots_intptr,
            min_context_slots,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context(function_context),
            offset_of!(Context, length_) as i32,
            CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, length),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_ScopeInfo(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context(function_context),
            Context::kScopeInfoOffset,
            scope_info,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Context(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context(function_context),
            Context::kPreviousOffset,
            context,
        );
        // Initialize the varrest of the slots to undefined.
        let undefined =
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler));
        if context_mode == context_mode::kHasContextCells {
            let mut offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut offset,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Context::kTodoHeaderSize as isize,
                ),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _offset = rt::guard(&raw mut offset);
            let local_count =
                CodeStubAssembler::LoadScopeInfoContextLocalCount(this as *mut CodeStubAssembler, scope_info);
            let mut extension_field_done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut extension_field_done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _extension_field_done = rt::guard(&raw mut extension_field_done);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::LoadScopeInfoHasExtensionField(
                    this as *mut CodeStubAssembler,
                    scope_info,
                )),
                &raw mut extension_field_done,
                goto_hint::kNone,
            );
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Context(function_context),
                Context::kExtensionOffset,
                undefined,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut offset,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kTaggedSize as isize),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut extension_field_done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut extension_field_done);
            let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[&raw mut offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            {
                rt::large_temp!(t_1, __Cr_function_fn_dc6de);
                CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    local_count,
                    {
                        __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_6f820(
                            t_1.p(),
                            ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419 {
                                this_: this,
                                scope_info: &raw mut scope_info,
                                function_context: &raw mut function_context,
                                offset: &raw mut offset,
                            },
                        );
                        t_1.live()
                    },
                    1,
                    CodeStubAssembler::kLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset)),
                    TNode_WordT::new_IntPtrT(size),
                )),
                &raw mut done,
                goto_hint::kNone,
            );
            // We store another undefined for function variables that are stored in the
            // last slot of the context.
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Context(function_context),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                undefined,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
            function_context
        } else {
            let start_offset = CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                Context::kTodoHeaderSize as isize,
            );
            let vars = ZoneVector_CodeAssemblerVariable_ptr::new(
                0,
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            {
                rt::large_temp!(t_2, __Cr_function_fn_dc6de);
                __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_e4231(
                    t_2.p(),
                    ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447 {
                        this_: this,
                        function_context,
                        undefined,
                    },
                );
                CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    start_offset,
                    size,
                    t_2.live(),
                    kTaggedSize,
                    CodeStubAssembler::kLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
            function_context
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419 {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub scope_info: *mut TNode_ScopeInfo,
    pub function_context: *mut TNode_Context,
    pub offset: *mut TypedCodeAssemblerVariable_IntPtrT,
}

impl ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_419 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let init_value = CodeStubAssembler::GetFunctionContextSlotInitialValue(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).scope_info,
            index,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context(*(*this).function_context),
            TypedCodeAssemblerVariable_IntPtrT::value((*this).offset),
            init_value,
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            (*this).offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value((*this).offset),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, kTaggedSize as isize),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447 {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub function_context: TNode_Context,
    pub undefined: TNode_Object,
}

impl ConstructorBuiltinsAssembler_FastNewFunctionContext_Lambda_447 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context((*this).function_context),
            offset,
            (*this).undefined,
        );
    }
}

impl ConstructorBuiltinsAssembler {
    pub unsafe fn CreateRegExpLiteral(
        this: *mut Self,
        maybe_feedback_vector: TNode_HeapObject,
        slot: TNode_TaggedIndex,
        pattern: TNode_Object,
        flags: TNode_Smi,
        context: TNode_Context,
    ) -> TNode_JSRegExp {
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_31db5.p() }),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        let mut result = rt::room!(TypedCodeAssemblerVariable_JSRegExp);
        TypedCodeAssemblerVariable_JSRegExp::ctor(&raw mut result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let feedback_vector = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_feedback_vector,
                rt::EMPTY.as_ptr(),
            ),
        );
        let literal_site =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::HasBoilerplate(this as *mut CodeStubAssembler, literal_site)),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        let boilerplate =
            CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpBoilerplateDescription_RegExpBoilerplateDescription(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    literal_site,
                    rt::EMPTY.as_ptr(),
                ),
            );
        let new_object = CodeStubAssembler::Allocate(
            this as *mut CodeStubAssembler,
            JSRegExp::Size(),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        // Initialize Object fields.
        let regexp_function =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(CodeStubAssembler::LoadNativeContext(
                        this as *mut CodeStubAssembler,
                        context,
                    )),
                    Context::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(this as *mut CodeStubAssembler, regexp_function),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(this as *mut CodeStubAssembler, new_object, initial_map);
        // Initialize JSReceiver fields.
        CodeStubAssembler::StoreObjectFieldRoot(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        // Initialize JSObject fields.
        CodeStubAssembler::StoreObjectFieldRoot(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSObject, elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        // Initialize JSRegExp fields.
        CodeStubAssembler::StoreTrustedPointerField(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSRegExp, data_) as i32,
            kRegExpDataTrustedPointerTag,
            TNode_ExposedTrustedObject::new_RegExpData(CodeStubAssembler::LoadTrustedPointerFromObject_7_7(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpBoilerplateDescription(boilerplate),
                offset_of!(RegExpBoilerplateDescription, data_) as i32,
            )),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSRegExp, flags_) as i32,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpBoilerplateDescription(boilerplate),
                offset_of!(RegExpBoilerplateDescription, flags_) as i32,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            new_object,
            JSRegExp::kLastIndexOffset,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, JSRegExp::kInitialLastIndexValue),
        );
        TypedCodeAssemblerVariable_JSRegExp::op_assign(
            &raw mut result,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                new_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        TypedCodeAssemblerVariable_JSRegExp::op_assign(
            &raw mut result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_efb6(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kCreateRegExpLiteral,
                    TNode_Object::new_Context(context),
                    maybe_feedback_vector,
                    slot,
                    pattern,
                    flags,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        TypedCodeAssemblerVariable_JSRegExp::value(&raw const result)
    }

    pub unsafe fn CreateShallowArrayLiteral(
        this: *mut Self,
        feedback_vector: TNode_FeedbackVector,
        slot: TNode_TaggedIndex,
        context: TNode_Context,
        allocation_site_mode: AllocationSiteMode,
        call_runtime: *mut CodeAssemblerLabel,
    ) -> TNode_JSArray {
        let maybe_allocation_site =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::HasBoilerplate(
                this as *mut CodeStubAssembler,
                maybe_allocation_site,
            )),
            call_runtime,
            goto_hint::kNone,
        );
        let allocation_site = CodeAssembler_CheckedNode_Object_1::to_TNode_AllocationSite_AllocationSite(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ),
        );
        let boilerplate =
            CodeAssembler_CheckedNode_JSObject_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_JSObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadBoilerplate(this as *mut CodeStubAssembler, allocation_site),
                rt::EMPTY.as_ptr(),
            ));
        if allocation_site_mode as i32 == TRACK_ALLOCATION_SITE as i32 {
            CodeStubAssembler::CloneFastJSArray(
                this as *mut CodeStubAssembler,
                context,
                boilerplate,
                optional_TNode_AllocationSite::new_TNode_AllocationSite_ref_0(allocation_site),
                code_stub_assembler_hole_conversion_mode::kDontConvert,
            )
        } else {
            CodeStubAssembler::CloneFastJSArray(
                this as *mut CodeStubAssembler,
                context,
                boilerplate,
                optional_TNode_AllocationSite::new(nullopt),
                code_stub_assembler_hole_conversion_mode::kDontConvert,
            )
        }
    }

    pub unsafe fn CreateEmptyArrayLiteral(
        this: *mut Self,
        feedback_vector: TNode_FeedbackVector,
        slot: TNode_TaggedIndex,
        context: TNode_Context,
    ) -> TNode_JSArray {
        // Array literals always have a valid AllocationSite to properly track
        // elements transitions.
        let maybe_allocation_site =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let mut allocation_site = rt::room!(TypedCodeAssemblerVariable_AllocationSite);
        TypedCodeAssemblerVariable_AllocationSite::ctor(
            &raw mut allocation_site,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _allocation_site = rt::guard(&raw mut allocation_site);
        let mut create_empty_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut create_empty_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_empty_array = rt::guard(&raw mut create_empty_array);
        let mut initialize_allocation_site = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut initialize_allocation_site,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _initialize_allocation_site = rt::guard(&raw mut initialize_allocation_site);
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
                TNode_MaybeObject::new_Object(maybe_allocation_site),
            )),
            &raw mut initialize_allocation_site,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_AllocationSite::op_assign(
            &raw mut allocation_site,
            CodeAssembler_CheckedNode_Object_1::to_TNode_AllocationSite_AllocationSite(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_allocation_site,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut create_empty_array);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut initialize_allocation_site);
        TypedCodeAssemblerVariable_AllocationSite::op_assign(
            &raw mut allocation_site,
            CodeStubAssembler::CreateAllocationSiteInFeedbackVector(
                this as *mut CodeStubAssembler,
                feedback_vector,
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::TaggedIndexToIntPtr(
                        this as *mut CodeStubAssembler,
                        slot,
                    )),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut create_empty_array);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut create_empty_array);
        let kind = CodeStubAssembler::LoadElementsKind_TNode_AllocationSite(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_AllocationSite::value(&raw const allocation_site),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadJSArrayElementsMap".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6606.p() }),
            ),
        );
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap_TNode_Int32T(
            this as *mut CodeStubAssembler,
            kind,
            native_context,
        );
        let zero_intptr = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0);
        let zero = CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Allocate JSArray".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f3546.p() }),
            ),
        );
        let result = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__909cd(
            this as *mut CodeStubAssembler,
            GetInitialFastElementsKind(),
            array_map,
            zero_intptr,
            zero,
            optional_TNode_AllocationSite::new(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::ElementsKindEqual_TNode_Int32T(
                this as *mut CodeStubAssembler,
                kind,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TERMINAL_FAST_ELEMENTS_KIND as i32,
                ),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        CodeStubAssembler::RecordAllocationSiteInCache(
            this as *mut CodeStubAssembler,
            result,
            TypedCodeAssemblerVariable_AllocationSite::value(&raw const allocation_site),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        result
    }

    pub unsafe fn CreateShallowObjectLiteral_TNode_FeedbackVector(
        this: *mut Self,
        feedback_vector: TNode_FeedbackVector,
        slot: TNode_TaggedIndex,
        call_runtime: *mut CodeAssemblerLabel,
    ) -> TNode_HeapObject {
        let maybe_allocation_site =
            CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_TaggedIndex(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::HasBoilerplate(
                this as *mut CodeStubAssembler,
                maybe_allocation_site,
            )),
            call_runtime,
            goto_hint::kNone,
        );
        let allocation_site = CodeAssembler_CheckedNode_Object_1::to_TNode_AllocationSite_AllocationSite(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ),
        );
        let boilerplate = CodeStubAssembler::LoadBoilerplate(this as *mut CodeStubAssembler, allocation_site);
        Self::CreateShallowObjectLiteral(this, boilerplate, call_runtime, false)
    }

    pub unsafe fn CreateShallowObjectLiteral(
        this: *mut Self,
        boilerplate: TNode_JSObject,
        call_runtime: *mut CodeAssemblerLabel,
        bailout_if_dictionary_properties: bool,
    ) -> TNode_HeapObject {
        let boilerplate_map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSObject(boilerplate));
        let mut var_properties = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor(&raw mut var_properties, &raw mut (*this).base.base_CodeAssembler);
        let _var_properties = rt::guard(&raw mut var_properties);
        {
            let bit_field_3 = CodeStubAssembler::LoadMapBitField3(this as *mut CodeStubAssembler, boilerplate_map);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_24_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(bit_field_3),
                )),
                call_runtime,
                goto_hint::kNone,
            );
            // Directly copy over the property store for dict-mode boilerplates.
            let mut if_dictionary = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_dictionary,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_dictionary = rt::guard(&raw mut if_dictionary);
            let mut if_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast = rt::guard(&raw mut if_fast);
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(&raw mut done);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_21_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(bit_field_3),
                )),
                &raw mut if_dictionary,
                &raw mut if_fast,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_dictionary);
            if bailout_if_dictionary_properties {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_runtime);
            } else {
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"Copy dictionary properties".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_5e3b6.p(),
                        }),
                    ),
                );
                TypedCodeAssemblerVariable_HeapObject::op_assign(
                    &raw mut var_properties,
                    TNode_HeapObject::new_NameDictionary(CodeStubAssembler::CopyNameDictionary(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                            &mut CodeAssembler::Cast_HeapObject(
                                &raw mut (*this).base.base_CodeAssembler,
                                CodeStubAssembler::LoadSlowProperties(
                                    this as *mut CodeStubAssembler,
                                    TNode_JSReceiver::new_JSObject(boilerplate),
                                ),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        call_runtime,
                    )),
                );
                // Slow objects have no in-object properties.
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
            // TODO(cbruni): support copying out-of-object properties.
            // (CreateObjectFromSlowBoilerplate needs to handle them, too.)
            let boilerplate_properties = CodeStubAssembler::LoadFastProperties(
                this as *mut CodeStubAssembler,
                TNode_JSReceiver::new_JSObject(boilerplate),
                false,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(boilerplate_properties),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2bf8d.p() }),
                )),
                call_runtime,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut var_properties,
                TNode_HeapObject::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        }
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArrayBase);
        TypedCodeAssemblerVariable_FixedArrayBase::ctor(
            &raw mut var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(&raw mut var_elements);
        {
            // Copy the elements backing store, assuming that it's flat.
            let mut if_empty_fixed_array = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_empty_fixed_array,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_empty_fixed_array = rt::guard(&raw mut if_empty_fixed_array);
            let mut if_copy_elements = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_copy_elements,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_copy_elements = rt::guard(&raw mut if_copy_elements);
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_2 = rt::guard(&raw mut done);
            let boilerplate_elements = CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, boilerplate);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_FixedArrayBase(boilerplate_elements),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3945e.p() }),
                )),
                &raw mut if_empty_fixed_array,
                &raw mut if_copy_elements,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_empty_fixed_array);
            TypedCodeAssemblerVariable_FixedArrayBase::op_assign(&raw mut var_elements, boilerplate_elements);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_copy_elements);
            let flags: CodeStubAssembler_ExtractFixedArrayFlag =
                code_stub_assembler_extract_fixed_array_flag::kAllFixedArrays;
            TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
                &raw mut var_elements,
                CodeStubAssembler::CloneFixedArray(
                    this as *mut CodeStubAssembler,
                    boilerplate_elements,
                    Flags_ExtractFixedArrayFlag_i32::new_ExtractFixedArrayFlag(flags),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        }
        // Ensure new-space allocation for a fresh JSObject so we can skip write
        // barriers when copying all object fields.
        let instance_size = CodeStubAssembler::TimesTaggedSize_TNode_IntPtrT(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadMapInstanceSizeInWords(this as *mut CodeStubAssembler, boilerplate_map),
        );
        let copy = CodeAssembler::UncheckedCast_HeapObject_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::AllocateInNewSpace_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                instance_size,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Initialize Literal Copy".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27c50.p() }),
            ),
        );
        // Initialize Object fields.
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(this as *mut CodeStubAssembler, copy, boilerplate_map);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_HeapObject(
            this as *mut CodeStubAssembler,
            copy,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            TypedCodeAssemblerVariable_HeapObject::value(&raw const var_properties),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_FixedArrayBase(
            this as *mut CodeStubAssembler,
            copy,
            offset_of!(JSObject, elements_) as i32,
            TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
        );
        {
            // Copy over in-object properties.
            let mut continue_with_write_barrier = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_with_write_barrier,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_with_write_barrier = rt::guard(&raw mut continue_with_write_barrier);
            let mut done_init = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut done_init,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_init = rt::guard(&raw mut done_init);
            let mut offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut offset,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, JSObject::kHeaderSize as isize),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _offset = rt::guard(&raw mut offset);
            {
                CodeAssembler::Comment(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"Copy in-object properties fast".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_35f67.p(),
                        }),
                    ),
                );
                let mut continue_fast = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut continue_fast,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut offset as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _continue_fast = rt::guard(&raw mut continue_fast);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset)),
                        TNode_WordT::new_IntPtrT(instance_size),
                    )),
                    &raw mut done_init,
                    &raw mut continue_fast,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_fast);
                let field = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSObject(boilerplate),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                );
                let mut store_field = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut store_field,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _store_field = rt::guard(&raw mut store_field);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(field),
                    )),
                    &raw mut store_field,
                    goto_hint::kNone,
                );
                // TODO(leszeks): Read the field descriptor to decide if this heap
                // number is mutable or not.
                let field_map = CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            field,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsHeapNumberMap(
                        this as *mut CodeStubAssembler,
                        TNode_Object::new_Map(field_map),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_a6011.p(),
                        }),
                    )),
                    &raw mut continue_with_write_barrier,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUninitializedHeapNumberMap(
                        this as *mut CodeStubAssembler,
                        TNode_Object::new_Map(field_map),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_d74ce.p(),
                        }),
                    )),
                    &raw mut continue_with_write_barrier,
                    goto_hint::kNone,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut store_field);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store_field);
                CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    copy,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                    field,
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kTaggedSize as isize),
                    ),
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::WordNotEqual(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset)),
                        TNode_WordT::new_IntPtrT(instance_size),
                    )),
                    &raw mut continue_fast,
                    &raw mut done_init,
                    branch_hint::kNone,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut continue_with_write_barrier);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"Copy in-object properties slow".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0258f.p() }),
                ),
            );
            {
                rt::large_temp!(t_1, __Cr_function_fn_dc6de);
                CodeStubAssembler::BuildFastLoop_IntPtrT(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                    instance_size,
                    {
                        __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_2dce2(
                            t_1.p(),
                            ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda {
                                this_: this,
                                boilerplate,
                                copy,
                            },
                        );
                        t_1.live()
                    },
                    kTaggedSize,
                    CodeStubAssembler::kLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
            Self::CopyMutableHeapNumbersInObject(
                this,
                copy,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const offset),
                instance_size,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done_init);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_init);
        }
        copy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub boilerplate: TNode_JSObject,
    pub copy: TNode_HeapObject,
}

impl ConstructorBuiltinsAssembler_CreateShallowObjectLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        // TODO(ishell): value decompression is not necessary here.
        let field = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject((*this).boilerplate),
            offset,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
            field,
        );
    }
}

impl ConstructorBuiltinsAssembler {
    // Used by the CreateEmptyObjectLiteral bytecode and the Object constructor.
    pub unsafe fn CreateEmptyObjectLiteral(this: *mut Self, context: TNode_Context) -> TNode_JSObject {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = CodeStubAssembler::LoadObjectFunctionInitialMap(this as *mut CodeStubAssembler, native_context);
        // Ensure that slack tracking is disabled for the map.
        let empty_fixed_array = TNode_FixedArray::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
            this as *mut CodeStubAssembler,
        ));
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            map,
            optional_TNode_HeapObject::new_TNode_FixedArray_ref_0(empty_fixed_array),
            optional_TNode_FixedArray::new_TNode_FixedArray_ref_0(empty_fixed_array),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        result
    }

    pub unsafe fn CopyMutableHeapNumbersInObject(
        this: *mut Self,
        copy: TNode_HeapObject,
        start_offset: TNode_IntPtrT,
        end_offset: TNode_IntPtrT,
    ) {
        // Iterate over all object properties of a freshly copied object and
        // duplicate mutable heap numbers.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Copy mutable HeapNumber values".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e452.p() }),
            ),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_bede0(
                t_1.p(),
                ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda { this_: this, copy },
            );
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                this as *mut CodeStubAssembler,
                start_offset,
                end_offset,
                t_1.live(),
                kTaggedSize,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub copy: TNode_HeapObject,
}

impl ConstructorBuiltinsAssembler_CopyMutableHeapNumbersInObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        let field = CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
        );
        let mut copy_heap_number = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut copy_heap_number,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _copy_heap_number = rt::guard(&raw mut copy_heap_number);
        let mut copy_uninitialized_heap_number = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut copy_uninitialized_heap_number,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _copy_uninitialized_heap_number = rt::guard(&raw mut copy_uninitialized_heap_number);
        let mut continue_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut continue_loop,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _continue_loop = rt::guard(&raw mut continue_loop);
        // We only have to clone complex field values.
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(field),
            )),
            &raw mut continue_loop,
            goto_hint::kNone,
        );
        // TODO(leszeks): Read the field descriptor to decide if this heap
        // number is mutable or not.
        let field_map = CodeStubAssembler::LoadMap(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                field,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsHeapNumberMap(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_Object::new_Map(field_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_61386.p() }),
            )),
            &raw mut copy_heap_number,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUninitializedHeapNumberMap(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_Object::new_Map(field_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9350.p() }),
            )),
            &raw mut copy_uninitialized_heap_number,
            &raw mut continue_loop,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut copy_heap_number);
        let double_value = CodeStubAssembler::LoadHeapNumberValue(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                field,
                rt::EMPTY.as_ptr(),
            )),
        );
        let heap_number =
            CodeStubAssembler::AllocateHeapNumberWithValue((*this).this_ as *mut CodeStubAssembler, double_value);
        CodeStubAssembler::StoreObjectField_TNode_HeapObject_TNode_IntPtrT_TNode_Object(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
            TNode_Object::new_HeapNumber(heap_number),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, &raw mut continue_loop);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut copy_uninitialized_heap_number);
        let heap_number = CodeStubAssembler::AllocateUninitializedHeapNumber((*this).this_ as *mut CodeStubAssembler);
        CodeStubAssembler::StoreObjectField_TNode_HeapObject_TNode_IntPtrT_TNode_Object(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
            TNode_Object::new_UninitializedHeapNumber(heap_number),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, &raw mut continue_loop);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut continue_loop);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ConstructorBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructorBuiltinsAssembler) { ConstructorBuiltinsAssembler::dtor(this) }
}

impl ConstructorBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}
