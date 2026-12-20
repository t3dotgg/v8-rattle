// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::__libcpp_verbose_abort_ade8d;
use crate::include::v8_platform::JobDelegate;
use crate::lib::__exception::exception::exception;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_r_Lambda_ref_355_e4007,
    __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_61473,
    __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_f5b50,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::typeinfo::type_info;
use crate::src::base::flags::Flags;
use crate::src::base::once::CallOnce_Lambda;
use crate::src::base::platform::platform_linux::{
    FindEnclosingMapping_Lambda, GetSharedLibraryAddresses_Lambda, MemoryRegion,
};
use crate::src::common::globals::VariableMode;
#[cfg(feature = "benchmarks")]
use crate::lib::__memory::unique_ptr::unique_ptr_ThreadRunnerBase;
#[cfg(feature = "builtins")]
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_471a3,
    __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_7792f,
    __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_78ac9,
    __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_4c5cd, __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_90301,
    __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_d3b35, __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_dbf41,
    __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__be593,
    __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__c75a1,
    __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__e94f3, __invoke_r_TNode_Context_ref,
    __invoke_r_TNode_Float64T_ref, __invoke_r_TNode_Smi_ref,
};
#[cfg(feature = "builtins")]
use crate::lib::__utility::pair::pair_TNode_JSFunction_3615;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_collections_gen::{
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda,
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda,
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_string_gen::{
    StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087,
    StringBuiltinsAssembler_CopyStringCharacters_Lambda,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, CodeStubAssembler_BuildFastArrayForEach_Lambda,
    CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda, CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412,
    CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421, CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433,
};
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler::{
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234, UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251,
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::CodeGen;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::__Cr_vector_Statement_ptr_35b77;
#[cfg(feature = "torque_base")]
use crate::imports::{__Cr_dtor_577b3, bad_function_call_VTABLE};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::builtin::void_TYPE_INFO;
#[cfg(feature = "unittests")]
use crate::lib::__type_traits::invoke::__invoke_r_ActionAdaptor_ref_Isolate_ptr_ref_T_355;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_FuzzBinopOp;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::TestSequence;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action_IgnoreArgs, OnceAction_StdFunctionAdaptor, ReturnAction_Impl,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::TypedExpectation_ActionAdaptor;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{CrashKeySize, GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
use crate::include::v8_fast_api_calls::CFunctionInfo;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, MaybeLocal};
#[cfg(feature = "v8")]
use crate::include::v8_maybe::Maybe;
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainTime,
};
#[cfg(feature = "v8")]
use crate::lib::__type_traits::invoke::{__invoke_r_OpIndex_ref, __invoke_r_ostream_ref};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::result;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::DeclarationScope;
#[cfg(feature = "v8")]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::label::{Label, Label_Distance};
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, RawPtrT, TNode, TNode_Number, Uint16T, Uint32T, UintPtrT, Word32T,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::TopLevelLiveRange;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, TypedCodeAssemblerVariable};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducer_Reduction;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_assembler::GraphAssemblerLabel_0;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::Reduction;
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::{NodeObserver_Observation, ObservableNodeState};
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Graph;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::phase::PipelineData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer_Analyze_Lambda, TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug_scopes::ScopeIterator_ScopeType;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ParallelItem;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::debug_objects::DebugInfo;
#[cfg(feature = "v8")]
use crate::src::objects::dictionary::NameDictionary;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::EphemeronHashTable;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Smi, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_index::TaggedIndex;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, JSAnyNotSmi};
#[cfg(feature = "v8")]
use crate::src::parsing::parse_info::ParseInfo;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::{Float32, Float64};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_function_call {
    pub base: exception,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for bad_function_call {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_function_call) { __Cr_dtor_577b3(this) }
}

impl bad_function_call {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: exception::new() };
        this.base.vptr = (bad_function_call_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___throw_bad_function_call_60a50() -> ! {
    let thrown_1 = rt::exception::<bad_function_call>();
    *thrown_1 = bad_function_call::new();
    rt::throw(thrown_1, &[rt::Kind(c"NSt4__Cr17bad_function_callE", 0), rt::Kind(c"St9exception", 0)]);
    rt::uncaught()
}

#[inline]
pub unsafe fn __Cr___throw_bad_function_call_d0da3() -> ! {
    __libcpp_verbose_abort_ade8d(c"bad_function_call was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __maybe_derive_from_unary_function {
    pub _empty: u8,
}

impl __maybe_derive_from_unary_function {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

pub unsafe fn __is_null<T: Copy>(p1: T) -> bool { false }

pub unsafe fn __function___is_null_fn_105_2f88f<T: Copy>(__ptr: Option<unsafe fn(T) -> bool>) -> bool {
    !__ptr.is_some()
}

pub unsafe fn __function___is_null_fn_105_9d831<T: Copy, U: Copy, V: Copy>(
    __ptr: Option<unsafe fn(T, U) -> V>,
) -> bool {
    !__ptr.is_some()
}

pub unsafe fn __function___is_null_fn_105_b7f43<T: Copy>(__ptr: Option<unsafe fn(*mut T)>) -> bool { !__ptr.is_some() }

pub unsafe fn __is_null_member(__ptr: rt::MemberFn) -> bool { !__ptr.is_some() }

/// Storage for a functor object, to be used with __policy to manage copy and
/// destruction.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __policy_storage {
    pub __small: [i8; size_of::<*mut rt::c_void>() * 2],
}

impl __policy_storage {
    #[inline(always)]
    pub unsafe fn __large(&self) -> *mut *mut rt::c_void { &raw const self.__small as *mut *mut rt::c_void }
}

/// Policy contains information about how to copy, destroy, and move the
/// underlying functor. You can think of it as a vtable of sorts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy {
    /// Used to copy or destroy __large values. null for trivial objects.
    pub __clone: Option<unsafe extern "C" fn(*const rt::c_void) -> *mut rt::c_void>,
    pub __destroy: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    /// True if this is the null policy (no value).
    pub __is_null: bool,
    /// The target type. May be null if RTTI is disabled.
    pub __type_info: *const type_info,
}

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __create() -> *const Self { __policy___create___policy.p() }

    #[inline]
    pub unsafe fn __function___large_clone_void_ptr_411_3ddb3<_Fun: Copy>(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const _Fun;
        rt::new_at(rt::operator_new(size_of::<_Fun>()) as *mut _Fun, *f) as *mut rt::c_void
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __function___large_clone_void_ptr_411_19303<T: Copy, U: Copy>(
        __s: *const rt::c_void,
    ) -> *mut rt::c_void {
        let f = __s as *const Action_IgnoreArgs<ReturnAction_Impl<T, U>>;
        rt::new_at(
            rt::operator_new(size_of::<Action_IgnoreArgs<ReturnAction_Impl<T, U>>>())
                as *mut Action_IgnoreArgs<ReturnAction_Impl<T, U>>,
            Action_IgnoreArgs::<ReturnAction_Impl<T, U>>::testing_new_T_c3051(*f),
        ) as *mut rt::c_void
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __function___large_clone_void_ptr_411_dab41<T: Copy>(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const OnceAction_StdFunctionAdaptor<T>;
        rt::new_at(
            rt::operator_new(size_of::<OnceAction_StdFunctionAdaptor<T>>()) as *mut OnceAction_StdFunctionAdaptor<T>,
            OnceAction_StdFunctionAdaptor::<T>::testing_new_T_888c1(*f),
        ) as *mut rt::c_void
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __function___large_clone_void_ptr_411_a26c3<T: Copy>(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const TypedExpectation_ActionAdaptor<T>;
        rt::new_at(
            rt::operator_new(size_of::<TypedExpectation_ActionAdaptor<T>>()) as *mut TypedExpectation_ActionAdaptor<T>,
            TypedExpectation_ActionAdaptor::<T>::internal_new_ActionAdaptor_ref_fec05(*f),
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn __function___large_destroy_void_ptr_417_d559d<_Fun: Copy>(__s: *mut rt::c_void) {
        if !(__s as *mut _Fun).is_null() {
            rt::operator_delete(__s);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __function___large_destroy_void_ptr_417_cd3cb<T: Copy, U: Copy>(__s: *mut rt::c_void) {
        if !(__s as *mut Action_IgnoreArgs<ReturnAction_Impl<T, U>>).is_null() {
            Action_IgnoreArgs::<ReturnAction_Impl<T, U>>::dtor(__s as *mut Action_IgnoreArgs<ReturnAction_Impl<T, U>>);
            rt::operator_delete(__s);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __function___large_destroy_void_ptr_417_ba2ad<T: Copy>(__s: *mut rt::c_void) {
        if !(__s as *mut OnceAction_StdFunctionAdaptor<T>).is_null() {
            OnceAction_StdFunctionAdaptor::<T>::dtor(__s as *mut OnceAction_StdFunctionAdaptor<T>);
            rt::operator_delete(__s);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __function___large_destroy_void_ptr_417_e3bef<T: Copy>(__s: *mut rt::c_void) {
        if !(__s as *mut TypedExpectation_ActionAdaptor<T>).is_null() {
            TypedExpectation_ActionAdaptor::<T>::dtor(__s as *mut TypedExpectation_ActionAdaptor<T>);
            rt::operator_delete(__s);
        }
    }
}

pub static __policy___create___policy: rt::Const<__policy> = rt::Const::new(rt::zeroed());

impl __policy {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __function___create_empty_3616a() -> *const Self {
        __function___policy___create_empty___policy_396_0f870.p()
    }

    #[inline]
    pub unsafe fn __function___create_empty_0c0a7() -> *const Self {
        __function___policy___create_empty___policy_396_280bc.p()
    }
}

#[cfg(feature = "torque_base")]
pub static __function___policy___create_empty___policy_396_0f870: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: true,
    __type_info: void_TYPE_INFO.p() as *const type_info,
});

pub static __function___policy___create_empty___policy_396_280bc: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: true,
    __type_info: std::ptr::null::<type_info>(),
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy_func<T> {
    /// Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<T>,
    /// The policy that describes how to move / copy / destroy __buf_. Never
    /// null, even if the function is empty.
    pub __policy_: *const __policy,
}

pub type __function___policy_func_fn_7cd81 = __policy_func<unsafe fn(*const __policy_storage, *const i8) -> bool>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_c2008 =
    __policy_func<unsafe fn(*const __policy_storage, *const FakeComponent) -> bool>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_9497b =
    __policy_func<unsafe fn(*const __policy_storage, *const Generator) -> bool>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_384ba = __policy_func<unsafe fn(*const __policy_storage, *const Mutator) -> bool>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_d20ba = __policy_func<unsafe fn(*const __policy_storage, *const Program) -> bool>;

pub type __function___policy_func_fn_371f9 =
    __policy_func<unsafe fn(*const __policy_storage, *const basic_string<i8>) -> bool>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_28573 =
    __policy_func<unsafe fn(*const __policy_storage, *const vector_FuzzBinopOp) -> bool>;

pub type __function___policy_func_fn_e58e7 =
    __policy_func<unsafe fn(*const __policy_storage, *const Flags<i32>) -> bool>;

pub type __function___policy_func_fn_d59a6 =
    __policy_func<unsafe fn(*const __policy_storage, *const MemoryRegion) -> bool>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_c15d0 = __policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool>;

pub type __function___policy_func_fn_c8253 = __policy_func<unsafe fn(*const __policy_storage, i32) -> bool>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_7ebc8 = __policy_func<unsafe fn(*const __policy_storage, *mut Node) -> bool>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_fe41b =
    __policy_func<unsafe fn(*const __policy_storage, *mut ostream, *const Graph, *mut BlockIndex) -> bool>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_c5277 =
    __policy_func<unsafe fn(*const __policy_storage, *mut ostream, *const Graph, *mut OpIndex) -> bool>;

pub type __function___policy_func_fn_a951d =
    __policy_func<unsafe fn(*const __policy_storage, *mut basic_string_view<i8, char_traits_i8>) -> bool>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_b1ca8 = __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> bool>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_410b6 =
    __policy_func<unsafe fn(*const __policy_storage, *mut FunctionRef<unsafe fn(usize) -> bool>) -> bool>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_e11aa = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut DirectHandle<String_>,
        *mut DirectHandle<Object>,
        ScopeIterator_ScopeType,
    ) -> bool,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_88bf0 = __policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool>;

pub type __function___policy_func_fn_9704c = __policy_func<unsafe fn(*const __policy_storage, u8) -> bool>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_aa9b1 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Tagged_HeapObject) -> bool>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_b87aa =
    __policy_func<unsafe fn(*const __policy_storage, *mut TopLevelLiveRange) -> bool>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_3f715 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashMap>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_ec481 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashSet>>;

pub type __function___policy_func_fn_b275c = __policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64>;

pub type __function___policy_func_fn_ea4c8 = __policy_func<unsafe fn(*const __policy_storage, f32) -> f64>;

pub type __function___policy_func_fn_8ea88 =
    __policy_func<unsafe fn(*const __policy_storage, i32, isize, f32, f64) -> f64>;

pub type __function___policy_func_fn_ea5a4 = __policy_func<unsafe fn(*const __policy_storage, isize) -> f64>;

pub type __function___policy_func_fn_01cd6 = __policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32>;

pub type __function___policy_func_fn_500a3 = __policy_func<unsafe fn(*const __policy_storage, i32) -> i32>;

pub type __function___policy_func_fn_0c7d8 = __policy_func<unsafe fn(*const __policy_storage, i32, i32) -> i32>;

pub type __function___policy_func_fn_0ce49 =
    __policy_func<unsafe fn(*const __policy_storage, i32, i32, *mut bool) -> i32>;

pub type __function___policy_func_fn_8a1fd = __policy_func<unsafe fn(*const __policy_storage, f64) -> isize>;

pub type __function___policy_func_fn_1e86d = __policy_func<unsafe fn(*const __policy_storage, isize) -> isize>;

pub type __function___policy_func_fn_36b73 =
    __policy_func<unsafe fn(*const __policy_storage, isize, isize, *mut bool) -> isize>;

pub type __function___policy_func_fn_c9dfa = __policy_func<unsafe fn(*const __policy_storage, i16, i16) -> i16>;

pub type __function___policy_func_fn_cfaa8 =
    __policy_func<unsafe fn(*const __policy_storage) -> __Cr_optional_15d95<i32>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_4a01e =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<NativeContext>) -> pair_TNode_JSFunction_3615>;

pub type __function___policy_func_fn_97b6c =
    __policy_func<unsafe fn(*mut basic_string<i8>, *const __policy_storage, *const i8)>;

#[cfg(feature = "benchmarks")]
pub type __function___policy_func_fn_8bc50 =
    __policy_func<unsafe fn(*const __policy_storage, i32) -> unique_ptr_ThreadRunnerBase>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_b9279 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_eca2b = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_caa37 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_59ac6 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_8f017 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_9d0bc = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_c5b02 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_5ab61 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_ed4a0 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_681f1 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_046b9 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_814d0 = __policy_func<
    unsafe fn(
        *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_7b132 = __policy_func<
    unsafe fn(
        *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_cf594 = __policy_func<
    unsafe fn(
        *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    ),
>;

pub type __function___policy_func_fn_6609a = __policy_func<unsafe fn(*const __policy_storage, u32, u32) -> u32>;

pub type __function___policy_func_fn_7f598 = __policy_func<unsafe fn(*const __policy_storage, usize) -> usize>;

pub type __function___policy_func_fn_96cda = __policy_func<unsafe fn(*const __policy_storage, u16, u16) -> u16>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_f8191 = __policy_func<
    unsafe fn(*const __policy_storage, *mut Isolate, *mut Local<crate::include::v8_object::Object>) -> Maybe<bool>,
>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_52ef5 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local<SharedArrayBuffer>) -> Maybe<u32>>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_d989e =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> MaybeLocal<crate::include::v8_object::Object>>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_252ac =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, u32) -> MaybeLocal<SharedArrayBuffer>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_e53eb = __policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<Value>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_04e56 = __policy_func<unsafe fn(*const __policy_storage, *mut Float32) -> Float32>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_f5b18 = __policy_func<unsafe fn(*const __policy_storage, *mut Float64) -> Float64>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_2b223 = __policy_func<
    unsafe fn(*const __policy_storage, *mut crate::src::execution::isolate::Isolate, i32) -> Handle<NameDictionary>,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_906ab = __policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_f7572 = __policy_func<
    unsafe fn(*const __policy_storage, *mut crate::src::execution::isolate::Isolate, i32) -> Handle<OrderedHashMap>,
>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_acb45 = __policy_func<
    unsafe fn(*const __policy_storage, *mut crate::src::execution::isolate::Isolate, i32) -> Handle<OrderedHashSet>,
>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_47b81 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut crate::src::execution::isolate::Isolate,
        i32,
    ) -> Handle<OrderedNameDictionary>,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_cb8db = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut crate::src::execution::isolate::Isolate,
        *const FormattedValue,
    ) -> MaybeDirectHandle<JSArray>,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_ad77b = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut crate::src::execution::isolate::Isolate,
        *const FormattedValue,
    ) -> MaybeDirectHandle<String_>,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_f4a37 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Handle<Map>) -> MaybeHandle<Map>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_26ff0 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_fb542 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<HeapObject>) -> TNode<BoolT>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_85a1a = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_52510 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode_Number) -> TNode<Boolean>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_830ad = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_357c3 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<FeedbackVector>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_c325d = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_ee32d =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Float64T>) -> TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_15101 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Float64T>, *mut TNode<Float64T>) -> TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_48d42 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_50fe0 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Context>, *mut TNode<HeapObject>) -> TNode<HeapObject>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_b394c = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Int32T>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_c4902 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_b3fad = __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSObject>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_0af62 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSReceiver>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_5fa03 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_55a87 = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<NameDictionary>,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_d21a3 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_96bd1 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSReceiver>) -> TNode<Object>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_efdfc = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<Smi>,
        *mut TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object>,
>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_9eace = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<OrderedHashMap>,
>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_eaecd = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<OrderedHashSet>,
>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_4005b = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<OrderedNameDictionary>,
>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_d3f08 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_09280 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<String_>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_fdbdd = __policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_b72f0 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint16T>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_bb098 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint32T>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_ff567 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_0ffc3 = __policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_b6ed5 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut ArrayBuiltinsAssembler,
        *mut TNode<Object>,
        *mut TNode<UintPtrT>,
    ) -> TNode<JSAny>,
>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_f7e9e = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
        *mut CodeAssemblerLabel,
        *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode_Number,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_de4e7 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode_Number) -> TNode_Number>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_925ff = __policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_c8f54 = __policy_func<unsafe fn(*const __policy_storage, i32) -> Tagged_Smi>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_29f0b =
    __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_9277b = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *const CFunctionInfo,
        *mut crate::src::compiler::node::Node,
    ) -> *mut crate::src::compiler::node::Node,
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_8d3eb = __policy_func<
    unsafe fn(*const __policy_storage, i32, *mut GraphAssemblerLabel_0) -> *mut crate::src::compiler::node::Node,
>;

#[cfg(feature = "tests")]
pub type __function___policy_func_fn_09693 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *const crate::src::compiler::node::Node,
        *const ObservableNodeState,
    ) -> NodeObserver_Observation,
>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_07729 =
    __policy_func<unsafe fn(*const __policy_storage, *mut crate::src::compiler::node::Node) -> Reduction>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_d9f32 = __policy_func<unsafe fn(*const __policy_storage, *mut Type) -> Type>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_86589 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Type, *mut Type) -> Type>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_9d27a =
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> crate::src::compiler::turboshaft::types::Type>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_434d7 = __policy_func<unsafe fn(*const __policy_storage) -> V<WordWithBits<32>>>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_8b079 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *const i8,
        *const i8,
        f64,
        u32,
        Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ),
>;

pub type __function___policy_func_fn_1dace = __policy_func<unsafe fn(*const __policy_storage, *const i32, bool)>;

#[cfg(feature = "redline")]
pub type __function___policy_func_fn_07e39 = __policy_func<unsafe fn(*const __policy_storage, *const Scope, i32)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_03cca =
    __policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_c3a47 =
    __policy_func<unsafe fn(*const __policy_storage, *const ParseInfo, *mut DeclarationScope)>;

pub type __function___policy_func_fn_0a8ea = __policy_func<
    unsafe fn(
        *const __policy_storage,
        i32,
        *mut __Cr_span_af3c9<u8, *const u8>,
        *mut __Cr_span_af3c9<u8, *const u8>,
        *mut basic_string_view<i8, char_traits_i8>,
    ),
>;

pub type __function___policy_func_fn_99882 =
    __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_419b8 =
    __policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_6e77f =
    __policy_func<unsafe fn(*const __policy_storage, *mut unique_ptr_IdleTask, *const SourceLocation)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_70e71 =
    __policy_func<unsafe fn(*const __policy_storage, *mut __Cr_unique_ptr_Task_abff1, *const SourceLocation)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_dad6a =
    __policy_func<unsafe fn(*const __policy_storage, *mut __Cr_unique_ptr_Task_abff1, f64, *const SourceLocation)>;

pub type __function___policy_func_fn_fc1b2 = __policy_func<unsafe fn(*const __policy_storage, usize, usize)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_1939c =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, GCType, GCCallbackFlags)>;

#[cfg(feature = "cctest")]
pub type __function___policy_func_fn_2857b = __policy_func<
    unsafe fn(*const __policy_storage, *mut Local<crate::include::v8_context::Context>, *mut Local<Message>),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_ed099 =
    __policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_c08a7 =
    __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_d5173 = __policy_func<unsafe fn(*const __policy_storage, ElementsKind, i32, i32)>;

pub type __function___policy_func_fn_5e0b1 = __policy_func<unsafe fn(*const __policy_storage, u8, u8)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_41bc2 = __policy_func<unsafe fn(*const __policy_storage, *mut Handle<DebugInfo>)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_77619 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_d789a =
    __policy_func<unsafe fn(*const __policy_storage, *mut Heap, usize, usize, bool)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_5a0dd =
    __policy_func<unsafe fn(*const __policy_storage, *mut Label, Label_Distance)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_cf249 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Code>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_824ea = __policy_func<
    unsafe fn(*const __policy_storage, *mut TNode<EphemeronHashTable>, *mut TNode<IntPtrT>, *mut TNode<JSAny>),
>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_e8576 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<HeapObject>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_be504 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_2b453 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Name>, *mut __Cr_function_7c2b3<TNode<Object>>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_d0849 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<NameDictionary>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_a8e50 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<NativeContext>,
        *mut TNode<JSPromise>,
        *mut TNode<JSReceiver>,
        *mut CodeAssemblerLabel,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_ee7a8 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_b2fb0 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_f10df = __policy_func<
    unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel),
>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_7850c =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_8ec61 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_1af79 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<RawPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_d7b9e =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<RawPtrT>, *mut TNode<Int32T>, *mut TNode<Int32T>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_cf997 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_a041c = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<UintPtrT>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_5bbe8 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<Map>,
        *mut TNode<Int32T>,
        *mut TNode<IntPtrT>,
        *mut CodeAssemblerLabel,
        *mut CodeAssemblerLabel,
    ),
>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_b7c03 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<Map>,
        *mut TNode<Int32T>,
        *mut TNode<Name>,
        *mut CodeAssemblerLabel,
        *mut CodeAssemblerLabel,
    ),
>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_8f259 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_af10c =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode_Number, *mut TNode<Object>)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_d878b = __policy_func<
    unsafe fn(*const __policy_storage, *mut Tagged_HeapObject, *mut CompressedObjectSlot, *mut Tagged_HeapObject),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_f8c19 =
    __policy_func<unsafe fn(*const __policy_storage, *mut internal_Tagged_c3d49<Map>)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_9687a =
    __policy_func<unsafe fn(*const __policy_storage, VariableMode, *mut Handle<String_>, *mut Handle<Object>)>;

#[cfg(feature = "builtins")]
pub type __function___policy_func_fn_365a7 =
    __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_02537 = __policy_func<
    unsafe fn(*const __policy_storage, *mut crate::src::compiler::node::Node, *mut EffectGraphReducer_Reduction),
>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_f77b4 = __policy_func<
    unsafe fn(*const __policy_storage, *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node),
>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_40f4e = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut crate::src::compiler::node::Node,
        *mut crate::src::compiler::node::Node,
        u32,
    ),
>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_2c9df = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut crate::src::compiler::node::Node,
        *mut crate::src::compiler::node::Node,
        *mut crate::src::compiler::node::Node,
        *mut crate::src::compiler::node::Node,
    ),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_9ed30 = __policy_func<
    unsafe fn(*const __policy_storage, *mut OpIndex, *const crate::src::compiler::turboshaft::types::Type),
>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_3882b = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut PipelineData,
        *mut crate::src::execution::isolate::Isolate,
        *mut Graph,
        *mut Zone,
    ),
>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_26bef =
    __policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)>;

#[cfg(feature = "unittests")]
pub type __function___policy_func_fn_a8f65 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)>;

pub type __function___policy_func_fn_829fd =
    __policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut basic_string_view<i8, char_traits_i8>)>;

#[cfg(feature = "v8")]
pub type __function___policy_func_fn_519ec =
    __policy_func<unsafe fn(*const __policy_storage, *const i8, CrashKeySize) -> *mut rt::c_void>;

pub type __function___policy_func_fn_adad2 =
    __policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void>;

impl __function___policy_func_fn_fc1b2 {
    #[inline]
    pub unsafe fn __empty_func___policy_storage_ptr_usize_usize(p1: *const __policy_storage, p2: usize, p3: usize) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_62029() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func___policy_storage_ptr_usize_usize),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_127d7(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d59a6 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_d04ad(
        __buf: *const __policy_storage,
        __args: *const MemoryRegion,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FindEnclosingMapping_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_f5b50(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_6bc60(
        __buf: *const __policy_storage,
        __args: *const MemoryRegion,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetSharedLibraryAddresses_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_61473(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b1e80(
        this: *mut Self,
        __f: *mut FindEnclosingMapping_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FindEnclosingMapping_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_d04ad);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut FindEnclosingMapping_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<FindEnclosingMapping_Lambda>()) as *mut FindEnclosingMapping_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dea15(
        this: *mut Self,
        __f: *mut GetSharedLibraryAddresses_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetSharedLibraryAddresses_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_MemoryRegion_ref_450_6bc60);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut GetSharedLibraryAddresses_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<GetSharedLibraryAddresses_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_35f2e(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

#[cfg(feature = "v8")]
impl __function___policy_func_fn_c5277 {
    #[inline]
    pub unsafe fn __call_func_ostream_ref<T: Copy>(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TypeInferenceReducer_Analyze_Lambda<T>;
        __invoke_r_ostream_ref::<T>(func, __args, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local<T>) -> Maybe<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_func_Isolate_ptr(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: Local<T>,
    ) -> Maybe<U> {
        let func = *(*__buf).__large()
            as *mut TypedExpectation_ActionAdaptor<__Cr_function_3d7ed<*mut Isolate, *mut Local<T>, Maybe<U>>>;
        __invoke_r_ActionAdaptor_ref_Isolate_ptr_ref_T_355::<T, U>(*func, __args, __args_3)
    }
}

#[cfg(feature = "builtins")]
impl __function___policy_func_fn_ee32d {
    #[inline]
    pub unsafe fn __call_func_TNode_Float64T_ref<const N: u8, const M: i32>(
        __buf: *const __policy_storage,
        __args: TNode<Float64T>,
    ) -> TNode<Float64T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251<N>;
        __invoke_r_TNode_Float64T_ref::<N, M>(func, __args)
    }
}

#[cfg(feature = "builtins")]
impl __function___policy_func_fn_50fe0 {
    #[inline]
    pub unsafe fn __call_func_TNode_Context_ref<const N: u8>(
        __buf: *const __policy_storage,
        __args: TNode<Context>,
        __args_3: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254<N>;
        __invoke_r_TNode_Context_ref::<N>(func, __args, __args_3)
    }
}

#[cfg(feature = "builtins")]
impl __function___policy_func_fn_f7e9e {
    #[inline]
    pub unsafe fn __call_func_TNode_Smi_ref<const N: u8, const M: i32>(
        __buf: *const __policy_storage,
        __args: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234<N>;
        __invoke_r_TNode_Smi_ref::<N, M>(func, __args, __args_3, __args_4, __args_5)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_7feeb(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnce_Lambda<*mut rt::c_void>;
        __Cr___invoke_r_Lambda_ref_355_e4007::<rt::c_void>(func);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6fbfc(
        this: *mut Self,
        __f: *mut CallOnce_Lambda<*mut rt::c_void>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CallOnce_Lambda<*mut rt::c_void>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_7feeb);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CallOnce_Lambda<*mut rt::c_void>, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnce_Lambda<*mut rt::c_void>>())
                    as *mut CallOnce_Lambda<*mut rt::c_void>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_74c59(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_call_const_3ef6c(this: *const Self) {
        rt::known((*this).__func_)(&raw const (*this).__buf_);
    }
}

#[cfg(feature = "builtins")]
impl __function___policy_func_fn_e8576 {
    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_HeapObject_ref_TNode_ba527<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412<T>;
        __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_78ac9::<T>(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_HeapObject_ref_TNode_3f243<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421<T>;
        __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_7792f::<T>(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_HeapObject_ref_TNode_c7101<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433<T>;
        __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_471a3::<T>(func, __args, __args_3);
    }
}

#[cfg(feature = "builtins")]
impl __function___policy_func_fn_be504 {
    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_IntPtrT_ref_450_f5e95<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<IntPtrT>,
    ) {
        let func = *(*__buf).__large() as *mut StringBuiltinsAssembler_CopyStringCharacters_Lambda<T>;
        __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_90301::<T>(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_IntPtrT_ref_450_230a3<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<IntPtrT>,
    ) {
        let func = *(*__buf).__large() as *mut StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087<T>;
        __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_d3b35::<T>(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_IntPtrT_ref_450_44047<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<IntPtrT>,
    ) {
        let func = *(*__buf).__large() as *mut CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda<T>;
        __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_dbf41::<T>(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_IntPtrT_ref_450_9b147<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<IntPtrT>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CodeStubAssembler_BuildFastArrayForEach_Lambda<T>;
        __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_4c5cd::<T>(func, __args);
    }
}

#[cfg(feature = "builtins")]
impl __function___policy_func_fn_f10df {
    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_Object_ref_CodeAssem_3178f<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda<T>;
        __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__c75a1::<T>(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_Object_ref_CodeAssem_d1085<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda<T>;
        __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__be593::<T>(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __function___call_func___policy_storage_ptr_TNode_Object_ref_CodeAssem_a5603<T: Copy>(
        __buf: *const __policy_storage,
        __args: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda<T>;
        __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__e94f3::<T>(func, __args, __args_3, __args_4);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut TNode<T>, *mut TNode<IntPtrT>)> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_T(__buf: *const __policy_storage, __args: TNode<T>, __args_3: TNode<IntPtrT>) {}
}

#[cfg(feature = "v8")]
impl __function___policy_func_fn_d878b {
    #[inline]
    pub unsafe fn __call_func_Tagged_HeapObject_ref(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
    }
}

#[cfg(feature = "v8")]
impl __function___policy_func_fn_9ed30 {
    #[inline]
    pub unsafe fn __call_func_OpIndex_ref<T: Copy>(
        __buf: *const __policy_storage,
        __args: OpIndex,
        __args_3: *const crate::src::compiler::turboshaft::types::Type,
    ) {
        let func = *(*__buf).__large() as *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<T>;
        __invoke_r_OpIndex_ref::<T>(func, __args, __args_3);
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage) -> T> {
    #[inline]
    pub unsafe fn __function_call_const_50f8f(this: *const Self) -> T {
        rt::known((*this).__func_)(&raw const (*this).__buf_)
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, T) -> U> {
    #[inline]
    pub unsafe fn __function_call_T_const_65c6f(this: *const Self, __args: T) -> U {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W> {
    #[inline]
    pub unsafe fn __function_call_T_T_T_const_2fb25(this: *const Self, __args: T, __args_2: U, __args_3: V) -> W {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U) -> V> {
    #[inline]
    pub unsafe fn __function_call_T_T_const_44b09(this: *const Self, __args: T, __args_2: U) -> V {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U, V, W) -> X> {
    #[inline]
    pub unsafe fn __function_call_T_T_T_T_const_7e157(
        this: *const Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> X {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3, __args_4)
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*mut T, *const __policy_storage, U)> {
    #[inline]
    pub unsafe fn __function_call_T_const_a325f(ret: *mut T, this: *const Self, __args: U) {
        rt::known((*this).__func_)(ret, &raw const (*this).__buf_, __args);
    }
}

impl<T: Copy> __policy_func<unsafe fn(*mut T, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __function_call_const_772dd(ret: *mut T, this: *const Self) {
        rt::known((*this).__func_)(ret, &raw const (*this).__buf_);
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, T)> {
    #[inline]
    pub unsafe fn __function_call_T_const_1552b(this: *const Self, __args: T) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U)> {
    #[inline]
    pub unsafe fn __function_call_T_T_const_7fb29(this: *const Self, __args: T, __args_2: U) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U, V, W)> {
    #[inline]
    pub unsafe fn __function_call_T_T_T_T_const_7290d(
        this: *const Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3, __args_4);
    }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U, V)> {
    #[inline]
    pub unsafe fn __function_call_T_T_T_const_19aef(this: *const Self, __args: T, __args_2: U, __args_3: V) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __policy_func<
        unsafe fn(
            *const __policy_storage,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<Map>,
            *mut TNode<Int32T>,
            *mut TNode<T>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
        ),
    >
{
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_TNode_JSAnyNotSmi_ref(
        this: *const Self,
        __args: *mut TNode<JSAnyNotSmi>,
        __args_2: *mut TNode<JSAnyNotSmi>,
        __args_3: *mut TNode<Map>,
        __args_4: *mut TNode<Int32T>,
        __args_5: *mut TNode<T>,
        __args_6: *mut CodeAssemblerLabel,
        __args_7: *mut CodeAssemblerLabel,
    ) {
        rt::known((*this).__func_)(
            &raw const (*this).__buf_,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
            __args_7,
        );
    }
}

impl<T: Copy> __policy_func<T> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __Cr_swap_T_T_41_4e003::<Option<T>>(&raw mut (*this).__func_, &raw mut (*__f).__func_);
        __Cr_swap_T_T_41_4e003::<*const __policy>(&raw mut (*this).__policy_, &raw mut (*__f).__policy_);
        __Cr_swap_T_T_41_4e003::<__policy_storage>(&raw mut (*this).__buf_, &raw mut (*__f).__buf_);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_7c2b3<T> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage) -> T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_8eaa9<T, U = bool> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage, T) -> U>,
}

impl rt::Destroy for __Cr_function_8eaa9<*const MemoryRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const MemoryRegion>) {
        <__Cr_function_8eaa9<*const MemoryRegion>>::__Cr_dtor_5de99(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_ce135<T, U = T, V = *mut bool, W = bool> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W>,
}

#[cfg(feature = "v8")]
pub type __Cr_function_fn_bda26 = __Cr_function_ce135<*mut ostream, *const Graph, *mut BlockIndex>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_6139c = __Cr_function_ce135<*mut ostream, *const Graph, *mut OpIndex>;

pub type __Cr_function_fn_b280d = __Cr_function_8eaa9<*mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_0dc22 = __Cr_function_8eaa9<*mut FunctionRef<unsafe fn(usize) -> bool>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_a6b8c =
    __Cr_function_ce135<*mut DirectHandle<String_>, *mut DirectHandle<Object>, ScopeIterator_ScopeType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_3d7ed<T, U, V> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>,
}

pub type __Cr_function_fn_1fac5 = __Cr_function_3d7ed<f64, f64, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_efde5<T, U = isize, V = f32, W = f64, X = W> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage, T, U, V, W) -> X>,
}

pub type __Cr_function_fn_8287d = __Cr_function_3d7ed<f32, f32, f32>;

pub type __Cr_function_fn_1f54a = __Cr_function_3d7ed<i32, i32, i32>;

pub type __Cr_function_fn_c713c = __Cr_function_ce135<i32, i32, *mut bool, i32>;

pub type __Cr_function_fn_8e6af = __Cr_function_ce135<isize, isize, *mut bool, isize>;

pub type __Cr_function_fn_d9fbb = __Cr_function_3d7ed<i16, i16, i16>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_b5a29 = __Cr_function_8eaa9<*mut TNode<NativeContext>, pair_TNode_JSFunction_3615>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_02e11<T, U, V> {
    pub __f_: __policy_func<unsafe fn(T, U, V)>,
}

pub type __Cr_function_fn_2cd9a = __Cr_function_02e11<*mut basic_string<i8>, *const __policy_storage, *const i8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_703b7<T, U = *const __policy_storage> {
    pub __f_: __policy_func<unsafe fn(T, U)>,
}

#[cfg(feature = "v8")]
pub type __Cr_function_fn_0a004 = __Cr_function_02e11<
    *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_2711a = __Cr_function_02e11<
    *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_775db = __Cr_function_02e11<
    *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_6c840 = __Cr_function_02e11<
    *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_56624 = __Cr_function_02e11<
    *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_beb4f = __Cr_function_02e11<
    *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_edfd8 = __Cr_function_02e11<
    *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_a0937 = __Cr_function_02e11<
    *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_d9d6f = __Cr_function_02e11<
    *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_d40d8 = __Cr_function_02e11<
    *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_a7b04 = __Cr_function_02e11<
    *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_86e41 = __Cr_function_02e11<
    *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_b016a = __Cr_function_02e11<
    *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_c0bde = __Cr_function_02e11<
    *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
    *const __policy_storage,
    *mut basic_string_view<u16, char_traits_u16>,
>;

pub type __Cr_function_fn_00860 = __Cr_function_3d7ed<u32, u32, u32>;

pub type __Cr_function_fn_60121 = __Cr_function_3d7ed<u16, u16, u16>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_ccfbc =
    __Cr_function_3d7ed<*mut Isolate, *mut Local<crate::include::v8_object::Object>, Maybe<bool>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_1027a = __Cr_function_3d7ed<*mut Isolate, *mut Local<SharedArrayBuffer>, Maybe<u32>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_96194 = __Cr_function_8eaa9<*mut Isolate, MaybeLocal<crate::include::v8_object::Object>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_3eedd = __Cr_function_3d7ed<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_01326 =
    __Cr_function_3d7ed<*mut crate::src::execution::isolate::Isolate, i32, Handle<NameDictionary>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_42d1d =
    __Cr_function_3d7ed<*mut crate::src::execution::isolate::Isolate, i32, Handle<OrderedHashMap>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_66bd4 =
    __Cr_function_3d7ed<*mut crate::src::execution::isolate::Isolate, i32, Handle<OrderedHashSet>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_9d78a =
    __Cr_function_3d7ed<*mut crate::src::execution::isolate::Isolate, i32, Handle<OrderedNameDictionary>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_8e027 = __Cr_function_3d7ed<
    *mut crate::src::execution::isolate::Isolate,
    *const FormattedValue,
    MaybeDirectHandle<JSArray>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_f0760 = __Cr_function_3d7ed<
    *mut crate::src::execution::isolate::Isolate,
    *const FormattedValue,
    MaybeDirectHandle<String_>,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_c0c0a = __Cr_function_8eaa9<*mut Handle<Map>, MaybeHandle<Map>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_d36d8 = __Cr_function_8eaa9<*mut TNode<HeapObject>, TNode<BoolT>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_a4b11 = __Cr_function_8eaa9<*mut TNode_Number, TNode<Boolean>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_056cc = __Cr_function_8eaa9<*mut TNode<Float64T>, TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_36242 = __Cr_function_3d7ed<*mut TNode<Float64T>, *mut TNode<Float64T>, TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_441e5 = __Cr_function_3d7ed<*mut TNode<Context>, *mut TNode<HeapObject>, TNode<HeapObject>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_f97b0 =
    __Cr_function_3d7ed<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<NameDictionary>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_ce11e = __Cr_function_8eaa9<*mut TNode<JSReceiver>, TNode<Object>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_9a605 =
    __Cr_function_ce135<*mut TNode<Smi>, *mut TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<Object>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_54b69 =
    __Cr_function_3d7ed<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<OrderedHashMap>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_9cf59 =
    __Cr_function_3d7ed<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<OrderedHashSet>>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_f4560 =
    __Cr_function_3d7ed<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<OrderedNameDictionary>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_7e19f =
    __Cr_function_ce135<*mut ArrayBuiltinsAssembler, *mut TNode<Object>, *mut TNode<UintPtrT>, TNode<JSAny>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_f7a36 = __Cr_function_efde5<
    *mut TNode<Smi>,
    *mut TypedCodeAssemblerVariable<Smi>,
    *mut CodeAssemblerLabel,
    *mut TypedCodeAssemblerVariable<Float64T>,
    TNode_Number,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_1025d = __Cr_function_3d7ed<
    *const CFunctionInfo,
    *mut crate::src::compiler::node::Node,
    *mut crate::src::compiler::node::Node,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_0bbaf =
    __Cr_function_3d7ed<i32, *mut GraphAssemblerLabel_0, *mut crate::src::compiler::node::Node>;

#[cfg(feature = "tests")]
pub type __Cr_function_fn_83bf0 =
    __Cr_function_3d7ed<*const crate::src::compiler::node::Node, *const ObservableNodeState, NodeObserver_Observation>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_e82cf = __Cr_function_3d7ed<*mut Type, *mut Type, Type>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_f9fd1 = __Cr_function_7c2b3<V<WordWithBits<32>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_d0930 {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage)>,
}

impl rt::Destroy for __Cr_function_fn_d0930 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_d0930) { __Cr_function_fn_d0930::dtor(this) }
}

pub type __Cr_function_fn_6c94f = __Cr_function_02e11<*const __policy_storage, *const i32, bool>;

#[cfg(feature = "redline")]
pub type __Cr_function_fn_acf67 = __Cr_function_02e11<*const __policy_storage, *const Scope, i32>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_7a52a = __Cr_function_703b7<*const __policy_storage, *const shared_ptr<NativeModule>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_19022 = __Cr_function_02e11<*const __policy_storage, *const ParseInfo, *mut DeclarationScope>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_6a62f<T, U, V, W> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage, T, U, V, W)>,
}

pub type __Cr_function_fn_90cbb = __Cr_function_6a62f<
    i32,
    *mut __Cr_span_af3c9<u8, *const u8>,
    *mut __Cr_span_af3c9<u8, *const u8>,
    *mut basic_string_view<i8, char_traits_i8>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_c4f7d<T, U, V = U> {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage, T, U, V)>,
}

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_32a6d = __Cr_function_703b7<*const __policy_storage, *mut shared_ptr<NativeModule>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_d6036 =
    __Cr_function_02e11<*const __policy_storage, *mut unique_ptr_IdleTask, *const SourceLocation>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_83133 =
    __Cr_function_02e11<*const __policy_storage, *mut __Cr_unique_ptr_Task_abff1, *const SourceLocation>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_5b4b3 = __Cr_function_c4f7d<*mut __Cr_unique_ptr_Task_abff1, f64, *const SourceLocation>;

pub type __Cr_function_fn_bc47d = __Cr_function_02e11<*const __policy_storage, usize, usize>;

#[cfg(feature = "cctest")]
pub type __Cr_function_fn_7fdfb =
    __Cr_function_02e11<*const __policy_storage, *mut Local<crate::include::v8_context::Context>, *mut Local<Message>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_06830 = __Cr_function_02e11<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_101aa = __Cr_function_02e11<*const __policy_storage, Builtin, *mut Handle<Code>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_9aa36 = __Cr_function_02e11<*const __policy_storage, ElementsKind, ElementsKind>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_1f131 = __Cr_function_703b7<*const __policy_storage, *mut Handle<DebugInfo>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_15083 = __Cr_function_703b7<*const __policy_storage, *mut Handle<NativeContext>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_e5c12 = __Cr_function_6a62f<*mut Heap, usize, usize, bool>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_be4d5 = __Cr_function_02e11<*const __policy_storage, *mut Label, Label_Distance>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_963e8 = __Cr_function_703b7<*const __policy_storage, *mut TNode<Code>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_d212b =
    __Cr_function_c4f7d<*mut TNode<EphemeronHashTable>, *mut TNode<IntPtrT>, *mut TNode<JSAny>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_662ab =
    __Cr_function_02e11<*const __policy_storage, *mut TNode<HeapObject>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_dc6de = __Cr_function_703b7<*const __policy_storage, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_3cf56 =
    __Cr_function_02e11<*const __policy_storage, *mut TNode<Name>, *mut __Cr_function_7c2b3<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_98549 =
    __Cr_function_02e11<*const __policy_storage, *mut TNode<NameDictionary>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_cb280 = __Cr_function_6a62f<
    *mut TNode<NativeContext>,
    *mut TNode<JSPromise>,
    *mut TNode<JSReceiver>,
    *mut CodeAssemblerLabel,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_b4b16 = __Cr_function_703b7<*const __policy_storage, *mut TNode<Object>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_b90d2 =
    __Cr_function_02e11<*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_490df = __Cr_function_c4f7d<*mut TNode<Object>, *mut CodeAssemblerLabel>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_38493 =
    __Cr_function_02e11<*const __policy_storage, *mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_96454 =
    __Cr_function_02e11<*const __policy_storage, *mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_8e18e = __Cr_function_703b7<*const __policy_storage, *mut TNode<RawPtrT>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_0e5cf = __Cr_function_c4f7d<*mut TNode<RawPtrT>, *mut TNode<Int32T>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_964f8 = __Cr_function_703b7<*const __policy_storage, *mut TNode<Smi>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_d1ffb = __Cr_function_703b7<*const __policy_storage, *mut TNode<UintPtrT>>;

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_92f59<T> {
    pub __f_: __policy_func<
        unsafe fn(
            *const __policy_storage,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<Map>,
            *mut TNode<Int32T>,
            *mut TNode<T>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
        ),
    >,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_12ddf = __Cr_function_703b7<*const __policy_storage, *mut TNode<JSAny>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_667a0 = __Cr_function_02e11<*const __policy_storage, *mut TNode_Number, *mut TNode<Object>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_667c0 =
    __Cr_function_c4f7d<*mut Tagged_HeapObject, *mut CompressedObjectSlot, *mut Tagged_HeapObject>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_4630d = __Cr_function_703b7<*const __policy_storage, *mut internal_Tagged_c3d49<Map>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_ecf85 = __Cr_function_c4f7d<VariableMode, *mut Handle<String_>, *mut Handle<Object>>;

#[cfg(feature = "builtins")]
pub type __Cr_function_fn_d1e8e =
    __Cr_function_02e11<*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_d6905 = __Cr_function_02e11<
    *const __policy_storage,
    *mut crate::src::compiler::node::Node,
    *mut EffectGraphReducer_Reduction,
>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_e17d7 = __Cr_function_02e11<
    *const __policy_storage,
    *mut crate::src::compiler::node::Node,
    *mut crate::src::compiler::node::Node,
>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_8b189 =
    __Cr_function_c4f7d<*mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node, u32>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_28431 = __Cr_function_6a62f<
    *mut crate::src::compiler::node::Node,
    *mut crate::src::compiler::node::Node,
    *mut crate::src::compiler::node::Node,
    *mut crate::src::compiler::node::Node,
>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_99a6c =
    __Cr_function_02e11<*const __policy_storage, *mut OpIndex, *const crate::src::compiler::turboshaft::types::Type>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_a4d7b =
    __Cr_function_6a62f<*mut PipelineData, *mut crate::src::execution::isolate::Isolate, *mut Graph, *mut Zone>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_e37d6 = __Cr_function_703b7<*const __policy_storage, *mut TestSequence<CSATestRunner>>;

#[cfg(feature = "unittests")]
pub type __Cr_function_fn_b5f4b = __Cr_function_703b7<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>;

pub type __Cr_function_fn_52fc4 =
    __Cr_function_02e11<*const __policy_storage, *mut rt::c_void, *mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type __Cr_function_fn_ab8d8 = __Cr_function_3d7ed<*const i8, CrashKeySize, *mut rt::c_void>;

impl __Cr_function_fn_bc47d {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn __Cr_new_b8ba6() -> Self { Self { __f_: __function___policy_func_fn_fc1b2::__function_new_62029() } }

    #[inline]
    pub unsafe fn __Cr_dtor_10098(this: *mut Self) {
        __function___policy_func_fn_fc1b2::__function_dtor_127d7(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*const MemoryRegion> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a0c73(this: *mut Self, mut __f: FindEnclosingMapping_Lambda) {
        __function___policy_func_fn_d59a6::__function_ctor_Lambda_0_Lambda_ref_460_b1e80(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1ccdb(this: *mut Self, mut __f: GetSharedLibraryAddresses_Lambda) {
        __function___policy_func_fn_d59a6::__function_ctor_Lambda_0_Lambda_ref_460_dea15(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5de99(this: *mut Self) {
        __function___policy_func_fn_d59a6::__function_dtor_35f2e(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_22cf9(this: *mut Self, mut __f: CallOnce_Lambda<*mut rt::c_void>) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_6fbfc(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_dtor_74c59(&raw mut (*this).__f_);
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_call_const_3ef6c(&raw const (*this).__f_);
    }
}

impl<T: Copy> __Cr_function_7c2b3<T> {
    /// function modifiers:
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> T>::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage) -> T>::to_bool(&raw const (*this).__f_)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> T {
        __policy_func::<unsafe fn(*const __policy_storage) -> T>::__function_call_const_50f8f(&raw const (*this).__f_)
    }
}

impl<T: Copy, U: Copy> __Cr_function_8eaa9<T, U> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, T) -> U>::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, T) -> U>::to_bool(&raw const (*this).__f_)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_const_a7ced(this: *const Self, __args: T) -> U {
        __policy_func::<unsafe fn(*const __policy_storage, T) -> U>::__function_call_T_const_65c6f(
            &raw const (*this).__f_,
            __args,
        )
    }
}

impl<T: Copy, U: Copy> __Cr_function_703b7<T, U> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(T, U)>::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(T, U)>::to_bool(&raw const (*this).__f_)
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_function_3d7ed<T, U, V> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, T, U) -> V>::swap(
            &raw mut (*this).__f_,
            &raw mut (*__f).__f_,
        );
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, T, U) -> V>::to_bool(&raw const (*this).__f_)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_041fd(this: *const Self, __args: T, __args_2: U) -> V {
        __policy_func::<unsafe fn(*const __policy_storage, T, U) -> V>::__function_call_T_T_const_44b09(
            &raw const (*this).__f_,
            __args,
            __args_2,
        )
    }
}

impl<T: Copy, U: Copy> __Cr_function_02e11<*const __policy_storage, *mut T, *mut U> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U)>::swap(
            &raw mut (*this).__f_,
            &raw mut (*__f).__f_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_ad0fb(this: *const Self, mut __args: T, mut __args_2: U) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U)>::__function_call_T_T_const_7fb29(
            &raw const (*this).__f_,
            &raw mut __args,
            &raw mut __args_2,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_function_02e11<T, U, V> {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(T, U, V)>::to_bool(&raw const (*this).__f_)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __Cr_function_6a62f<T, *mut U, *mut V, *mut W> {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, T, *mut U, *mut V, *mut W)>::to_bool(&raw const (*this).__f_)
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_function_c4f7d<*mut T, U, V> {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, U, V)>::to_bool(&raw const (*this).__f_)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_function_ce135<*mut ostream, *const Graph, *mut T> {
    #[inline]
    pub unsafe fn call_ostream_ref(
        this: *const Self,
        __args: *mut ostream,
        __args_2: *const Graph,
        mut __args_3: T,
    ) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream, *const Graph, *mut T) -> bool>::__function_call_T_T_T_const_2fb25(&raw const (*this).__f_, __args, __args_2, &raw mut __args_3)
    }
}

impl<T: Copy, U: Copy> __Cr_function_8eaa9<*mut T, U> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_bc355(this: *const Self, mut __args: T) -> U {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T) -> U>::__function_call_T_const_65c6f(
            &raw const (*this).__f_,
            &raw mut __args,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __Cr_function_ce135<*mut T, *mut U, V, W> {
    #[inline]
    pub unsafe fn call(this: *const Self, mut __args: T, mut __args_2: U, __args_3: V) -> W {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U, V) -> W>::__function_call_T_T_T_const_2fb25(
            &raw const (*this).__f_,
            &raw mut __args,
            &raw mut __args_2,
            __args_3,
        )
    }
}

impl<T: Copy> __Cr_function_ce135<T, T, *mut bool, T> {
    #[inline]
    pub unsafe fn call_bool_ptr(this: *const Self, __args: T, __args_2: T, __args_3: *mut bool) -> T {
        __policy_func::<unsafe fn(*const __policy_storage, T, T, *mut bool) -> T>::__function_call_T_T_T_const_2fb25(
            &raw const (*this).__f_,
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl<T: Copy> __Cr_function_703b7<*mut T> {
    #[inline]
    pub unsafe fn __Cr_call_const_05d61(ret: *mut T, this: *const Self) {
        __policy_func::<unsafe fn(*mut T, *const __policy_storage)>::__function_call_const_772dd(
            ret,
            &raw const (*this).__f_,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    __Cr_function_02e11<
        *mut result<T, temporal_rs_TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<U, V>,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut result<T, temporal_rs_TemporalError>,
        this: *const Self,
        mut __args: basic_string_view<U, V>,
    ) {
        __policy_func::<
            unsafe fn(*mut result<T, temporal_rs_TemporalError>, *const __policy_storage, *mut basic_string_view<U, V>),
        >::__function_call_T_const_a325f(ret, &raw const (*this).__f_, &raw mut __args);
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_function_3d7ed<*mut T, *mut U, V> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_7d45f(this: *const Self, __args: *mut T, mut __args_2: U) -> V {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U) -> V>::__function_call_T_T_const_44b09(
            &raw const (*this).__f_,
            __args,
            &raw mut __args_2,
        )
    }
}

impl<T: Copy, U: Copy> __Cr_function_3d7ed<*mut T, *mut U, U> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_9d2b7(this: *const Self, mut __args: T, mut __args_2: U) -> U {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U) -> U>::__function_call_T_T_const_44b09(
            &raw const (*this).__f_,
            &raw mut __args,
            &raw mut __args_2,
        )
    }
}

impl<T: Copy> __Cr_function_703b7<*const __policy_storage, T> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_fdabb(this: *const Self, __args: T) {
        __policy_func::<unsafe fn(*const __policy_storage, T)>::__function_call_T_const_1552b(
            &raw const (*this).__f_,
            __args,
        );
    }
}

impl<T: Copy, U: Copy> __Cr_function_02e11<*const __policy_storage, T, U> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_0e045(this: *const Self, __args: T, __args_2: U) {
        __policy_func::<unsafe fn(*const __policy_storage, T, U)>::__function_call_T_T_const_7fb29(
            &raw const (*this).__f_,
            __args,
            __args_2,
        );
    }
}

impl<T: Copy> __Cr_function_703b7<*const __policy_storage, *mut T> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_031c3(this: *const Self, mut __args: T) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T)>::__function_call_T_const_1552b(
            &raw const (*this).__f_,
            &raw mut __args,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_function_c4f7d<T, U, V> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_53249(this: *const Self, __args: T, __args_2: U, __args_3: V) {
        __policy_func::<unsafe fn(*const __policy_storage, T, U, V)>::__function_call_T_T_T_const_19aef(
            &raw const (*this).__f_,
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_function_02e11<
        *const __policy_storage,
        *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        *const SourceLocation,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_SourceLocation_ref(
        this: *const Self,
        mut __args: __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args_2: *const SourceLocation,
    ) where
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>: rt::Destroy,
    {
        let _args = rt::guard(&raw mut __args);
        __policy_func::<
            unsafe fn(
                *const __policy_storage,
                *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                *const SourceLocation,
            ),
        >::__function_call_T_T_const_7fb29(&raw const (*this).__f_, &raw mut __args, __args_2);
    }
}

impl<T: Copy, U: Copy> __Cr_function_02e11<*const __policy_storage, T, *mut U> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_a418d(this: *const Self, __args: T, mut __args_2: U) {
        __policy_func::<unsafe fn(*const __policy_storage, T, *mut U)>::__function_call_T_T_const_7fb29(
            &raw const (*this).__f_,
            __args,
            &raw mut __args_2,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __Cr_function_6a62f<*mut T, U, V, W> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut T, __args_2: U, __args_3: V, __args_4: W) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, U, V, W)>::__function_call_T_T_T_T_const_7290d(
            &raw const (*this).__f_,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_function_c4f7d<*mut T, *mut U, *mut V> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_7be6d(this: *const Self, mut __args: T, mut __args_2: U, mut __args_3: V) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V)>::__function_call_T_T_T_const_19aef(
            &raw const (*this).__f_,
            &raw mut __args,
            &raw mut __args_2,
            &raw mut __args_3,
        );
    }
}

impl<T: Copy, U: Copy> __Cr_function_02e11<*const __policy_storage, *mut T, U> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_383b1(this: *const Self, mut __args: T, __args_2: U) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, U)>::__function_call_T_T_const_7fb29(
            &raw const (*this).__f_,
            &raw mut __args,
            __args_2,
        );
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy> __Cr_function_92f59<T> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut __args: TNode<JSAnyNotSmi>,
        mut __args_2: TNode<JSAnyNotSmi>,
        mut __args_3: TNode<Map>,
        mut __args_4: TNode<Int32T>,
        mut __args_5: TNode<T>,
        __args_6: *mut CodeAssemblerLabel,
        __args_7: *mut CodeAssemblerLabel,
    ) {
        __policy_func::<
            unsafe fn(
                *const __policy_storage,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<Map>,
                *mut TNode<Int32T>,
                *mut TNode<T>,
                *mut CodeAssemblerLabel,
                *mut CodeAssemblerLabel,
            ),
        >::call_TNode_JSAnyNotSmi_ref(
            &raw const (*this).__f_,
            &raw mut __args,
            &raw mut __args_2,
            &raw mut __args_3,
            &raw mut __args_4,
            &raw mut __args_5,
            __args_6,
            __args_7,
        );
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_function_fn_ref_mutrtcvoid_734_93607<T: Copy, _Rp: Copy>(
    __f: *const __Cr_function_8eaa9<T, _Rp>,
    p2: *mut rt::c_void,
) -> bool {
    !__Cr_function_8eaa9::<T, _Rp>::to_bool(__f)
}

#[inline]
pub unsafe fn __Cr_op_eq_function_fn_ref_mutrtcvoid_734_67df7<_Rp: Copy>(
    __f: *const __Cr_function_7c2b3<_Rp>,
    p2: *mut rt::c_void,
) -> bool {
    !__Cr_function_7c2b3::<_Rp>::to_bool(__f)
}

#[inline]
pub unsafe fn __Cr_op_eq_function_fn_ref_mutrtcvoid_734_6efa3<T: Copy, U: Copy, V: Copy>(
    __f: *const __Cr_function_02e11<T, U, V>,
    p2: *mut rt::c_void,
) -> bool {
    !__Cr_function_02e11::<T, U, V>::to_bool(__f)
}

#[inline]
pub unsafe fn __Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9<T: Copy, U: Copy>(
    __f: *const __Cr_function_703b7<T, U>,
    p2: *mut rt::c_void,
) -> bool {
    !__Cr_function_703b7::<T, U>::to_bool(__f)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_op_eq_function_fn_ref_mutrtcvoid_734_8d941<T: Copy, _Rp: Copy>(
    __f: *const __Cr_function_3d7ed<*mut Isolate, T, _Rp>,
    p2: *mut rt::c_void,
) -> bool {
    !__Cr_function_3d7ed::<*mut Isolate, T, _Rp>::to_bool(__f)
}

#[inline]
pub unsafe fn __Cr_op_eq_function_fn_ref_mutrtcvoid_734_fd06b<T: Copy, _ArgTypes1: Copy, _ArgTypes2: Copy>(
    __f: *const __Cr_function_c4f7d<*mut T, _ArgTypes1, _ArgTypes2>,
    p2: *mut rt::c_void,
) -> bool {
    !__Cr_function_c4f7d::<*mut T, _ArgTypes1, _ArgTypes2>::to_bool(__f)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn swap<T: Copy>(__x: *mut __Cr_function_7c2b3<TNode<T>>, __y: *mut __Cr_function_7c2b3<TNode<T>>) {
    __Cr_function_7c2b3::<TNode<T>>::swap(__x, __y);
}
