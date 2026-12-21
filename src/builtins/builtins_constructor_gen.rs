// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-constructor-gen.cc, src/builtins/builtins-constructor-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_13, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::{CallOrConstructMode, ForwardWhichFrame, Generate};
use crate::src::builtins::builtins_call_gen::CallOrConstructBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1041_VALUE, SOURCE_LOCATION_IMPL_1121_VALUE, SOURCE_LOCATION_IMPL_1165_VALUE,
    SOURCE_LOCATION_IMPL_1201_VALUE, SOURCE_LOCATION_IMPL_1226_VALUE, SOURCE_LOCATION_IMPL_1249_VALUE,
    SOURCE_LOCATION_IMPL_1261_VALUE, SOURCE_LOCATION_IMPL_1294_VALUE, SOURCE_LOCATION_IMPL_1375_VALUE,
    SOURCE_LOCATION_IMPL_137_VALUE, SOURCE_LOCATION_IMPL_1399_VALUE, SOURCE_LOCATION_IMPL_1418_VALUE,
    SOURCE_LOCATION_IMPL_1494_VALUE, SOURCE_LOCATION_IMPL_14_VALUE, SOURCE_LOCATION_IMPL_1501_VALUE,
    SOURCE_LOCATION_IMPL_1554_VALUE, SOURCE_LOCATION_IMPL_1590_VALUE, SOURCE_LOCATION_IMPL_1632_VALUE,
    SOURCE_LOCATION_IMPL_1678_VALUE, SOURCE_LOCATION_IMPL_1706_VALUE, SOURCE_LOCATION_IMPL_1730_VALUE,
    SOURCE_LOCATION_IMPL_1762_VALUE, SOURCE_LOCATION_IMPL_1819_VALUE, SOURCE_LOCATION_IMPL_1826_VALUE,
    SOURCE_LOCATION_IMPL_1850_VALUE, SOURCE_LOCATION_IMPL_187_VALUE, SOURCE_LOCATION_IMPL_1966_VALUE,
    SOURCE_LOCATION_IMPL_1981_VALUE, SOURCE_LOCATION_IMPL_2005_VALUE, SOURCE_LOCATION_IMPL_2046_VALUE,
    SOURCE_LOCATION_IMPL_2064_VALUE, SOURCE_LOCATION_IMPL_213_VALUE, SOURCE_LOCATION_IMPL_236_VALUE,
    SOURCE_LOCATION_IMPL_281_VALUE, SOURCE_LOCATION_IMPL_342_VALUE, SOURCE_LOCATION_IMPL_385_VALUE,
    SOURCE_LOCATION_IMPL_435_VALUE, SOURCE_LOCATION_IMPL_436_VALUE, SOURCE_LOCATION_IMPL_463_VALUE,
    SOURCE_LOCATION_IMPL_479_VALUE, SOURCE_LOCATION_IMPL_561_VALUE, SOURCE_LOCATION_IMPL_604_VALUE,
    SOURCE_LOCATION_IMPL_619_VALUE, SOURCE_LOCATION_IMPL_698_VALUE, SOURCE_LOCATION_IMPL_701_VALUE,
    SOURCE_LOCATION_IMPL_811_VALUE, SOURCE_LOCATION_IMPL_858_VALUE, SOURCE_LOCATION_IMPL_926_VALUE,
    SOURCE_LOCATION_IMPL_933_VALUE, SOURCE_LOCATION_IMPL_93_VALUE, SOURCE_LOCATION_IMPL_986_VALUE,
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
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_32, ConstructBaselineDescriptorParameterIndices,
    ConstructForwardAllArgsBaselineDescriptorParameterIndices,
    ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices, ConstructWithArrayLikeDescriptorParameterIndices,
    ConstructWithFeedbackDescriptorParameterIndices, ConstructWithSpreadBaselineDescriptorParameterIndices,
    ConstructWithSpreadDescriptorParameterIndices, ConstructWithSpreadWithFeedbackDescriptorParameterIndices,
    FastNewObjectDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, JSDispatchHandleT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, TNode, Uint32T, UintPtrT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    AllocationSiteMode, BranchHint, ContextMode, GotoHint, MAX_REGULAR_HEAP_OBJECT_SIZE, ScopeType, TAGGED_SIZE,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, MessageWithSourceLocation,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::{ElementsKind, get_initial_fast_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::literal_objects::RegExpBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{JSAny, MaybeObject, Union, Union4};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::REGEXP_DATA_TRUSTED_POINTER_TAG;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ConstructorBuiltinsAssembler, base: CodeStubAssembler);

impl ConstructorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ConstructorBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructorBuiltinsAssembler) { ConstructorBuiltinsAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ConstructVarargs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallOrConstructVarargs(masm.raw(), builtin::Construct);
    }

    pub unsafe fn ConstructForwardVarargs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallOrConstructForwardVarargs(masm.raw(), CallOrConstructMode::Construct, builtin::Construct);
    }

    pub unsafe fn ConstructFunctionForwardVarargs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallOrConstructForwardVarargs(masm.raw(), CallOrConstructMode::Construct, builtin::ConstructFunction);
    }

    pub unsafe fn InterpreterForwardAllArgsThenConstruct(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::ConstructForwardAllArgsImpl(masm.raw(), ForwardWhichFrame::ParentFrame);
    }

    pub unsafe fn ConstructForwardAllArgs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::ConstructForwardAllArgsImpl(masm.raw(), ForwardWhichFrame::CurrentFrame);
    }

    pub unsafe fn Construct_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Construct_Baseline".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            54,
        );
        assembler.emit_builtin_prolog(builtin::Construct_Baseline);
        assembler.generate_construct_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructBaselineAssembler {
    pub unsafe fn generate_construct_baseline_impl(&self) {
        let target = self.parameter(
            ConstructBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_137_VALUE.p() }),
        );
        let new_target = self.parameter(
            ConstructBaselineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(ConstructBaselineDescriptorParameterIndices::ActualArgumentsCount);
        let slot = self.unchecked_parameter::<UintPtrT>(ConstructBaselineDescriptorParameterIndices::Slot);
        rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
        rt::object!(
            function_3<TNode<Union<Undefined, FeedbackVector>>>,
            t_2 = function_3::<TNode<Union<Undefined, FeedbackVector>>>::construct::<
                GenerateConstructBaselineImplClosure,
            >(GenerateConstructBaselineImplClosure { this_: self.p() })
        );
        self.build_construct(target, new_target, argc, t.p(), t_2, slot, UpdateFeedbackMode::GuaranteedFeedback);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateConstructBaselineImplClosure {
    pub this_: Ptr<ConstructBaselineAssembler>,
}

impl GenerateConstructBaselineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_from_baseline() }
}

impl ConstructBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ConstructBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::parameter::<JSAny>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(&self, index: ConstructBaselineDescriptorParameterIndices) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ConstructBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructBaselineAssembler) { ConstructBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Construct_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Construct_WithFeedback".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            66,
        );
        assembler.emit_builtin_prolog(builtin::Construct_WithFeedback);
        assembler.generate_construct_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructWithFeedbackAssembler {
    pub unsafe fn generate_construct_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            ConstructWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1041_VALUE.p() }),
        );
        let new_target = self.parameter::<JSAny>(
            ConstructWithFeedbackDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_342_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(ConstructWithFeedbackDescriptorParameterIndices::ActualArgumentsCount);
        let context = self.parameter::<Context>(
            ConstructWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1226_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            ConstructWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1418_VALUE.p() }),
        );
        let slot = self.unchecked_parameter::<UintPtrT>(ConstructWithFeedbackDescriptorParameterIndices::Slot);
        rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
        rt::object!(
            function_3<TNode<Union<Undefined, FeedbackVector>>>,
            t_2 = function_3::<TNode<Union<Undefined, FeedbackVector>>>::construct::<
                GenerateConstructWithFeedbackImplClosure,
            >(GenerateConstructWithFeedbackImplClosure { feedback_vector })
        );
        self.build_construct(target, new_target, argc, t.p(), t_2, slot, UpdateFeedbackMode::OptionalFeedback);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateConstructWithFeedbackImplClosure {
    pub feedback_vector: TNode<FeedbackVector>,
}

impl GenerateConstructWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.feedback_vector }
}

impl ConstructWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ConstructWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: ConstructWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ConstructWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithFeedbackAssembler) { ConstructWithFeedbackAssembler::destroy(&*this) }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn build_construct(
        &self,
        target: TNode<JSAny>,
        new_target: TNode<JSAny>,
        argc: TNode<Int32T>,
        context: Ptr<function_3<TNode<Context>>>,
        feedback_vector: Ptr<function_3<TNode<Union<Undefined, FeedbackVector>>>>,
        slot: TNode<UintPtrT>,
        mode: UpdateFeedbackMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_construct_generic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_construct_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let eager_context = context.call();
        // TODO(42200059): Propagate TaggedIndex usage.
        self.base_torque_generated_exported_macros_assembler.CollectConstructFeedback(
            eager_context,
            target,
            new_target,
            TNode::<Union<FeedbackVector, Undefined>>::from_t_node_undefined_union(feedback_vector.call()),
            self.int_ptr_to_tagged_index(self.signed_word_t(TNode::from_t_node_uint_ptr_t(slot))),
            mode,
            if_construct_generic,
            if_construct_array,
            allocation_site,
        );
        self.bind(if_construct_generic);
        self.tail_call_builtin_with_3_args::<JSAny, JSAny, Int32T>(
            builtin::Construct,
            TNode::from_t_node_context(eager_context),
            target,
            new_target,
            argc,
        );
        self.bind(if_construct_array);
        self.tail_call_builtin_with_4_args::<JSAny, JSAny, Int32T, AllocationSite>(
            builtin::ArrayConstructorImpl,
            TNode::from_t_node_context(eager_context),
            target,
            new_target,
            argc,
            allocation_site.value(),
        );
    }
}

impl Generate {
    pub unsafe fn ConstructWithArrayLike(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructWithArrayLikeAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructWithArrayLike".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            102,
        );
        assembler.emit_builtin_prolog(builtin::ConstructWithArrayLike);
        assembler.generate_construct_with_array_like_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithArrayLikeAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructWithArrayLikeAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructWithArrayLikeAssembler {
    pub unsafe fn generate_construct_with_array_like_impl(&self) {
        let target = self.parameter::<JSAny>(
            ConstructWithArrayLikeDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1375_VALUE.p() }),
        );
        let new_target = self.parameter::<JSAny>(
            ConstructWithArrayLikeDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_933_VALUE.p() }),
        );
        let arguments_list = self.parameter::<Object>(
            ConstructWithArrayLikeDescriptorParameterIndices::ArgumentsList,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_14_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ConstructWithArrayLikeDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1501_VALUE.p() }),
        );
        self.call_or_construct_with_array_like(
            target,
            optional_3::from_value_3::<_, JSAny>(new_target),
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ConstructWithArrayLikeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ConstructWithArrayLikeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithArrayLikeAssembler) { ConstructWithArrayLikeAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ConstructWithSpread(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructWithSpreadAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructWithSpread".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            110,
        );
        assembler.emit_builtin_prolog(builtin::ConstructWithSpread);
        assembler.generate_construct_with_spread_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructWithSpreadAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructWithSpreadAssembler {
    pub unsafe fn generate_construct_with_spread_impl(&self) {
        let target = self.parameter::<JSAny>(
            ConstructWithSpreadDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_811_VALUE.p() }),
        );
        let new_target = self.parameter::<JSAny>(
            ConstructWithSpreadDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_236_VALUE.p() }),
        );
        let spread = self.parameter::<JSAny>(
            ConstructWithSpreadDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_926_VALUE.p() }),
        );
        let args_count = self.unchecked_parameter(ConstructWithSpreadDescriptorParameterIndices::ActualArgumentsCount);
        let context = self.parameter::<Context>(
            ConstructWithSpreadDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_858_VALUE.p() }),
        );
        self.call_or_construct_with_spread(
            target,
            optional_3::from_value_3::<_, JSAny>(new_target),
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ConstructWithSpreadDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: ConstructWithSpreadDescriptorParameterIndices) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ConstructWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadAssembler) { ConstructWithSpreadAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ConstructWithSpread_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructWithSpreadBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructWithSpread_Baseline".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            120,
        );
        assembler.emit_builtin_prolog(builtin::ConstructWithSpread_Baseline);
        assembler.generate_construct_with_spread_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructWithSpreadBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructWithSpreadBaselineAssembler {
    pub unsafe fn generate_construct_with_spread_baseline_impl(&self) {
        let target = self.parameter(
            ConstructWithSpreadBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1399_VALUE.p() }),
        );
        let new_target = self.parameter(
            ConstructWithSpreadBaselineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1850_VALUE.p() }),
        );
        let spread = self.parameter(
            ConstructWithSpreadBaselineDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2064_VALUE.p() }),
        );
        let args_count = self
            .unchecked_parameter::<Int32T>(ConstructWithSpreadBaselineDescriptorParameterIndices::ActualArgumentsCount);
        let slot = self.unchecked_parameter::<TaggedIndex>(ConstructWithSpreadBaselineDescriptorParameterIndices::Slot);
        rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
        rt::object!(
            function_3<TNode<Union<Undefined, FeedbackVector>>>,
            t_2 = function_3::<TNode<Union<Undefined, FeedbackVector>>>::construct::<
                GenerateConstructWithSpreadBaselineImplClosure,
            >(GenerateConstructWithSpreadBaselineImplClosure { this_: self.p() })
        );
        self.build_construct_with_spread(
            target,
            new_target,
            spread,
            args_count,
            t.p(),
            t_2,
            slot,
            UpdateFeedbackMode::GuaranteedFeedback,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateConstructWithSpreadBaselineImplClosure {
    pub this_: Ptr<ConstructWithSpreadBaselineAssembler>,
}

impl GenerateConstructWithSpreadBaselineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_from_baseline() }
}

impl ConstructWithSpreadBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ConstructWithSpreadBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::parameter::<JSAny>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: ConstructWithSpreadBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ConstructWithSpreadBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadBaselineAssembler) {
        ConstructWithSpreadBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ConstructWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructWithSpreadWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructWithSpread_WithFeedback".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            134,
        );
        assembler.emit_builtin_prolog(builtin::ConstructWithSpread_WithFeedback);
        assembler.generate_construct_with_spread_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructWithSpreadWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructWithSpreadWithFeedbackAssembler {
    pub unsafe fn generate_construct_with_spread_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_187_VALUE.p() }),
        );
        let new_target = self.parameter::<JSAny>(
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_701_VALUE.p() }),
        );
        let spread = self.parameter::<JSAny>(
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_604_VALUE.p() }),
        );
        let args_count = self.unchecked_parameter::<Int32T>(
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::ActualArgumentsCount,
        );
        let context = self.parameter::<Context>(
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_463_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_986_VALUE.p() }),
        );
        let slot =
            self.unchecked_parameter::<TaggedIndex>(ConstructWithSpreadWithFeedbackDescriptorParameterIndices::Slot);
        rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
        rt::object!(
            function_3<TNode<Union<Undefined, FeedbackVector>>>,
            t_2 = function_3::<TNode<Union<Undefined, FeedbackVector>>>::construct::<
                GenerateConstructWithSpreadWithFeedbackImplClosure,
            >(GenerateConstructWithSpreadWithFeedbackImplClosure { feedback_vector })
        );
        self.build_construct_with_spread(
            target,
            new_target,
            spread,
            args_count,
            t.p(),
            t_2,
            slot,
            UpdateFeedbackMode::GuaranteedFeedback,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateConstructWithSpreadWithFeedbackImplClosure {
    pub feedback_vector: TNode<FeedbackVector>,
}

impl GenerateConstructWithSpreadWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.feedback_vector }
}

impl ConstructWithSpreadWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ConstructWithSpreadWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: ConstructWithSpreadWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ConstructWithSpreadWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadWithFeedbackAssembler) {
        ConstructWithSpreadWithFeedbackAssembler::destroy(&*this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn build_construct_with_spread(
        &self,
        target: TNode<JSAny>,
        new_target: TNode<JSAny>,
        spread: TNode<JSAny>,
        argc: TNode<Int32T>,
        context: Ptr<function_3<TNode<Context>>>,
        feedback_vector: Ptr<function_3<TNode<Union<Undefined, FeedbackVector>>>>,
        slot: TNode<TaggedIndex>,
        mode: UpdateFeedbackMode,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_construct_generic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_construct_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let eager_context = context.call();
        self.base_torque_generated_exported_macros_assembler.CollectConstructFeedback(
            eager_context,
            target,
            new_target,
            TNode::<Union<FeedbackVector, Undefined>>::from_t_node_undefined_union(feedback_vector.call()),
            slot,
            UpdateFeedbackMode::GuaranteedFeedback,
            if_construct_generic,
            if_construct_array,
            allocation_site,
        );
        self.bind(if_construct_array);
        self.goto(if_construct_generic); // Not implemented.
        self.bind(if_construct_generic);
        self.call_or_construct_with_spread(
            target,
            optional_3::from_value_3::<_, JSAny>(new_target),
            spread,
            argc,
            eager_context,
        );
    }
}

impl Generate {
    pub unsafe fn ConstructForwardAllArgs_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructForwardAllArgsBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructForwardAllArgs_Baseline".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            170,
        );
        assembler.emit_builtin_prolog(builtin::ConstructForwardAllArgs_Baseline);
        assembler.generate_construct_forward_all_args_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructForwardAllArgsBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructForwardAllArgsBaselineAssembler {
    pub unsafe fn generate_construct_forward_all_args_baseline_impl(&self) {
        let target = self.parameter(
            ConstructForwardAllArgsBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1981_VALUE.p() }),
        );
        let new_target = self.parameter(
            ConstructForwardAllArgsBaselineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1554_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(ConstructForwardAllArgsBaselineDescriptorParameterIndices::Slot);
        rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
        rt::object!(
            function_3<TNode<Union<Undefined, FeedbackVector>>>,
            t_2 = function_3::<TNode<Union<Undefined, FeedbackVector>>>::construct::<
                GenerateConstructForwardAllArgsBaselineImplClosure,
            >(GenerateConstructForwardAllArgsBaselineImplClosure { this_: self.p() })
        );
        self.build_construct_forward_all_args(target, new_target, t.p(), t_2, slot);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateConstructForwardAllArgsBaselineImplClosure {
    pub this_: Ptr<ConstructForwardAllArgsBaselineAssembler>,
}

impl GenerateConstructForwardAllArgsBaselineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_from_baseline() }
}

impl ConstructForwardAllArgsBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ConstructForwardAllArgsBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::parameter::<JSAny>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: ConstructForwardAllArgsBaselineDescriptorParameterIndices,
    ) -> TNode<TaggedIndex> {
        CodeAssembler::unchecked_parameter::<TaggedIndex>(self, index as i32)
    }
}

impl rt::Destroy for ConstructForwardAllArgsBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsBaselineAssembler) {
        ConstructForwardAllArgsBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ConstructForwardAllArgs_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructForwardAllArgsWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructForwardAllArgs_WithFeedback".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            181,
        );
        assembler.emit_builtin_prolog(builtin::ConstructForwardAllArgs_WithFeedback);
        assembler.generate_construct_forward_all_args_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(ConstructForwardAllArgsWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl ConstructForwardAllArgsWithFeedbackAssembler {
    pub unsafe fn generate_construct_forward_all_args_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_281_VALUE.p() }),
        );
        let new_target = self.parameter::<JSAny>(
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_561_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Slot);
        let feedback_vector = self.parameter::<FeedbackVector>(
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1730_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_619_VALUE.p() }),
        );
        rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
        rt::object!(
            function_3<TNode<Union<Undefined, FeedbackVector>>>,
            t_2 = function_3::<TNode<Union<Undefined, FeedbackVector>>>::construct::<
                GenerateConstructForwardAllArgsWithFeedbackImplClosure,
            >(GenerateConstructForwardAllArgsWithFeedbackImplClosure { feedback_vector })
        );
        self.build_construct_forward_all_args(target, new_target, t.p(), t_2, slot);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateConstructForwardAllArgsWithFeedbackImplClosure {
    pub feedback_vector: TNode<FeedbackVector>,
}

impl GenerateConstructForwardAllArgsWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.feedback_vector }
}

impl ConstructForwardAllArgsWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: ConstructForwardAllArgsWithFeedbackDescriptorParameterIndices,
    ) -> TNode<TaggedIndex> {
        CodeAssembler::unchecked_parameter::<TaggedIndex>(self, index as i32)
    }
}

impl rt::Destroy for ConstructForwardAllArgsWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsWithFeedbackAssembler) {
        ConstructForwardAllArgsWithFeedbackAssembler::destroy(&*this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn build_construct_forward_all_args(
        &self,
        target: TNode<JSAny>,
        new_target: TNode<JSAny>,
        context: Ptr<function_3<TNode<Context>>>,
        feedback_vector: Ptr<function_3<TNode<Union<Undefined, FeedbackVector>>>>,
        slot: TNode<TaggedIndex>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(self.base_code_assembler.p())
        );
        let eager_context = context.call();
        rt::object!(
            construct =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.base_torque_generated_exported_macros_assembler.CollectConstructFeedback(
            eager_context,
            target,
            new_target,
            TNode::<Union<FeedbackVector, Undefined>>::from_t_node_undefined_union(feedback_vector.call()),
            slot,
            UpdateFeedbackMode::GuaranteedFeedback,
            construct,
            construct,
            allocation_site,
        );
        self.bind(construct);
        self.tail_call_builtin_with_2_args::<JSAny, JSAny>(
            builtin::ConstructForwardAllArgs,
            TNode::from_t_node_context(eager_context),
            target,
            new_target,
        );
    }
}

impl Generate {
    pub unsafe fn FastNewClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = FastNewClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"FastNewClosure".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            211,
        );
        assembler.emit_builtin_prolog(builtin::FastNewClosure);
        assembler.generate_fast_new_closure_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureAssembler {
    pub base: ConstructorBuiltinsAssembler,
}

rt::derives!(FastNewClosureAssembler, base: ConstructorBuiltinsAssembler);

impl FastNewClosureAssembler {
    pub unsafe fn generate_fast_new_closure_impl(&self) {
        let shared_function_info = self.parameter::<SharedFunctionInfo>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_32::SharedFunctionInfo,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1294_VALUE.p() }),
        );
        let feedback_cell = self.parameter::<FeedbackCell>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_32::FeedbackCell,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_479_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_32::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2046_VALUE.p() }),
        );
        // Bump the closure counter encoded in the {feedback_cell}s map.
        {
            let feedback_cell_map = self.load_map(TNode::from_t_node_feedback_cell(feedback_cell));
            rt::object!(
                no_closures =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                one_closure =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                cell_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.is_no_closures_cell_map(
                    TNode::from_t_node_map(feedback_cell_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_385_VALUE.p() }),
                )),
                no_closures,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_one_closure_cell_map(
                    TNode::from_t_node_map(feedback_cell_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_93_VALUE.p() }),
                )),
                one_closure,
                GotoHint::None,
            );
            self.goto(cell_done);
            self.bind(no_closures);
            self.store_map_no_write_barrier(
                TNode::from_t_node_feedback_cell(feedback_cell),
                RootIndex::OneClosureCellMap,
            );
            self.goto(cell_done);
            self.bind(one_closure);
            // The transition from one to many closures under leap tiering requires
            // making sure that the dispatch_handle's code isn't context specialized for
            // the single closure. This is handled in the runtime.
            //
            // TODO(leszeks): We could fast path this for the case where the dispatch
            // handle either doesn't contain any code, or that code isn't context
            // specialized.
            self.tail_call_runtime_with_2_args_2::<SharedFunctionInfo, FeedbackCell>(
                FunctionId::NewClosure,
                TNode::from_t_node_context(context),
                shared_function_info,
                feedback_cell,
            );
            self.bind(cell_done);
        }
        // The calculation of |function_map_index| must be in sync with
        // SharedFunctionInfo::function_map_index().
        let flags = self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_shared_function_info(shared_function_info),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let function_map_index = self.signed_word_t(self.int_ptr_add_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 13, 5, u32, { BIT_FIELD_SHIFT_13 }, { BitField::<u32, 13, 5, u32>::MASK_U32 }>(TNode::from_t_node_uint32_t(flags))), TNode::from_t_node_int_ptr_t(self.int_ptr_constant(Context::FIRST_FUNCTION_MAP_INDEX as isize))));
        // Get the function map in the current native context and set that
        // as the map of the allocated object.
        let native_context = self.load_native_context(context);
        let function_map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell(TNode::from_t_node_native_context(native_context), function_map_index),
            Object,
            Map
        );
        // Create a new closure from the given function info in new space
        let instance_size_in_bytes = self.times_tagged_size(self.load_map_instance_size_in_words(function_map));
        let result = self.allocate(
            instance_size_in_bytes,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.store_map_no_write_barrier_map(result, function_map);
        self.initialize_js_object_body_no_slack_tracking(
            result,
            function_map,
            instance_size_in_bytes,
            JSFunctionWithoutPrototype::MIN_SIZE,
        );
        // Initialize the rest of the function.
        self.store_object_field_root(
            result,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.store_object_field_root(result, offset_of!(JSObject, elements) as i32, RootIndex::EmptyFixedArray);
        {
            // Set function prototype if necessary.
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                init_prototype =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_js_function_with_prototype_map(function_map)),
                init_prototype,
                done,
                BranchHint::None,
            );
            self.bind(init_prototype);
            self.store_object_field_root(
                result,
                offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                RootIndex::TheHoleValue,
            );
            self.goto(done);
            self.bind(done);
        }
        const { assert!(JSFunctionWithoutPrototype::MIN_SIZE == 7 * TAGGED_SIZE) };
        self.store_object_field_no_write_barrier_i32::<FeedbackCell, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            result,
            offset_of!(JSFunction, feedback_cell) as i32,
            feedback_cell,
        );
        self.store_object_field_no_write_barrier_i32::<SharedFunctionInfo, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(result, offset_of!(JSFunction, shared_function_info) as i32, shared_function_info);
        self.store_object_field_no_write_barrier_i32::<Context, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            result,
            offset_of!(JSFunction, context) as i32,
            context,
        );
        let dispatch_handle = self.load_object_field_as_2::<JSDispatchHandleT>(
            TNode::from_t_node_feedback_cell(feedback_cell),
            offset_of!(FeedbackCell, dispatch_handle) as i32,
        );
        self.store_object_field_no_write_barrier_i32::<JSDispatchHandleT, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            result,
            offset_of!(JSFunction, dispatch_handle) as i32,
            dispatch_handle,
        );
        self.return_(TNode::from_t_node_heap_object(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstructorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ConstructorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_32,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for FastNewClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastNewClosureAssembler) { FastNewClosureAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn FastNewObject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = FastNewObjectAssembler::construct(state));
        state.set_initial_debug_information(
            c"FastNewObject".p(),
            c"../../src/builtins/builtins-constructor-gen.cc".p(),
            309,
        );
        assembler.emit_builtin_prolog(builtin::FastNewObject);
        assembler.generate_fast_new_object_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewObjectAssembler {
    pub base: ConstructorBuiltinsAssembler,
}

rt::derives!(FastNewObjectAssembler, base: ConstructorBuiltinsAssembler);

impl FastNewObjectAssembler {
    pub unsafe fn generate_fast_new_object_impl(&self) {
        let context = self.parameter::<Context>(
            FastNewObjectDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1819_VALUE.p() }),
        );
        let target = self.parameter::<JSFunction>(
            FastNewObjectDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1261_VALUE.p() }),
        );
        let new_target = self.parameter::<JSReceiver>(
            FastNewObjectDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1966_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result = self.fast_new_object_with_call_runtime(context, target, new_target, call_runtime);
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(call_runtime);
        self.tail_call_runtime_with_2_args_2::<JSFunction, JSReceiver>(
            FunctionId::NewObject,
            TNode::from_t_node_context(context),
            target,
            new_target,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstructorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ConstructorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: FastNewObjectDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for FastNewObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastNewObjectAssembler) { FastNewObjectAssembler::destroy(&*this) }
}

impl ConstructorBuiltinsAssembler {
    pub unsafe fn fast_new_object(
        &self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        rt::object!(
            TypedCodeAssemblerVariable<JSObject>,
            var_obj = TypedCodeAssemblerVariable::<JSObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        var_obj.assign(self.fast_new_object_with_call_runtime(context, target, new_target, call_runtime));
        self.goto(end);
        self.bind(call_runtime);
        var_obj.assign(cast!(
            self,
            self.call_runtime_with_2_args_2::<Object, JSFunction, JSReceiver>(
                FunctionId::NewObject,
                TNode::from_t_node_context(context),
                target,
                new_target
            ),
            Object,
            JSObject
        ));
        self.goto(end);
        self.bind(end);
        var_obj.value()
    }

    pub unsafe fn fast_new_object_with_call_runtime(
        &self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
        call_runtime: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSObject> {
        // Verify that the new target is a JSFunction.
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_js_function_with_prototype(TNode::from_t_node_js_receiver(new_target))),
            call_runtime,
            GotoHint::None,
        );
        let new_target_func = cast!(self, new_target, JSReceiver, JSFunctionWithPrototype);
        // Fast path.

        // Load the initial map if it was already created.
        let initial_map = self.load_js_function_initial_map(
            TNode::<JSFunction>::from_t_node_js_function_with_prototype(new_target_func),
            call_runtime,
        );
        // Fall back to runtime if the target differs from the new target's
        // initial map constructor.
        let new_target_constructor = self.load_object_field(
            TNode::from_t_node_map(initial_map),
            offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_js_function(target),
                TNode::from_t_node_object(new_target_constructor),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1201_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        self.allocate_js_object_from_map(
            initial_map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::WithSlackTracking,
        )
    }

    pub unsafe fn fast_new_function_context(
        &self,
        scope_info: TNode<ScopeInfo>,
        slots: TNode<Uint32T>,
        context: TNode<Context>,
        scope_type: ScopeType,
        context_mode: ContextMode,
    ) -> TNode<Context> {
        let slots_intptr = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(slots)),
        ));
        let size = self.element_offset_from_index::<IntPtrT>(
            slots_intptr,
            ElementsKind::PACKED_ELEMENTS,
            Context::TODO_HEADER_SIZE,
        );
        // Create a new closure from the given function info in new space
        let mut function_context =
            self.unchecked_cast_t_node::<Context, HeapObject>(self.allocate_in_new_space(
                size,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ));
        let native_context = self.load_native_context(context);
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
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(TNode::from_t_node_native_context(native_context), index as i32),
            Object,
            Map
        );
        // Set up the header.
        self.store_map_no_write_barrier_map(TNode::from_t_node_context(function_context), map);
        let min_context_slots = self.int_ptr_constant(ContextField::MIN_CONTEXT_SLOTS as isize);
        // TODO(ishell): for now, length also includes MIN_CONTEXT_SLOTS.
        let length = self.int_ptr_add(slots_intptr, min_context_slots);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_context(function_context),
            offset_of!(Context, length) as i32,
            self.smi_tag(length),
        );
        self.store_object_field_no_write_barrier_i32::<ScopeInfo, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_context(function_context),
            Context::SCOPE_INFO_OFFSET,
            scope_info,
        );
        self.store_object_field_no_write_barrier_i32::<Context, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_context(function_context),
            Context::PREVIOUS_OFFSET,
            context,
        );
        // Initialize the varrest of the slots to undefined.
        let undefined = TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant());
        if matches!(context_mode, ContextMode::HasContextCells) {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    self.int_ptr_constant(Context::TODO_HEADER_SIZE as isize), self.base_code_assembler.p()
                )
            );
            let local_count = self.load_scope_info_context_local_count(scope_info);
            rt::object!(
                extension_field_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.load_scope_info_has_extension_field(scope_info)),
                extension_field_done,
                GotoHint::None,
            );
            self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                TNode::from_t_node_context(function_context),
                Context::EXTENSION_OFFSET,
                undefined,
            );
            offset.assign(self.int_ptr_add(offset.value(), self.int_ptr_constant(TAGGED_SIZE as isize)));
            self.goto(extension_field_done);
            self.bind(extension_field_done);
            let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[offset.cast()]), self.zone());
            self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(vars.p(), self.int_ptr_constant(0), local_count, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!({
                let function_context = function_context.p();
                move |index: *mut TNode<IntPtrT>| {
                    let mut index = *index;
                    let init_value = self.get_function_context_slot_initial_value(scope_info, index);
                    self.store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(TNode::from_t_node_context(*function_context), offset.value(), init_value);
                    offset.assign(self.int_ptr_add(offset.value(), self.int_ptr_constant(TAGGED_SIZE as isize)));
                }
            })).0), 1, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(
                    self.int_ptr_equal(
                        TNode::from_t_node_int_ptr_t(offset.value()),
                        TNode::from_t_node_int_ptr_t(size),
                    ),
                ),
                done,
                GotoHint::None,
            );
            // We store another undefined for function variables that are stored in the
            // last slot of the context.
            self.store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                TNode::from_t_node_context(function_context),
                offset.value(),
                undefined,
            );
            // Check that this is indeed the last slot.
            self.goto(done);
            self.bind(done);
            function_context
        } else {
            rt::dcheck!(matches!(context_mode, ContextMode::NoContextCells));
            let start_offset = self.int_ptr_constant(Context::TODO_HEADER_SIZE as isize);
            let vars = CodeAssemblerVariableList::with_size_usize_zone(0, self.zone());
            self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(vars.p(), start_offset, size, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(move |offset: *mut TNode<IntPtrT>| {
                let offset = *offset;
                self.store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(TNode::from_t_node_context(function_context), offset, undefined);
            })).0), TAGGED_SIZE, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
            function_context
        }
    }

    pub unsafe fn create_regexp_literal(
        &self,
        maybe_feedback_vector: TNode<HeapObject>,
        slot: TNode<TaggedIndex>,
        pattern: TNode<Object>,
        flags: TNode<Smi>,
        context: TNode<Context>,
    ) -> TNode<JSRegExp> {
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_435_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSRegExp>,
            result = TypedCodeAssemblerVariable::<JSRegExp>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP as u8 },
            >(self.base_code_assembler.p())
        );
        let feedback_vector = cast!(self, maybe_feedback_vector, HeapObject, FeedbackVector);
        let literal_site =
            cast!(self, self.load_feedback_vector_slot::<TaggedIndex>(feedback_vector, slot, 0), MaybeObject, Object);
        self.goto_if_not(TNode::from_t_node(self.has_boilerplate(literal_site)), call_runtime, GotoHint::None);
        const { assert!(offset_of!(JSRegExp, data) == JSObject::HEADER_SIZE as usize) };
        const { assert!(offset_of!(JSRegExp, flags) == offset_of!(JSRegExp, data) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::HEADER_SIZE as usize == offset_of!(JSRegExp, flags) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::LAST_INDEX_OFFSET == JSRegExp::HEADER_SIZE) };
        rt::dcheck!(JSRegExp::size() == JSRegExp::LAST_INDEX_OFFSET + TAGGED_SIZE);
        let boilerplate = cast!(self, literal_site, Object, RegExpBoilerplateDescription);
        let new_object = self.allocate_i32(
            JSRegExp::size(),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        // Initialize Object fields.
        let regexp_function = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(self.load_native_context(context)),
                ContextField::REGEXP_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(regexp_function), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        self.store_map_no_write_barrier_map(new_object, initial_map);
        // Initialize JSReceiver fields.
        self.store_object_field_root(
            new_object,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        // Initialize JSObject fields.
        self.store_object_field_root(new_object, offset_of!(JSObject, elements) as i32, RootIndex::EmptyFixedArray);
        // Initialize JSRegExp fields.
        self.store_trusted_pointer_field(
            new_object,
            offset_of!(JSRegExp, data) as i32,
            REGEXP_DATA_TRUSTED_POINTER_TAG,
            TNode::from_t_node_regexp_data(self.load_trusted_pointer_from_object::<RegExpData, 16>(
                TNode::<HeapObject>::from_t_node_regexp_boilerplate_description(boilerplate),
                offset_of!(RegExpBoilerplateDescription, data) as i32,
            )),
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            new_object,
            offset_of!(JSRegExp, flags) as i32,
            self.load_object_field(
                TNode::<HeapObject>::from_t_node_regexp_boilerplate_description(boilerplate),
                offset_of!(RegExpBoilerplateDescription, flags) as i32,
            ),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            new_object,
            JSRegExp::LAST_INDEX_OFFSET,
            self.smi_constant_i32(JSRegExp::INITIAL_LAST_INDEX_VALUE),
        );
        result.assign(cast!(self, new_object, HeapObject, JSRegExp));
        self.goto(end);
        self.bind(call_runtime);
        result.assign(cast!(
            self,
            self.call_runtime_t_node_t_node::<HeapObject, TaggedIndex, Smi>(
                FunctionId::CreateRegExpLiteral,
                TNode::from_t_node_context(context),
                maybe_feedback_vector,
                slot,
                pattern,
                flags
            ),
            Object,
            JSRegExp
        ));
        self.goto(end);
        self.bind(end);
        result.value()
    }

    pub unsafe fn create_shallow_array_literal(
        &self,
        feedback_vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        context: TNode<Context>,
        allocation_site_mode: AllocationSiteMode,
        call_runtime: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSArray> {
        let maybe_allocation_site =
            cast!(self, self.load_feedback_vector_slot::<TaggedIndex>(feedback_vector, slot, 0), MaybeObject, Object);
        self.goto_if_not(TNode::from_t_node(self.has_boilerplate(maybe_allocation_site)), call_runtime, GotoHint::None);
        let allocation_site = cast!(self, maybe_allocation_site, Object, AllocationSite);
        let boilerplate = cast!(self, self.load_boilerplate(allocation_site), JSObject, JSArray);
        if matches!(allocation_site_mode, AllocationSiteMode::TRACK_ALLOCATION_SITE) {
            self.clone_fast_js_array(
                context,
                boilerplate,
                optional_3::from_value_2(allocation_site),
                HoleConversionMode::DontConvert,
            )
        } else {
            self.clone_fast_js_array(
                context,
                boilerplate,
                optional_3::from_nullopt_t(NULLOPT),
                HoleConversionMode::DontConvert,
            )
        }
    }

    pub unsafe fn create_empty_array_literal(
        &self,
        feedback_vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        context: TNode<Context>,
    ) -> TNode<JSArray> {
        // Array literals always have a valid AllocationSite to properly track
        // elements transitions.
        let maybe_allocation_site =
            cast!(self, self.load_feedback_vector_slot::<TaggedIndex>(feedback_vector, slot, 0), MaybeObject, Object);
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            allocation_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            create_empty_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            initialize_allocation_site =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_allocation_site))),
            initialize_allocation_site,
            GotoHint::None,
        );
        allocation_site.assign(cast!(self, maybe_allocation_site, Object, AllocationSite));
        self.goto(create_empty_array);
        // TODO(cbruni): create the AllocationSite in CSA.
        self.bind(initialize_allocation_site);
        // TODO(v8:10047): pass slot as TaggedIndex here
        allocation_site.assign(self.create_allocation_site_in_feedback_vector(
            feedback_vector,
            self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.tagged_index_to_int_ptr(slot))),
        ));
        self.goto(create_empty_array);
        self.bind(create_empty_array);
        let kind = self.load_elements_kind_allocation_site(allocation_site.value());
        let native_context = self.load_native_context(context);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadJSArrayElementsMap".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_213_VALUE.p() }),
        ));
        let array_map = self.load_js_array_elements_map(kind, native_context);
        let zero_intptr = self.int_ptr_constant(0);
        let zero = self.smi_constant_i32(0);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Allocate JSArray".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1121_VALUE.p() }),
        ));
        let result = self.allocate_js_array_int_ptr_t_allocation_site(
            get_initial_fast_elements_kind(),
            array_map,
            zero_intptr,
            zero,
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.goto_if(
            TNode::from_t_node(
                self.elements_kind_equal(kind, self.int32_constant(ElementsKind::TERMINAL_FAST_ELEMENTS_KIND as i32)),
            ),
            done,
            GotoHint::None,
        );
        self.record_allocation_site_in_cache(result, allocation_site.value());
        self.goto(done);
        self.bind(done);
        result
    }

    pub unsafe fn create_shallow_object_literal(
        &self,
        feedback_vector: TNode<FeedbackVector>,
        slot: TNode<TaggedIndex>,
        call_runtime: Ptr<CodeAssemblerLabel>,
    ) -> TNode<HeapObject> {
        let maybe_allocation_site =
            cast!(self, self.load_feedback_vector_slot::<TaggedIndex>(feedback_vector, slot, 0), MaybeObject, Object);
        self.goto_if_not(TNode::from_t_node(self.has_boilerplate(maybe_allocation_site)), call_runtime, GotoHint::None);
        let allocation_site = cast!(self, maybe_allocation_site, Object, AllocationSite);
        let boilerplate = self.load_boilerplate(allocation_site);
        self.create_shallow_object_literal_js_object(boilerplate, call_runtime, false)
    }

    pub unsafe fn create_shallow_object_literal_js_object(
        &self,
        boilerplate: TNode<JSObject>,
        call_runtime: Ptr<CodeAssemblerLabel>,
        bailout_if_dictionary_properties: bool,
    ) -> TNode<HeapObject> {
        let boilerplate_map = self.load_map(TNode::from_t_node_js_object(boilerplate));
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_properties = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        {
            let bit_field_3 = self.load_map_bit_field3(boilerplate_map);
            self.goto_if(
                TNode::from_t_node(
                    self.is_set_word32::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(
                        bit_field_3,
                    )),
                ),
                call_runtime,
                GotoHint::None,
            );
            // Directly copy over the property store for dict-mode boilerplates.
            rt::object!(
                if_dictionary =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(
                    self.is_set_word32::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(
                        bit_field_3,
                    )),
                ),
                if_dictionary,
                if_fast,
                BranchHint::None,
            );
            self.bind(if_dictionary);
            if bailout_if_dictionary_properties {
                self.goto(call_runtime);
            } else {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"Copy dictionary properties".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1249_VALUE.p() }),
                ));
                var_properties.assign(TNode::<HeapObject>::from_t_node_name_dictionary(self.copy_name_dictionary(
                    cast!(
                        self,
                        self.load_slow_properties(TNode::from_t_node_js_object(boilerplate)),
                        HeapObject,
                        NameDictionary
                    ),
                    call_runtime,
                )));
                // Slow objects have no in-object properties.
                self.goto(done);
            }
            self.bind(if_fast);
            // TODO(cbruni): support copying out-of-object properties.
            // (CreateObjectFromSlowBoilerplate needs to handle them, too.)
            let boilerplate_properties = self.load_fast_properties(TNode::from_t_node_js_object(boilerplate), false);
            self.goto_if_not(
                TNode::from_t_node(self.is_empty_fixed_array(
                    TNode::from_t_node_heap_object(boilerplate_properties),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_698_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            var_properties
                .assign(TNode::<HeapObject>::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
            self.goto(done);
            self.bind(done);
        }
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(self.base_code_assembler.p())
        );
        {
            // Copy the elements backing store, assuming that it's flat.
            rt::object!(
                if_empty_fixed_array =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_copy_elements =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let boilerplate_elements = self.load_elements(boilerplate);
            self.branch_integral_t(
                TNode::from_t_node(self.is_empty_fixed_array(
                    TNode::from_t_node_fixed_array_base(boilerplate_elements),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2005_VALUE.p() }),
                )),
                if_empty_fixed_array,
                if_copy_elements,
                BranchHint::None,
            );
            self.bind(if_empty_fixed_array);
            var_elements.assign(boilerplate_elements);
            self.goto(done);
            self.bind(if_copy_elements);
            let flags = extract_fixed_array_flag::ALL_FIXED_ARRAYS;
            var_elements.assign(self.clone_fixed_array(boilerplate_elements, Flags::from_flag(flags)));
            self.goto(done);
            self.bind(done);
        }
        // Ensure new-space allocation for a fresh JSObject so we can skip write
        // barriers when copying all object fields.
        const { assert!(JSObject::MAX_INSTANCE_SIZE < MAX_REGULAR_HEAP_OBJECT_SIZE) };
        let instance_size = self.times_tagged_size(self.load_map_instance_size_in_words(boilerplate_map));
        let copy = self.unchecked_cast_t_node::<HeapObject, HeapObject>(self.allocate_in_new_space(
            instance_size,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        ));
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Initialize Literal Copy".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1632_VALUE.p() }),
        ));
        // Initialize Object fields.
        self.store_map_no_write_barrier_map(copy, boilerplate_map);
        self.store_object_field_no_write_barrier_i32::<HeapObject, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            copy,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            var_properties.value(),
        );
        self.store_object_field_no_write_barrier_i32::<FixedArrayBase, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            copy,
            offset_of!(JSObject, elements) as i32,
            var_elements.value(),
        );
        {
            // Copy over in-object properties.
            rt::object!(
                continue_with_write_barrier =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                done_init =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    self.int_ptr_constant(JSObject::HEADER_SIZE as isize), self.base_code_assembler.p()
                )
            );
            {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"Copy in-object properties fast".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1590_VALUE.p() }),
                ));
                rt::object!(
                    continue_fast = CodeAssemblerLabel::construct_with_merged_variable(
                        self.base_code_assembler.p(),
                        offset.cast(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.int_ptr_equal(
                        TNode::from_t_node_int_ptr_t(offset.value()),
                        TNode::from_t_node_int_ptr_t(instance_size),
                    )),
                    done_init,
                    continue_fast,
                    BranchHint::None,
                );
                self.bind(continue_fast);
                let field = self.load_object_field_int_ptr_t(TNode::from_t_node_js_object(boilerplate), offset.value());
                rt::object!(
                    store_field = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(field))),
                    store_field,
                    GotoHint::None,
                );
                // TODO(leszeks): Read the field descriptor to decide if this heap
                // number is mutable or not.
                let field_map = self.load_map(cast!(self, field, Object, HeapObject));
                self.goto_if(
                    TNode::from_t_node(self.is_heap_number_map(
                        TNode::from_t_node_map(field_map),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1494_VALUE.p() }),
                    )),
                    continue_with_write_barrier,
                    GotoHint::None,
                );
                self.goto_if(
                    TNode::from_t_node(self.is_uninitialized_heap_number_map(
                        TNode::from_t_node_map(field_map),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1678_VALUE.p() }),
                    )),
                    continue_with_write_barrier,
                    GotoHint::None,
                );
                self.goto(store_field);
                self.bind(store_field);
                self.store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                    copy,
                    offset.value(),
                    field,
                );
                offset.assign(self.int_ptr_add(offset.value(), self.int_ptr_constant(TAGGED_SIZE as isize)));
                self.branch_integral_t(
                    TNode::from_t_node(self.word_not_equal(
                        TNode::from_t_node_int_ptr_t(offset.value()),
                        TNode::from_t_node_int_ptr_t(instance_size),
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
            self.bind(continue_with_write_barrier);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"Copy in-object properties slow".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1706_VALUE.p() }),
            ));
            self.build_fast_loop(offset.value(), instance_size, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(move |offset: *mut TNode<IntPtrT>| {
                let offset = *offset;
                // TODO(ishell): value decompression is not necessary here.
                let field = self.load_object_field_int_ptr_t(TNode::from_t_node_js_object(boilerplate), offset);
                self.store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(copy, offset, field);
            })).0), TAGGED_SIZE, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
            self.copy_mutable_heap_numbers_in_object(copy, offset.value(), instance_size);
            self.goto(done_init);
            self.bind(done_init);
        }
        copy
    }

    /// Used by the create_empty_object_literal bytecode and the Object constructor.
    pub unsafe fn create_empty_object_literal(&self, context: TNode<Context>) -> TNode<JSObject> {
        let native_context = self.load_native_context(context);
        let map = self.load_object_function_initial_map(native_context);
        // Ensure that slack tracking is disabled for the map.
        const { assert!(Map::NO_SLACK_TRACKING == 0) };
        let empty_fixed_array = TNode::from_t_node_read_only(self.empty_fixed_array_constant());
        let result = self.allocate_js_object_from_map(
            map,
            optional_3::from_value_3::<_, FixedArray>(empty_fixed_array),
            optional_3::from_value_2(empty_fixed_array),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        result
    }

    pub unsafe fn copy_mutable_heap_numbers_in_object(
        &self,
        copy: TNode<HeapObject>,
        start_offset: TNode<IntPtrT>,
        end_offset: TNode<IntPtrT>,
    ) {
        // Iterate over all object properties of a freshly copied object and
        // duplicate mutable heap numbers.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Copy mutable HeapNumber values".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1762_VALUE.p() }),
        ));
        self.build_fast_loop(
            start_offset,
            end_offset,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(
                    move |offset: *mut TNode<IntPtrT>| {
                        let offset = *offset;
                        let field = self.load_object_field_int_ptr_t(copy, offset);
                        rt::object!(
                            copy_heap_number = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::Deferred
                            )
                        );
                        rt::object!(
                            copy_uninitialized_heap_number = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::Deferred
                            )
                        );
                        rt::object!(
                            continue_loop = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::NonDeferred
                            )
                        );
                        // We only have to clone complex field values.
                        self.goto_if(
                            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(field))),
                            continue_loop,
                            GotoHint::None,
                        );
                        // TODO(leszeks): Read the field descriptor to decide if this heap
                        // number is mutable or not.
                        let field_map = self.load_map(cast!(self, field, Object, HeapObject));
                        self.goto_if(
                            TNode::from_t_node(self.is_heap_number_map(
                                TNode::from_t_node_map(field_map),
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1165_VALUE.p() }),
                            )),
                            copy_heap_number,
                            GotoHint::None,
                        );
                        self.branch_integral_t(
                            TNode::from_t_node(self.is_uninitialized_heap_number_map(
                                TNode::from_t_node_map(field_map),
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1826_VALUE.p() }),
                            )),
                            copy_uninitialized_heap_number,
                            continue_loop,
                            BranchHint::None,
                        );
                        self.bind(copy_heap_number);
                        let double_value = self.load_heap_number_value(cast!(self, field, Object, HeapObject));
                        let heap_number = self.allocate_heap_number_with_value(double_value);
                        self.store_object_field_int_ptr_t_object(
                            copy,
                            offset,
                            TNode::from_t_node_heap_number(heap_number),
                        );
                        self.goto(continue_loop);
                        self.bind(copy_uninitialized_heap_number);
                        let heap_number = self.allocate_uninitialized_heap_number();
                        self.store_object_field_int_ptr_t_object(
                            copy,
                            offset,
                            TNode::<Object>::from_t_node_uninitialized_heap_number(heap_number),
                        );
                        self.goto(continue_loop);
                        self.bind(continue_loop);
                    }
                ))
                .0,
            ),
            TAGGED_SIZE,
            CodeStubAssembler::NO_LOOP_UNROLLING,
            IndexAdvanceMode::Post,
        );
    }
}
