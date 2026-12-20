// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-constructor-gen.cc, src/builtins/builtins-constructor-gen.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_2, function_91};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_13, BitFieldBool21, BitFieldBool24, BitFieldU32_13_5};
use crate::src::base::flags::{Flags, FlagsPropertyHandlerFlags};
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::{CallOrConstructMode, ForwardWhichFrame, Generate};
use crate::src::builtins::builtins_call_gen::CallOrConstructBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_1053_VALUE, SOURCE_LOCATION_IMPL_1068_VALUE,
    SOURCE_LOCATION_IMPL_1086_VALUE, SOURCE_LOCATION_IMPL_1101_VALUE, SOURCE_LOCATION_IMPL_113_VALUE,
    SOURCE_LOCATION_IMPL_1182_VALUE, SOURCE_LOCATION_IMPL_1209_VALUE, SOURCE_LOCATION_IMPL_1245_VALUE,
    SOURCE_LOCATION_IMPL_1251_VALUE, SOURCE_LOCATION_IMPL_1272_VALUE, SOURCE_LOCATION_IMPL_1284_VALUE,
    SOURCE_LOCATION_IMPL_1392_VALUE, SOURCE_LOCATION_IMPL_1445_VALUE, SOURCE_LOCATION_IMPL_1458_VALUE,
    SOURCE_LOCATION_IMPL_1493_VALUE, SOURCE_LOCATION_IMPL_1526_VALUE, SOURCE_LOCATION_IMPL_1545_VALUE,
    SOURCE_LOCATION_IMPL_1552_VALUE, SOURCE_LOCATION_IMPL_1568_VALUE, SOURCE_LOCATION_IMPL_1674_VALUE,
    SOURCE_LOCATION_IMPL_1703_VALUE, SOURCE_LOCATION_IMPL_173_VALUE, SOURCE_LOCATION_IMPL_1790_VALUE,
    SOURCE_LOCATION_IMPL_17_VALUE, SOURCE_LOCATION_IMPL_1820_VALUE, SOURCE_LOCATION_IMPL_1857_VALUE,
    SOURCE_LOCATION_IMPL_1896_VALUE, SOURCE_LOCATION_IMPL_1927_VALUE, SOURCE_LOCATION_IMPL_1953_VALUE,
    SOURCE_LOCATION_IMPL_1961_VALUE, SOURCE_LOCATION_IMPL_199_VALUE, SOURCE_LOCATION_IMPL_250_VALUE,
    SOURCE_LOCATION_IMPL_326_VALUE, SOURCE_LOCATION_IMPL_335_VALUE, SOURCE_LOCATION_IMPL_336_VALUE,
    SOURCE_LOCATION_IMPL_382_VALUE, SOURCE_LOCATION_IMPL_516_VALUE, SOURCE_LOCATION_IMPL_599_VALUE,
    SOURCE_LOCATION_IMPL_613_VALUE, SOURCE_LOCATION_IMPL_648_VALUE, SOURCE_LOCATION_IMPL_662_VALUE,
    SOURCE_LOCATION_IMPL_678_VALUE, SOURCE_LOCATION_IMPL_688_VALUE, SOURCE_LOCATION_IMPL_70_VALUE,
    SOURCE_LOCATION_IMPL_711_VALUE, SOURCE_LOCATION_IMPL_891_VALUE, SOURCE_LOCATION_IMPL_893_VALUE,
    SOURCE_LOCATION_IMPL_934_VALUE, SOURCE_LOCATION_IMPL_953_VALUE, SOURCE_LOCATION_IMPL_994_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE,
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubAssembler, HoleConversionMode, IndexAdvanceMode, SlackTrackingMode,
    extract_fixed_array_flag,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2, bind_4};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_30, ConstructBaselineDescriptorParameterIndices,
    ConstructForwardAllArgsBaselineDescriptorParameterIndices,
    ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices, ConstructWithArrayLikeDescriptorParameterIndices,
    ConstructWithFeedbackDescriptorParameterIndices, ConstructWithSpreadBaselineDescriptorParameterIndices,
    ConstructWithSpreadDescriptorParameterIndices, ConstructWithSpreadWithFeedbackDescriptorParameterIndices,
    FastNewObjectDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, JSDispatchHandleT, MACHINE_REPRESENTATION_OF_VALUE_2,
    MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf, TNode, TNodeFeedbackVector,
    TNodeUndefinedFeedbackVector, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    AllocationSiteMode, BranchHint, ContextMode, GotoHint, MAX_REGULAR_HEAP_OBJECT_SIZE, ScopeType, TAGGED_SIZE,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, MessageWithSourceLocation, Parameter, TypedCodeAssemblerVariable, cast_2,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::{ElementsKind, get_initial_fast_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::literal_objects::RegExpBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionMapTheHole, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::REGEXP_DATA_TRUSTED_POINTER_TAG;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl ConstructorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for ConstructorBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructorBuiltinsAssembler) { ConstructorBuiltinsAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ConstructVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructVarargs(masm, builtin::Construct);
    }

    pub unsafe fn ConstructForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(masm, CallOrConstructMode::Construct, builtin::Construct);
    }

    pub unsafe fn ConstructFunctionForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(masm, CallOrConstructMode::Construct, builtin::ConstructFunction);
    }

    pub unsafe fn InterpreterForwardAllArgsThenConstruct(masm: *mut MacroAssembler) {
        Self::ConstructForwardAllArgsImpl(masm, ForwardWhichFrame::ParentFrame);
    }

    pub unsafe fn ConstructForwardAllArgs(masm: *mut MacroAssembler) {
        Self::ConstructForwardAllArgsImpl(masm, ForwardWhichFrame::CurrentFrame);
    }

    pub unsafe fn Construct_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Construct_Baseline".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            54,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::Construct_Baseline);
        ConstructBaselineAssembler::generate_construct_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructBaselineAssembler {
    pub unsafe fn generate_construct_baseline_impl(this: *mut Self) {
        let target = Self::parameter(
            this,
            ConstructBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_70_VALUE.p() }),
        );
        let new_target = Self::parameter(
            this,
            ConstructBaselineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_893_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            ConstructBaselineDescriptorParameterIndices::ActualArgumentsCount,
        );
        let slot = Self::unchecked_parameter::<UintPtrT>(this, ConstructBaselineDescriptorParameterIndices::Slot);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNodeUndefinedFeedbackVector>);
            function_2::<TNode<Context>>::construct::<ConstructBaselineAssemblerGenerateConstructBaselineImplClosure>(
                t.p(),
                ConstructBaselineAssemblerGenerateConstructBaselineImplClosure { this_: this },
            );
            CallOrConstructBuiltinsAssembler::build_construct(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                argc,
                t.live(),
                {
                    function_2::<TNodeUndefinedFeedbackVector>::construct::<
                        ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2,
                    >(
                        t_2.p(), ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                slot,
                UpdateFeedbackMode::GuaranteedFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructBaselineAssemblerGenerateConstructBaselineImplClosure {
    pub this_: *mut ConstructBaselineAssembler,
}

impl ConstructBaselineAssemblerGenerateConstructBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2 {
    pub this_: *mut ConstructBaselineAssembler,
}

impl ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_from_baseline(&raw mut (*(*this).this_).base.base)
    }
}

impl ConstructBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ConstructBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeAssembler::parameter_js_any(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: ConstructBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructBaselineAssembler) { ConstructBaselineAssembler::destroy(this) }
}

impl Call<TNode<Context>, 0> for ConstructBaselineAssemblerGenerateConstructBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        ConstructBaselineAssemblerGenerateConstructBaselineImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        ConstructBaselineAssemblerGenerateConstructBaselineImplClosure_2::call(this)
    }
}

impl Generate {
    pub unsafe fn Construct_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Construct_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            66,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::Construct_WithFeedback);
        ConstructWithFeedbackAssembler::generate_construct_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructWithFeedbackAssembler {
    pub unsafe fn generate_construct_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1568_VALUE.p() }),
        );
        let new_target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithFeedbackDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1674_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            ConstructWithFeedbackDescriptorParameterIndices::ActualArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            ConstructWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1245_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            ConstructWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1392_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter::<UintPtrT>(this, ConstructWithFeedbackDescriptorParameterIndices::Slot);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNodeUndefinedFeedbackVector>);
            function_2::<TNode<Context>>::construct::<
                ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure,
            >(t.p(), ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure { context });
            CallOrConstructBuiltinsAssembler::build_construct(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                argc,
                t.live(),
                {
                    function_2::<TNodeUndefinedFeedbackVector>::construct::<
                        ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2,
                    >(
                        t_2.p(),
                        ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2 { feedback_vector },
                    );
                    t_2.live()
                },
                slot,
                UpdateFeedbackMode::OptionalFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure {
    pub context: TNode<Context>,
}

impl ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2 {
    pub feedback_vector: TNode<FeedbackVector>,
}

impl ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { (*this).feedback_vector }
}

impl ConstructWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithFeedbackAssembler) { ConstructWithFeedbackAssembler::destroy(this) }
}

impl Call<TNode<Context>, 0> for ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        ConstructWithFeedbackAssemblerGenerateConstructWithFeedbackImplClosure_2::call(this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn build_construct(
        this: *mut Self,
        target: TNode<UnionHeapNumberBigInt>,
        new_target: TNode<UnionHeapNumberBigInt>,
        argc: TNode<Int32T>,
        context: *const function_2<TNode<Context>>,
        feedback_vector: *const function_2<TNodeUndefinedFeedbackVector>,
        slot: TNode<UintPtrT>,
        mode: UpdateFeedbackMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_construct_generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_construct_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let eager_context = function_2::<TNode<Context>>::call(context);
        // TODO(42200059): Propagate TaggedIndex usage.
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            eager_context,
            target,
            new_target,
            TNodeFeedbackVector::from_t_node_undefined_union(function_2::<TNodeUndefinedFeedbackVector>::call(
                feedback_vector,
            )),
            CodeStubAssembler::int_ptr_to_tagged_index(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(slot),
                ),
            ),
            mode,
            if_construct_generic,
            if_construct_array,
            allocation_site,
        );
        bind!(this, if_construct_generic);
        CodeAssembler::tail_call_builtin_t_node_t_node::<UnionHeapNumberBigInt, UnionHeapNumberBigInt, Int32T>(
            &raw mut (*this).base.base_code_assembler,
            builtin::Construct,
            TNode::<Object>::from_t_node_context(eager_context),
            target,
            new_target,
            argc,
        );
        bind!(this, if_construct_array);
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, UnionHeapNumberBigInt, Int32T, AllocationSite>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ArrayConstructorImpl,
            TNode::<Object>::from_t_node_context(eager_context),
            target,
            new_target,
            argc,
            TypedCodeAssemblerVariable::<AllocationSite>::value(allocation_site),
        );
    }
}

impl Generate {
    pub unsafe fn ConstructWithArrayLike(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructWithArrayLikeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructWithArrayLike".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            102,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ConstructWithArrayLike);
        ConstructWithArrayLikeAssembler::generate_construct_with_array_like_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithArrayLikeAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructWithArrayLikeAssembler {
    pub unsafe fn generate_construct_with_array_like_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithArrayLikeDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_199_VALUE.p() }),
        );
        let new_target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithArrayLikeDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1790_VALUE.p() }),
        );
        let arguments_list = Self::parameter::<Object>(
            this,
            ConstructWithArrayLikeDescriptorParameterIndices::ArgumentsList,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_516_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ConstructWithArrayLikeDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_613_VALUE.p() }),
        );
        CallOrConstructBuiltinsAssembler::call_or_construct_with_array_like(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithArrayLikeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ConstructWithArrayLikeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithArrayLikeAssembler) { ConstructWithArrayLikeAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ConstructWithSpread(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructWithSpreadAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructWithSpread".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            110,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ConstructWithSpread);
        ConstructWithSpreadAssembler::generate_construct_with_spread_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructWithSpreadAssembler {
    pub unsafe fn generate_construct_with_spread_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithSpreadDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1857_VALUE.p() }),
        );
        let new_target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithSpreadDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1209_VALUE.p() }),
        );
        let spread = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithSpreadDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_711_VALUE.p() }),
        );
        let args_count =
            Self::unchecked_parameter(this, ConstructWithSpreadDescriptorParameterIndices::ActualArgumentsCount);
        let context = Self::parameter::<Context>(
            this,
            ConstructWithSpreadDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1820_VALUE.p() }),
        );
        CallOrConstructBuiltinsAssembler::call_or_construct_with_spread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithSpreadDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ConstructWithSpreadDescriptorParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadAssembler) { ConstructWithSpreadAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ConstructWithSpread_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructWithSpreadBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructWithSpread_Baseline".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            120,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ConstructWithSpread_Baseline);
        ConstructWithSpreadBaselineAssembler::generate_construct_with_spread_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructWithSpreadBaselineAssembler {
    pub unsafe fn generate_construct_with_spread_baseline_impl(this: *mut Self) {
        let target = Self::parameter(
            this,
            ConstructWithSpreadBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1101_VALUE.p() }),
        );
        let new_target = Self::parameter(
            this,
            ConstructWithSpreadBaselineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1053_VALUE.p() }),
        );
        let spread = Self::parameter(
            this,
            ConstructWithSpreadBaselineDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_336_VALUE.p() }),
        );
        let args_count = Self::unchecked_parameter::<Int32T>(
            this,
            ConstructWithSpreadBaselineDescriptorParameterIndices::ActualArgumentsCount,
        );
        let slot =
            Self::unchecked_parameter::<TaggedIndex>(this, ConstructWithSpreadBaselineDescriptorParameterIndices::Slot);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNodeUndefinedFeedbackVector>);
            function_2::<TNode<Context>>::construct::<
                ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure,
            >(
                t.p(),
                ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure { this_: this },
            );
            CallOrConstructBuiltinsAssembler::build_construct_with_spread(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                spread,
                args_count,
                t.live(),
                {
                    function_2::<TNodeUndefinedFeedbackVector>::construct::<
                        ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2,
                    >(
                        t_2.p(),
                        ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2 {
                            this_: this,
                        },
                    );
                    t_2.live()
                },
                slot,
                UpdateFeedbackMode::GuaranteedFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure {
    pub this_: *mut ConstructWithSpreadBaselineAssembler,
}

impl ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2 {
    pub this_: *mut ConstructWithSpreadBaselineAssembler,
}

impl ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_from_baseline(&raw mut (*(*this).this_).base.base)
    }
}

impl ConstructWithSpreadBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ConstructWithSpreadBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeAssembler::parameter_js_any(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithSpreadBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructWithSpreadBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadBaselineAssembler) {
        ConstructWithSpreadBaselineAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0> for ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0>
    for ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        ConstructWithSpreadBaselineAssemblerGenerateConstructWithSpreadBaselineImplClosure_2::call(this)
    }
}

impl Generate {
    pub unsafe fn ConstructWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructWithSpreadWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructWithSpread_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            134,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ConstructWithSpread_WithFeedback,
        );
        ConstructWithSpreadWithFeedbackAssembler::generate_construct_with_spread_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructWithSpreadWithFeedbackAssembler {
    pub unsafe fn generate_construct_with_spread_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1458_VALUE.p() }),
        );
        let new_target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1552_VALUE.p() }),
        );
        let spread = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_326_VALUE.p() }),
        );
        let args_count = Self::unchecked_parameter::<Int32T>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::ActualArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_994_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_678_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter::<TaggedIndex>(
            this,
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Slot,
        );
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNodeUndefinedFeedbackVector>);
            function_2::<TNode<Context>>::construct::<
                ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure,
            >(
                t.p(),
                ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure { context },
            );
            CallOrConstructBuiltinsAssembler::build_construct_with_spread(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                spread,
                args_count,
                t.live(),
                {
                    function_2::<TNodeUndefinedFeedbackVector>::construct::<
                        ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2,
                    >(
                        t_2.p(),
                        ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2 {
                            feedback_vector,
                        },
                    );
                    t_2.live()
                },
                slot,
                UpdateFeedbackMode::GuaranteedFeedback,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure {
    pub context: TNode<Context>,
}

impl ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2 {
    pub feedback_vector: TNode<FeedbackVector>,
}

impl ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { (*this).feedback_vector }
}

impl ConstructWithSpreadWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithSpreadWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: ConstructWithSpreadWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructWithSpreadWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadWithFeedbackAssembler) {
        ConstructWithSpreadWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0>
    for ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0>
    for ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        ConstructWithSpreadWithFeedbackAssemblerGenerateConstructWithSpreadWithFeedbackImplClosure_2::call(this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn build_construct_with_spread(
        this: *mut Self,
        target: TNode<UnionHeapNumberBigInt>,
        new_target: TNode<UnionHeapNumberBigInt>,
        spread: TNode<UnionHeapNumberBigInt>,
        argc: TNode<Int32T>,
        context: *const function_2<TNode<Context>>,
        feedback_vector: *const function_2<TNodeUndefinedFeedbackVector>,
        slot: TNode<TaggedIndex>,
        mode: UpdateFeedbackMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_construct_generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_construct_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let eager_context = function_2::<TNode<Context>>::call(context);
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            eager_context,
            target,
            new_target,
            TNodeFeedbackVector::from_t_node_undefined_union(function_2::<TNodeUndefinedFeedbackVector>::call(
                feedback_vector,
            )),
            slot,
            UpdateFeedbackMode::GuaranteedFeedback,
            if_construct_generic,
            if_construct_array,
            allocation_site,
        );
        bind!(this, if_construct_array);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_construct_generic); // Not implemented.
        bind!(this, if_construct_generic);
        Self::call_or_construct_with_spread(
            this,
            target,
            optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
            spread,
            argc,
            eager_context,
        );
    }
}

impl Generate {
    pub unsafe fn ConstructForwardAllArgs_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructForwardAllArgsBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructForwardAllArgs_Baseline".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            170,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ConstructForwardAllArgs_Baseline,
        );
        ConstructForwardAllArgsBaselineAssembler::generate_construct_forward_all_args_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructForwardAllArgsBaselineAssembler {
    pub unsafe fn generate_construct_forward_all_args_baseline_impl(this: *mut Self) {
        let target = Self::parameter(
            this,
            ConstructForwardAllArgsBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1182_VALUE.p() }),
        );
        let new_target = Self::parameter(
            this,
            ConstructForwardAllArgsBaselineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_599_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, ConstructForwardAllArgsBaselineDescriptorParameterIndices::Slot);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNodeUndefinedFeedbackVector>);
            function_2::<TNode<Context>>::construct::<
                ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure,
            >(
                t.p(),
                ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure {
                    this_: this,
                },
            );
            CallOrConstructBuiltinsAssembler::build_construct_forward_all_args(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                t.live(),
                {
                    function_2::<TNodeUndefinedFeedbackVector>::construct::<
                        ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2,
                    >(
                        t_2.p(),
                        ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2 {
                            this_: this,
                        },
                    );
                    t_2.live()
                },
                slot,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure {
    pub this_: *mut ConstructForwardAllArgsBaselineAssembler,
}

impl ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2 {
    pub this_: *mut ConstructForwardAllArgsBaselineAssembler,
}

impl ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_from_baseline(&raw mut (*(*this).this_).base.base)
    }
}

impl ConstructForwardAllArgsBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ConstructForwardAllArgsBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeAssembler::parameter_js_any(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ConstructForwardAllArgsBaselineDescriptorParameterIndices,
    ) -> TNode<TaggedIndex> {
        CodeAssembler::unchecked_parameter::<TaggedIndex>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructForwardAllArgsBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsBaselineAssembler) {
        ConstructForwardAllArgsBaselineAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0>
    for ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0>
    for ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        ConstructForwardAllArgsBaselineAssemblerGenerateConstructForwardAllArgsBaselineImplClosure_2::call(this)
    }
}

impl Generate {
    pub unsafe fn ConstructForwardAllArgs_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructForwardAllArgsWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructForwardAllArgs_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            181,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ConstructForwardAllArgs_WithFeedback,
        );
        ConstructForwardAllArgsWithFeedbackAssembler::generate_construct_forward_all_args_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl ConstructForwardAllArgsWithFeedbackAssembler {
    pub unsafe fn generate_construct_forward_all_args_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1086_VALUE.p() }),
        );
        let new_target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1068_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Slot);
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1526_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNodeUndefinedFeedbackVector>);
            function_2::<TNode<Context>>::construct::<
                ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure,
            >(
                t.p(),
                ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure {
                    context,
                },
            );
            CallOrConstructBuiltinsAssembler::build_construct_forward_all_args(
                this as *mut CallOrConstructBuiltinsAssembler,
                target,
                new_target,
                t.live(),
                {
                    function_2::<TNodeUndefinedFeedbackVector>::construct::<ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2>(t_2.p(), ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2 { feedback_vector });
                    t_2.live()
                },
                slot,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure {
    pub context: TNode<Context>,
}

impl ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2 {
    pub feedback_vector: TNode<FeedbackVector>,
}

impl ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { (*this).feedback_vector }
}

impl ConstructForwardAllArgsWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices,
    ) -> TNode<TaggedIndex> {
        CodeAssembler::unchecked_parameter::<TaggedIndex>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructForwardAllArgsWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsWithFeedbackAssembler) {
        ConstructForwardAllArgsWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0>
    for ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0>
    for ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        ConstructForwardAllArgsWithFeedbackAssemblerGenerateConstructForwardAllArgsWithFeedbackImplClosure_2::call(this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn build_construct_forward_all_args(
        this: *mut Self,
        target: TNode<UnionHeapNumberBigInt>,
        new_target: TNode<UnionHeapNumberBigInt>,
        context: *const function_2<TNode<Context>>,
        feedback_vector: *const function_2<TNodeUndefinedFeedbackVector>,
        slot: TNode<TaggedIndex>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let eager_context = function_2::<TNode<Context>>::call(context);
        rt::object!(
            construct = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            eager_context,
            target,
            new_target,
            TNodeFeedbackVector::from_t_node_undefined_union(function_2::<TNodeUndefinedFeedbackVector>::call(
                feedback_vector,
            )),
            slot,
            UpdateFeedbackMode::GuaranteedFeedback,
            construct,
            construct,
            allocation_site,
        );
        bind!(this, construct);
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ConstructForwardAllArgs,
            TNode::<Object>::from_t_node_context(eager_context),
            target,
            new_target,
        );
    }
}

impl Generate {
    pub unsafe fn FastNewClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = FastNewClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FastNewClosure".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            211,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::FastNewClosure);
        FastNewClosureAssembler::generate_fast_new_closure_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureAssembler {
    pub base: ConstructorBuiltinsAssembler,
}

impl FastNewClosureAssembler {
    pub unsafe fn generate_fast_new_closure_impl(this: *mut Self) {
        let shared_function_info = Self::parameter::<SharedFunctionInfo>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_30::SharedFunctionInfo,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_648_VALUE.p() }),
        );
        let feedback_cell = Self::parameter::<FeedbackCell>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_30::FeedbackCell,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_250_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_30::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1545_VALUE.p() }),
        );
        // Bump the closure counter encoded in the {feedback_cell}s map.
        {
            let feedback_cell_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_feedback_cell(feedback_cell),
            );
            rt::object!(
                no_closures = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                one_closure = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                cell_done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_no_closures_cell_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(feedback_cell_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1703_VALUE.p() }),
                )),
                no_closures,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_one_closure_cell_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(feedback_cell_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_688_VALUE.p() }),
                )),
                one_closure,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, cell_done);
            bind_2!(this, no_closures);
            CodeStubAssembler::store_map_no_write_barrier(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_feedback_cell(feedback_cell),
                RootIndex::OneClosureCellMap,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, cell_done);
            bind_2!(this, one_closure);
            // The transition from one to many closures under leap tiering requires
            // making sure that the dispatch_handle's code isn't context specialized for
            // the single closure. This is handled in the runtime.
            //
            // TODO(leszeks): We could fast path this for the case where the dispatch
            // handle either doesn't contain any code, or that code isn't context
            // specialized.
            CodeAssembler::tail_call_runtime::<SharedFunctionInfo, FeedbackCell>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::NewClosure,
                TNode::<Object>::from_t_node_context(context),
                shared_function_info,
                feedback_cell,
            );
            bind_2!(this, cell_done);
        }
        // The calculation of |function_map_index| must be in sync with
        // SharedFunctionInfo::function_map_index().
        let flags = CodeStubAssembler::load_object_field_uint32_t(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_shared_function_info(shared_function_info),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let function_map_index = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int_ptr_add_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                    u32,
                    13,
                    5,
                    u32,
                    { BIT_FIELD_SHIFT_13 },
                    { BitFieldU32_13_5::MASK_U32 },
                >(
                    &raw mut (*this).base.base,
                    TNode::<Word32T>::from_t_node_uint32_t(flags),
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    Context::FIRST_FUNCTION_MAP_INDEX as isize,
                )),
            ),
        );
        // Get the function map in the current native context and set that
        // as the map of the allocated object.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let function_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    function_map_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Create a new closure from the given function info in new space
        let instance_size_in_bytes = CodeStubAssembler::times_tagged_size(
            &raw mut (*this).base.base,
            CodeStubAssembler::load_map_instance_size_in_words(&raw mut (*this).base.base, function_map),
        );
        let result = CodeStubAssembler::allocate(
            &raw mut (*this).base.base,
            instance_size_in_bytes,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(&raw mut (*this).base.base, result, function_map);
        CodeStubAssembler::initialize_js_object_body_no_slack_tracking(
            &raw mut (*this).base.base,
            result,
            function_map,
            instance_size_in_bytes,
            JSFunctionWithoutPrototype::MIN_SIZE,
        );
        // Initialize the rest of the function.
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSObject, elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        {
            // Set function prototype if necessary.
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                init_prototype = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_function_with_prototype_map(
                    &raw mut (*this).base.base,
                    function_map,
                )),
                init_prototype,
                done,
                BranchHint::None,
            );
            bind_2!(this, init_prototype);
            CodeStubAssembler::store_object_field_root(
                &raw mut (*this).base.base,
                result,
                offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                RootIndex::TheHoleValue,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
            bind_2!(this, done);
        }
        const { assert!(JSFunctionWithoutPrototype::MIN_SIZE == 7 * TAGGED_SIZE) };
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            FeedbackCell,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(&raw mut (*this).base.base, result, offset_of!(JSFunction, feedback_cell) as i32, feedback_cell);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            SharedFunctionInfo,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base,
            result,
            offset_of!(JSFunction, shared_function_info) as i32,
            shared_function_info,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Context,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(&raw mut (*this).base.base, result, offset_of!(JSFunction, context) as i32, context);
        let dispatch_handle = CodeStubAssembler::load_object_field_js_dispatch_handle_t(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_feedback_cell(feedback_cell),
            offset_of!(FeedbackCell, dispatch_handle) as i32,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSDispatchHandleT,
            { MACHINE_REPRESENTATION_OF_VALUE as u8 },
        >(&raw mut (*this).base.base, result, offset_of!(JSFunction, dispatch_handle) as i32, dispatch_handle);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(result),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstructorBuiltinsAssembler::destroy(this as *mut ConstructorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ConstructorBuiltinsAssembler::construct(this as *mut ConstructorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_30,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for FastNewClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastNewClosureAssembler) { FastNewClosureAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn FastNewObject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = FastNewObjectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FastNewObject".as_ptr(),
            c"../../src/builtins/builtins-constructor-gen.cc".as_ptr(),
            309,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::FastNewObject);
        FastNewObjectAssembler::generate_fast_new_object_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewObjectAssembler {
    pub base: ConstructorBuiltinsAssembler,
}

impl FastNewObjectAssembler {
    pub unsafe fn generate_fast_new_object_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            FastNewObjectDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1284_VALUE.p() }),
        );
        let target = Self::parameter::<JSFunction>(
            this,
            FastNewObjectDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1445_VALUE.p() }),
        );
        let new_target = Self::parameter::<JSReceiver>(
            this,
            FastNewObjectDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_662_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result = ConstructorBuiltinsAssembler::fast_new_object_with_call_runtime(
            this as *mut ConstructorBuiltinsAssembler,
            context,
            target,
            new_target,
            call_runtime,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind_2!(this, call_runtime);
        CodeAssembler::tail_call_runtime::<JSFunction, JSReceiver>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::NewObject,
            TNode::<Object>::from_t_node_context(context),
            target,
            new_target,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstructorBuiltinsAssembler::destroy(this as *mut ConstructorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ConstructorBuiltinsAssembler::construct(this as *mut ConstructorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: FastNewObjectDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for FastNewObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastNewObjectAssembler) { FastNewObjectAssembler::destroy(this) }
}

impl ConstructorBuiltinsAssembler {
    pub unsafe fn fast_new_object(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        rt::object!(
            TypedCodeAssemblerVariable<JSObject>,
            var_obj = TypedCodeAssemblerVariable::<JSObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<JSObject>::assign(
            var_obj,
            Self::fast_new_object_with_call_runtime(this, context, target, new_target, call_runtime),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, call_runtime);
        TypedCodeAssemblerVariable::<JSObject>::assign(
            var_obj,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_function_id::<JSFunction, JSReceiver, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::NewObject,
                    TNode::<Object>::from_t_node_context(context),
                    target,
                    new_target,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        TypedCodeAssemblerVariable::<JSObject>::value(var_obj)
    }

    pub unsafe fn fast_new_object_with_call_runtime(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
        call_runtime: *mut CodeAssemblerLabel,
    ) -> TNode<JSObject> {
        // Verify that the new target is a JSFunction.
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_function_with_prototype(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_receiver(new_target),
            )),
            call_runtime,
            GotoHint::None,
        );
        let new_target_func = <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_function_with_prototype_t_node(
            &mut CodeAssembler::cast_t_node::<JSReceiver>(
                &raw mut (*this).base.base_code_assembler,
                new_target,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Fast path.

        // Load the initial map if it was already created.
        let initial_map = CodeStubAssembler::load_js_function_initial_map(
            this as *mut CodeStubAssembler,
            TNode::<JSFunction>::from_t_node_js_function_with_prototype(new_target_func),
            call_runtime,
        );
        // Fall back to runtime if the target differs from the new target's
        // initial map constructor.
        let new_target_constructor = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_map(initial_map),
            offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_js_function(target),
                TNode::<UnionObject>::from_t_node_object(new_target_constructor),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_113_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            initial_map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::WithSlackTracking,
        )
    }

    pub unsafe fn fast_new_function_context(
        this: *mut Self,
        mut scope_info: TNode<ScopeInfo>,
        slots: TNode<Uint32T>,
        context: TNode<Context>,
        scope_type: ScopeType,
        context_mode: ContextMode,
    ) -> TNode<Context> {
        let slots_intptr = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(slots),
            )),
        );
        let size = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            this as *mut CodeStubAssembler,
            slots_intptr,
            ElementsKind::PACKED_ELEMENTS,
            Context::TODO_HEADER_SIZE,
        );
        // Create a new closure from the given function info in new space
        let mut function_context = CodeAssembler::unchecked_cast_t_node::<HeapObject, Context>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::allocate_in_new_space(
                this as *mut CodeStubAssembler,
                size,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ),
        );
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let mut index = ContextField::SCOPE_INFO_INDEX;
        match scope_type {
            ScopeType::EVAL_SCOPE => {
                index = ContextField::EVAL_CONTEXT_MAP_INDEX;
            }
            ScopeType::FUNCTION_SCOPE => {
                index = ContextField::FUNCTION_CONTEXT_MAP_INDEX;
            }
            _ => {
                unreachable!();
            }
        }
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                index as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Set up the header.
        CodeStubAssembler::store_map_no_write_barrier_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context(function_context),
            map,
        );
        let min_context_slots = CodeAssembler::int_ptr_constant(
            &raw mut (*this).base.base_code_assembler,
            ContextField::MIN_CONTEXT_SLOTS as isize,
        );
        // TODO(ishell): for now, length also includes MIN_CONTEXT_SLOTS.
        let length =
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, slots_intptr, min_context_slots);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context(function_context),
            offset_of!(Context, length) as i32,
            CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, length),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            ScopeInfo,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context(function_context),
            Context::SCOPE_INFO_OFFSET,
            scope_info,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Context,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context(function_context),
            Context::PREVIOUS_OFFSET,
            context,
        );
        // Initialize the varrest of the slots to undefined.
        let undefined = TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            this as *mut CodeStubAssembler,
        ));
        if matches!(context_mode, ContextMode::HasContextCells) {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        Context::TODO_HEADER_SIZE as isize
                    ),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let local_count =
                CodeStubAssembler::load_scope_info_context_local_count(this as *mut CodeStubAssembler, scope_info);
            rt::object!(
                extension_field_done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::load_scope_info_has_extension_field(
                    this as *mut CodeStubAssembler,
                    scope_info,
                )),
                extension_field_done,
                GotoHint::None,
            );
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Object,
                { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_context(function_context),
                Context::EXTENSION_OFFSET,
                undefined,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                offset,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(offset),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, TAGGED_SIZE as isize),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, extension_field_done);
            bind!(this, extension_field_done);
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            {
                rt::temp!(t, function_91);
                CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                    IntPtrT,
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    local_count,
                    {
                        function_91::construct::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure>(
                            t.p(),
                            ConstructorBuiltinsAssemblerFastNewFunctionContextClosure {
                                this_: this,
                                scope_info: &raw mut scope_info,
                                function_context: &raw mut function_context,
                                offset,
                            },
                        );
                        t.live()
                    },
                    1,
                    CodeStubAssembler::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(offset)),
                    TNode::<WordT>::from_t_node_int_ptr_t(size),
                )),
                done,
                GotoHint::None,
            );
            // We store another undefined for function variables that are stored in the
            // last slot of the context.
            CodeStubAssembler::store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_context(function_context),
                TypedCodeAssemblerVariable::<IntPtrT>::value(offset),
                undefined,
            );
            // Check that this is indeed the last slot.
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, done);
            function_context
        } else {
            let start_offset = CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                Context::TODO_HEADER_SIZE as isize,
            );
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_size_usize_zone(
                0,
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            {
                rt::temp!(t, function_91);
                function_91::construct::<ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2>(
                    t.p(),
                    ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2 {
                        this_: this,
                        function_context,
                        undefined,
                    },
                );
                CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                    IntPtrT,
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    start_offset,
                    size,
                    t.live(),
                    TAGGED_SIZE,
                    CodeStubAssembler::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            function_context
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssemblerFastNewFunctionContextClosure {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub scope_info: *mut TNode<ScopeInfo>,
    pub function_context: *mut TNode<Context>,
    pub offset: *mut TypedCodeAssemblerVariable<IntPtrT>,
}

impl ConstructorBuiltinsAssemblerFastNewFunctionContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let init_value = CodeStubAssembler::get_function_context_slot_initial_value(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).scope_info,
            index,
        );
        CodeStubAssembler::store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context(*(*this).function_context),
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).offset),
            init_value,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            (*this).offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*(*this).this_).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).offset),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    TAGGED_SIZE as isize,
                ),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2 {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub function_context: TNode<Context>,
    pub undefined: TNode<Object>,
}

impl ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        CodeStubAssembler::store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context((*this).function_context),
            offset,
            (*this).undefined,
        );
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for ConstructorBuiltinsAssemblerFastNewFunctionContextClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        ConstructorBuiltinsAssemblerFastNewFunctionContextClosure::call(this, index)
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        ConstructorBuiltinsAssemblerFastNewFunctionContextClosure_2::call(this, offset)
    }
}

impl ConstructorBuiltinsAssembler {
    pub unsafe fn create_regexp_literal(
        this: *mut Self,
        maybe_feedback_vector: TNode<HeapObject>,
        slot: TNode<TaggedIndex>,
        pattern: TNode<Object>,
        flags: TNode<Smi>,
        context: TNode<Context>,
    ) -> TNode<JSRegExp> {
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1493_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSRegExp>,
            result = TypedCodeAssemblerVariable::<JSRegExp>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let feedback_vector =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_feedback_vector,
                rt::EMPTY.as_ptr(),
            ));
        let literal_site =
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_boilerplate(
                this as *mut CodeStubAssembler,
                literal_site,
            )),
            call_runtime,
            GotoHint::None,
        );
        const { assert!(offset_of!(JSRegExp, data) == JSObject::HEADER_SIZE as usize) };
        const { assert!(offset_of!(JSRegExp, flags) == offset_of!(JSRegExp, data) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::HEADER_SIZE as usize == offset_of!(JSRegExp, flags) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::LAST_INDEX_OFFSET == JSRegExp::HEADER_SIZE) };
        let boilerplate = <CodeAssemblerCheckedNode<Object, true>>::to_regexp_boilerplate_description_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                literal_site,
                rt::EMPTY.as_ptr(),
            ),
        );
        let new_object = CodeStubAssembler::allocate_i32(
            this as *mut CodeStubAssembler,
            JSRegExp::size(),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        // Initialize Object fields.
        let regexp_function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(CodeStubAssembler::load_native_context(
                        this as *mut CodeStubAssembler,
                        context,
                    )),
                    ContextField::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    this as *mut CodeStubAssembler,
                    regexp_function,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::store_map_no_write_barrier_map(this as *mut CodeStubAssembler, new_object, initial_map);
        // Initialize JSReceiver fields.
        CodeStubAssembler::store_object_field_root(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        // Initialize JSObject fields.
        CodeStubAssembler::store_object_field_root(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSObject, elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        // Initialize JSRegExp fields.
        CodeStubAssembler::store_trusted_pointer_field(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSRegExp, data) as i32,
            REGEXP_DATA_TRUSTED_POINTER_TAG,
            TNode::<ExposedTrustedObject>::from_t_node_regexp_data(
                CodeStubAssembler::load_trusted_pointer_from_object_2::<RegExpData, { REGEXP_DATA_TRUSTED_POINTER_TAG }>(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_boilerplate_description(boilerplate),
                    offset_of!(RegExpBoilerplateDescription, data) as i32,
                ),
            ),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            new_object,
            offset_of!(JSRegExp, flags) as i32,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_regexp_boilerplate_description(boilerplate),
                offset_of!(RegExpBoilerplateDescription, flags) as i32,
            ),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            new_object,
            JSRegExp::LAST_INDEX_OFFSET,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base_code_assembler,
                JSRegExp::INITIAL_LAST_INDEX_VALUE,
            ),
        );
        TypedCodeAssemblerVariable::<JSRegExp>::assign(
            result,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                new_object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, call_runtime);
        TypedCodeAssemblerVariable::<JSRegExp>::assign(
            result,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id_t_node::<HeapObject, TaggedIndex, Smi>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::CreateRegExpLiteral,
                    TNode::<Object>::from_t_node_context(context),
                    maybe_feedback_vector,
                    slot,
                    pattern,
                    flags,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        TypedCodeAssemblerVariable::<JSRegExp>::value(result)
    }

    pub unsafe fn create_shallow_array_literal(
        this: *mut Self,
        feedback_vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        context: TNode<Context>,
        allocation_site_mode: AllocationSiteMode,
        call_runtime: *mut CodeAssemblerLabel,
    ) -> TNode<JSArray> {
        let maybe_allocation_site =
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_boilerplate(
                this as *mut CodeStubAssembler,
                maybe_allocation_site,
            )),
            call_runtime,
            GotoHint::None,
        );
        let allocation_site =
            <CodeAssemblerCheckedNode<Object, true>>::to_allocation_site_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ));
        let boilerplate = <CodeAssemblerCheckedNode<JSObject, true>>::to_js_array_t_node(
            &mut CodeAssembler::cast_t_node::<JSObject>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_boilerplate(this as *mut CodeStubAssembler, allocation_site),
                rt::EMPTY.as_ptr(),
            ),
        );
        if matches!(allocation_site_mode, AllocationSiteMode::TRACK_ALLOCATION_SITE) {
            CodeStubAssembler::clone_fast_js_array(
                this as *mut CodeStubAssembler,
                context,
                boilerplate,
                optional::<TNode<AllocationSite>>::from_v_ref(allocation_site),
                HoleConversionMode::DontConvert,
            )
        } else {
            CodeStubAssembler::clone_fast_js_array(
                this as *mut CodeStubAssembler,
                context,
                boilerplate,
                optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
                HoleConversionMode::DontConvert,
            )
        }
    }

    pub unsafe fn create_empty_array_literal(
        this: *mut Self,
        feedback_vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        context: TNode<Context>,
    ) -> TNode<JSArray> {
        // Array literals always have a valid AllocationSite to properly track
        // elements transitions.
        let maybe_allocation_site =
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            create_empty_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            initialize_allocation_site = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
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
                TNode::<UnionHeapObject>::from_t_node_object(maybe_allocation_site),
            )),
            initialize_allocation_site,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<AllocationSite>::assign(
            allocation_site,
            <CodeAssemblerCheckedNode<Object, true>>::to_allocation_site_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, create_empty_array);
        // TODO(cbruni): create the AllocationSite in CSA.
        bind!(this, initialize_allocation_site);
        // TODO(v8:10047): pass slot as TaggedIndex here
        TypedCodeAssemblerVariable::<AllocationSite>::assign(
            allocation_site,
            CodeStubAssembler::create_allocation_site_in_feedback_vector(
                this as *mut CodeStubAssembler,
                feedback_vector,
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::tagged_index_to_int_ptr(
                        this as *mut CodeStubAssembler,
                        slot,
                    )),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, create_empty_array);
        bind!(this, create_empty_array);
        let kind = CodeStubAssembler::load_elements_kind_allocation_site(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<AllocationSite>::value(allocation_site),
        );
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"LoadJSArrayElementsMap".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1272_VALUE.p() }),
            ),
        );
        let array_map =
            CodeStubAssembler::load_js_array_elements_map(this as *mut CodeStubAssembler, kind, native_context);
        let zero_intptr = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0);
        let zero = CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Allocate JSArray".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1896_VALUE.p() }),
            ),
        );
        let result = CodeStubAssembler::allocate_js_array_int_ptr_t_allocation_site(
            this as *mut CodeStubAssembler,
            get_initial_fast_elements_kind(),
            array_map,
            zero_intptr,
            zero,
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::elements_kind_equal(
                this as *mut CodeStubAssembler,
                kind,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND as i32,
                ),
            )),
            done,
            GotoHint::None,
        );
        CodeStubAssembler::record_allocation_site_in_cache(
            this as *mut CodeStubAssembler,
            result,
            TypedCodeAssemblerVariable::<AllocationSite>::value(allocation_site),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        result
    }

    pub unsafe fn create_shallow_object_literal(
        this: *mut Self,
        feedback_vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        call_runtime: *mut CodeAssemblerLabel,
    ) -> TNode<HeapObject> {
        let maybe_allocation_site =
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_boilerplate(
                this as *mut CodeStubAssembler,
                maybe_allocation_site,
            )),
            call_runtime,
            GotoHint::None,
        );
        let allocation_site =
            <CodeAssemblerCheckedNode<Object, true>>::to_allocation_site_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ));
        let boilerplate = CodeStubAssembler::load_boilerplate(this as *mut CodeStubAssembler, allocation_site);
        Self::create_shallow_object_literal_js_object(this, boilerplate, call_runtime, false)
    }

    pub unsafe fn create_shallow_object_literal_js_object(
        this: *mut Self,
        boilerplate: TNode<JSObject>,
        call_runtime: *mut CodeAssemblerLabel,
        bailout_if_dictionary_properties: bool,
    ) -> TNode<HeapObject> {
        let boilerplate_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(boilerplate),
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_properties = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        {
            let bit_field_3 = CodeStubAssembler::load_map_bit_field3(this as *mut CodeStubAssembler, boilerplate_map);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool24::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(bit_field_3),
                )),
                call_runtime,
                GotoHint::None,
            );
            // Directly copy over the property store for dict-mode boilerplates.
            rt::object!(
                if_dictionary = CodeAssemblerLabel::construct(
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
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool21::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(bit_field_3),
                )),
                if_dictionary,
                if_fast,
                BranchHint::None,
            );
            bind!(this, if_dictionary);
            if bailout_if_dictionary_properties {
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_runtime);
            } else {
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"Copy dictionary properties".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_17_VALUE.p() }),
                    ),
                );
                TypedCodeAssemblerVariable::<HeapObject>::assign(
                    var_properties,
                    TNode::<HeapObject>::from_t_node_name_dictionary(CodeStubAssembler::copy_name_dictionary(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base_code_assembler,
                                CodeStubAssembler::load_slow_properties(
                                    this as *mut CodeStubAssembler,
                                    TNode::<JSReceiver>::from_t_node_js_object(boilerplate),
                                ),
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        call_runtime,
                    )),
                );
                // Slow objects have no in-object properties.
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            }
            bind!(this, if_fast);
            // TODO(cbruni): support copying out-of-object properties.
            // (CreateObjectFromSlowBoilerplate needs to handle them, too.)
            let boilerplate_properties = CodeStubAssembler::load_fast_properties(
                this as *mut CodeStubAssembler,
                TNode::<JSReceiver>::from_t_node_js_object(boilerplate),
                false,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(boilerplate_properties),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_934_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                var_properties,
                TNode::<HeapObject>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, done);
        }
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        {
            // Copy the elements backing store, assuming that it's flat.
            rt::object!(
                if_empty_fixed_array = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_copy_elements = CodeAssemblerLabel::construct(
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
            let boilerplate_elements = CodeStubAssembler::load_elements(this as *mut CodeStubAssembler, boilerplate);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_fixed_array_base(boilerplate_elements),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1927_VALUE.p() }),
                )),
                if_empty_fixed_array,
                if_copy_elements,
                BranchHint::None,
            );
            bind!(this, if_empty_fixed_array);
            TypedCodeAssemblerVariable::<FixedArrayBase>::assign(var_elements, boilerplate_elements);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, if_copy_elements);
            let flags = extract_fixed_array_flag::ALL_FIXED_ARRAYS;
            TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
                var_elements,
                CodeStubAssembler::clone_fixed_array(
                    this as *mut CodeStubAssembler,
                    boilerplate_elements,
                    FlagsPropertyHandlerFlags::from_flag(flags),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, done);
        }
        // Ensure new-space allocation for a fresh JSObject so we can skip write
        // barriers when copying all object fields.
        const { assert!(JSObject::MAX_INSTANCE_SIZE < MAX_REGULAR_HEAP_OBJECT_SIZE) };
        let instance_size = CodeStubAssembler::times_tagged_size(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_map_instance_size_in_words(this as *mut CodeStubAssembler, boilerplate_map),
        );
        let copy = CodeAssembler::unchecked_cast_t_node::<HeapObject, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::allocate_in_new_space(
                this as *mut CodeStubAssembler,
                instance_size,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ),
        );
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Initialize Literal Copy".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_953_VALUE.p() }),
            ),
        );
        // Initialize Object fields.
        CodeStubAssembler::store_map_no_write_barrier_map(this as *mut CodeStubAssembler, copy, boilerplate_map);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            HeapObject,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            copy,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            TypedCodeAssemblerVariable::<HeapObject>::value(var_properties),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            FixedArrayBase,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            copy,
            offset_of!(JSObject, elements) as i32,
            TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
        );
        {
            // Copy over in-object properties.
            rt::object!(
                continue_with_write_barrier = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_init = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        JSObject::HEADER_SIZE as isize
                    ),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            {
                CodeAssembler::comment_message_with_source_location(
                    &raw mut (*this).base.base_code_assembler,
                    MessageWithSourceLocation::new(
                        c"Copy in-object properties fast".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1961_VALUE.p() }),
                    ),
                );
                rt::object!(
                    continue_fast = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        offset as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(offset)),
                        TNode::<WordT>::from_t_node_int_ptr_t(instance_size),
                    )),
                    done_init,
                    continue_fast,
                    BranchHint::None,
                );
                bind!(this, continue_fast);
                let field = CodeStubAssembler::load_object_field_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_object(boilerplate),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(offset),
                );
                rt::object!(
                    store_field = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(field),
                    )),
                    store_field,
                    GotoHint::None,
                );
                // TODO(leszeks): Read the field descriptor to decide if this heap
                // number is mutable or not.
                let field_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, field));
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                        this as *mut CodeStubAssembler,
                        TNode::<Object>::from_t_node_map(field_map),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_173_VALUE.p() }),
                    )),
                    continue_with_write_barrier,
                    GotoHint::None,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_uninitialized_heap_number_map(
                        this as *mut CodeStubAssembler,
                        TNode::<Object>::from_t_node_map(field_map),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1251_VALUE.p() }),
                    )),
                    continue_with_write_barrier,
                    GotoHint::None,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, store_field);
                bind!(this, store_field);
                CodeStubAssembler::store_object_field_no_write_barrier::<
                    Object,
                    { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 },
                >(
                    this as *mut CodeStubAssembler, copy, TypedCodeAssemblerVariable::<IntPtrT>::value(offset), field
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(offset),
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            TAGGED_SIZE as isize,
                        ),
                    ),
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word_not_equal(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(offset)),
                        TNode::<WordT>::from_t_node_int_ptr_t(instance_size),
                    )),
                    continue_fast,
                    done_init,
                    BranchHint::None,
                );
            }
            // Continue initializing the literal after seeing the first sub-object
            // potentially causing allocation. In this case we prepare the new literal
            // by copying all pending fields over from the boilerplate and emit full
            // write barriers from here on.
            bind!(this, continue_with_write_barrier);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"Copy in-object properties slow".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_335_VALUE.p() }),
                ),
            );
            {
                rt::temp!(t, function_91);
                CodeStubAssembler::build_fast_loop(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(offset),
                    instance_size,
                    {
                        function_91::construct::<CreateShallowObjectLiteralClosure>(
                            t.p(),
                            CreateShallowObjectLiteralClosure { this_: this, boilerplate, copy },
                        );
                        t.live()
                    },
                    TAGGED_SIZE,
                    CodeStubAssembler::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            Self::copy_mutable_heap_numbers_in_object(
                this,
                copy,
                TypedCodeAssemblerVariable::<IntPtrT>::value(offset),
                instance_size,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_init);
            bind!(this, done_init);
        }
        copy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowObjectLiteralClosure {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub boilerplate: TNode<JSObject>,
    pub copy: TNode<HeapObject>,
}

impl CreateShallowObjectLiteralClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        // TODO(ishell): value decompression is not necessary here.
        let field = CodeStubAssembler::load_object_field_int_ptr_t(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object((*this).boilerplate),
            offset,
        );
        CodeStubAssembler::store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
            field,
        );
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for CreateShallowObjectLiteralClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) { CreateShallowObjectLiteralClosure::call(this, offset) }
}

impl ConstructorBuiltinsAssembler {
    /// Used by the create_empty_object_literal bytecode and the Object constructor.
    pub unsafe fn create_empty_object_literal(this: *mut Self, context: TNode<Context>) -> TNode<JSObject> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let map = CodeStubAssembler::load_object_function_initial_map(this as *mut CodeStubAssembler, native_context);
        // Ensure that slack tracking is disabled for the map.
        const { assert!(Map::NO_SLACK_TRACKING == 0) };
        let empty_fixed_array = TNode::<FixedArray>::from_t_node_read_only(
            CodeStubAssembler::empty_fixed_array_constant(this as *mut CodeStubAssembler),
        );
        let result = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::<TNode<HeapObject>>::from_v_6::<TNode<FixedArray>, FixedArray>(empty_fixed_array),
            optional::<TNode<FixedArray>>::from_v_ref(empty_fixed_array),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        result
    }

    pub unsafe fn copy_mutable_heap_numbers_in_object(
        this: *mut Self,
        copy: TNode<HeapObject>,
        start_offset: TNode<IntPtrT>,
        end_offset: TNode<IntPtrT>,
    ) {
        // Iterate over all object properties of a freshly copied object and
        // duplicate mutable heap numbers.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Copy mutable HeapNumber values".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1953_VALUE.p() }),
            ),
        );
        {
            rt::temp!(t, function_91);
            function_91::construct::<CopyMutableHeapNumbersInObjectClosure>(
                t.p(),
                CopyMutableHeapNumbersInObjectClosure { this_: this, copy },
            );
            CodeStubAssembler::build_fast_loop(
                this as *mut CodeStubAssembler,
                start_offset,
                end_offset,
                t.live(),
                TAGGED_SIZE,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyMutableHeapNumbersInObjectClosure {
    pub this_: *mut ConstructorBuiltinsAssembler,
    pub copy: TNode<HeapObject>,
}

impl CopyMutableHeapNumbersInObjectClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        let field = CodeStubAssembler::load_object_field_int_ptr_t(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
        );
        rt::object!(
            copy_heap_number = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            copy_uninitialized_heap_number = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            continue_loop = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // We only have to clone complex field values.
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(field),
            )),
            continue_loop,
            GotoHint::None,
        );
        // TODO(leszeks): Read the field descriptor to decide if this heap
        // number is mutable or not.
        let field_map = CodeStubAssembler::load_map(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                field,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(field_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_382_VALUE.p() }),
            )),
            copy_heap_number,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_uninitialized_heap_number_map(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(field_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_891_VALUE.p() }),
            )),
            copy_uninitialized_heap_number,
            continue_loop,
            BranchHint::None,
        );
        bind_4!(this, copy_heap_number);
        let double_value = CodeStubAssembler::load_heap_number_value(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                field,
                rt::EMPTY.as_ptr(),
            )),
        );
        let heap_number =
            CodeStubAssembler::allocate_heap_number_with_value((*this).this_ as *mut CodeStubAssembler, double_value);
        CodeStubAssembler::store_object_field_int_ptr_t_object(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
            TNode::<Object>::from_t_node_heap_number(heap_number),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, continue_loop);
        bind_4!(this, copy_uninitialized_heap_number);
        let heap_number =
            CodeStubAssembler::allocate_uninitialized_heap_number((*this).this_ as *mut CodeStubAssembler);
        CodeStubAssembler::store_object_field_int_ptr_t_object(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).copy,
            offset,
            TNode::<Object>::from_t_node_uninitialized_heap_number(heap_number),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, continue_loop);
        bind_4!(this, continue_loop);
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for CopyMutableHeapNumbersInObjectClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        CopyMutableHeapNumbersInObjectClosure::call(this, offset)
    }
}
