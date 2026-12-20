//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::absl::types::span::Span;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
};
use crate::lib::memory::{__construct_at_i8_string_basic_string, allocator};
use crate::lib::optional::{
    OptionalAssemblerBranchEliminationReducer, OptionalAssemblerBranchEliminationReducerMachineOptimizationReducer,
    OptionalAssemblerDeadCodeEliminationReducer, OptionalAssemblerDuplicationOptimizationReducer,
    OptionalAssemblerInstructionSelectionNormalizationReducer, OptionalAssemblerLateLoadEliminationReducer,
    OptionalAssemblerLoadStoreSimplificationReducer, OptionalAssemblerLoopPeelingReducer,
    OptionalAssemblerMachineLoweringReducer, OptionalAssemblerMachineOptimizationReducer,
    OptionalAssemblerSelectLoweringReducer, OptionalAssemblerStoreStoreEliminationReducer,
    OptionalAssemblerValueNumberingReducer, OptionalAssemblerWasmLoadEliminationReducer, OptionalCopyAssignBaseFalse,
    OptionalCopyAssignBaseStringBasicString, OptionalCopyAssignBaseTupleVariantTupleVariantTupleListTuple,
    OptionalCopyAssignBaseU8TupleListTupleListTupleTuple, OptionalCopyAssignable,
    OptionalCopyBaseCopyableAnyTupleTupleI32, OptionalCopyBaseElementOfImplCorpusTypeTupleBool,
    OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny, OptionalCopyBaseElementOfImplCorpusTypeTupleFalse,
    OptionalCopyBaseI32TupleBool, OptionalCopyBaseI32TupleU8, OptionalCopyBaseStringVector,
    OptionalCopyBaseTupleVariantTupleListTupleVariantTuple, OptionalCopyBaseTupleVariantTupleVariantTupleListTuple,
    OptionalCopyBaseU8TupleListTupleListTuple, OptionalCopyBaseU8TupleListTupleListTupleTuple,
    OptionalCopyableAnyListTuple, OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny,
    OptionalCopyableAnyTupleTuple, OptionalCppGCManagedPtr, OptionalDestructBaseTrue,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple,
    OptionalI32ListTuple, OptionalI32VectorDictionaryEntry, OptionalI32VectorTuple, OptionalMoveAssignBaseFalse,
    OptionalMoveAssignBaseTupleVariantTupleVariantTupleListTuple, OptionalMoveAssignBaseU8TupleListTupleListTupleTuple,
    OptionalMoveAssignable, OptionalMoveBaseASTNode, OptionalMoveBaseASTNodeTuple, OptionalMoveBaseBool,
    OptionalMoveBaseCodeSpaceWriteScope, OptionalMoveBaseCopyableAny, OptionalMoveBaseCopyableAnyList,
    OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2,
    OptionalMoveBaseCopyableAnyTupleTupleI32, OptionalMoveBaseCopyableAnyVariantCopyableAny,
    OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple, OptionalMoveBaseElementOfImplCorpusTypeList,
    OptionalMoveBaseElementOfImplCorpusTypeTupleBool, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeTupleListU8, OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
    OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8,
    OptionalMoveBaseI32List, OptionalMoveBaseI32TupleBool, OptionalMoveBaseI32TupleU8, OptionalMoveBaseI32Vector,
    OptionalMoveBaseI8TupleList, OptionalMoveBaseI8VariantTupleList, OptionalMoveBaseIRObject,
    OptionalMoveBaseIRObjectSpan, OptionalMoveBaseIsolateWrapper, OptionalMoveBaseRegexpDFAEdgeVector,
    OptionalMoveBaseStringTupleCopyableAny, OptionalMoveBaseStringTupleList, OptionalMoveBaseStringTupleString,
    OptionalMoveBaseStringVector, OptionalMoveBaseTupleVariantTupleListTupleVariantList,
    OptionalMoveBaseTupleVariantTupleListTupleVariantTuple, OptionalMoveBaseTupleVariantTupleVariantTupleListTuple,
    OptionalMoveBaseU16Vector, OptionalMoveBaseU8TupleList, OptionalMoveBaseU8TupleListTuple,
    OptionalMoveBaseU8TupleListTupleList, OptionalMoveBaseU8TupleListTupleListTuple,
    OptionalMoveBaseU8TupleListTupleListTupleTuple, OptionalMoveBaseU8Vector,
    OptionalMoveBaseVariantTupleListTupleVariantTupleList, OptionalNotAssignable, OptionalStorageBaseBool,
    OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny, OptionalStorageBaseCopyableAnyTupleTupleI32,
    OptionalStorageBaseElementOfImplCorpusTypeTupleBool, OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3, OptionalStorageBaseI32TupleBool,
    OptionalStorageBaseI32TupleU8, OptionalStorageBaseIRObjectSpan, OptionalStorageBaseIsolateWrapper,
    OptionalStorageBaseStringBasicString, OptionalStorageBaseStringVector, OptionalStorageBaseStringView,
    OptionalStorageBaseTrivial, OptionalStorageBaseTupleVariantTupleListTupleVariantTuple,
    OptionalStorageBaseTupleVariantTupleVariantTupleListTuple, OptionalStorageBaseU8TupleListTupleListTuple,
    OptionalStorageBaseU8TupleListTupleListTupleTuple, OptionalStorageBaseUCollationResult, OptionalStringBasicString,
    OptionalStringDictionaryEntry, OptionalStringTuple, OptionalStringTupleListTuple, OptionalStringView,
    OptionalTrivial, OptionalTupleListTupleVariantTupleListTuple, OptionalTupleVariantTupleVariantTupleListTuple,
    OptionalU16VectorDictionaryEntry, OptionalU8TupleListTupleListTupleTuple, OptionalU8VectorDictionaryEntry,
    OptionalVariant, __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base,
    __optional_move_assign_base, nullopt_t, optional, optional_2,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, TupleElementOfImplCorpusTypeListU8, TupleI32U8U8,
    TupleI32U8U8Allocator, TupleStringBasicStringString, tuple,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantI8U16, VariantI8U8,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
};
use crate::lib::vector::{
    VectorI32Allocator, VectorIRObject, VectorRegexpDFAEdgeAllocator, VectorStringAllocator, VectorU16Allocator,
    VectorWasmType,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::profiler::heap_snapshot_generator::HeapEntryType;
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_counters_mode, __construct_at_string, __construct_at_usize_i32,
};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{FakeH1, FakeH2};
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper};
use crate::test_::unittests::zone::zone_vector_unittest::Trivial;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_usize(__x: *const optional<usize>, __y: *const optional<usize>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional::<usize>::deref(__x) == *optional::<usize>::deref(__y)
}

#[inline]
pub unsafe fn eq_fake_h1(__x: *const optional<FakeH1>, __y: *const optional<FakeH1>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*optional::<FakeH1>::deref(__x)).eq(*optional::<FakeH1>::deref(__y))
}

#[inline]
pub unsafe fn eq_fake_h2(__x: *const optional<FakeH2>, __y: *const optional<FakeH2>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*optional::<FakeH2>::deref(__x)).eq(*optional::<FakeH2>::deref(__y))
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_usize_2(__x: *const optional<usize>, __v: *const usize) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<usize>::deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_u32(__v: *const u32, __x: *const optional<usize>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *__v as usize == *optional::<usize>::deref(__x);
    }
    false
}

#[inline]
pub unsafe fn ne(__x: *const optional<i32>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<i32>::deref(__x) != *__v;
    }
    true
}

impl __optional_destruct_base<TupleCopyableAnyElementOfImplCorpusType_2> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if (*this).__engaged {
            TupleCopyableAnyElementOfImplCorpusType_2::destroy_2(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny_2> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if (*this).__engaged {
            TupleElementOfImplCorpusTypeCopyableAny_2::destroy_3(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if (*this).__engaged {
            TupleCopyableAnyTupleCopyableAny::destroy_4(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleI32U8U8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if (*this).__engaged {
            TupleI32U8U8::destroy_5(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if (*this).__engaged {
            TupleI32U8U8Allocator::destroy_4(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        if (*this).__engaged {
            TupleElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_u8(this: *mut Self) {
        if (*this).__engaged {
            TupleElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl __optional_destruct_base<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        if (*this).__engaged {
            tuple::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_element_of_impl_corpus_type(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleCopyableAnyCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if (*this).__engaged {
            TupleCopyableAnyCopyableAnyTupleCopyableAny::destroy_6(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<tuple<TupleElementOfImplCorpusTypeListU8>> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        if (*this).__engaged {
            tuple::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleBoolElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        if (*this).__engaged {
            TupleBoolElementOfImplCorpusType::destroy_6(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<VectorStringAllocator> {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        if (*this).__engaged {
            VectorStringAllocator::destroy_2(&raw mut (*this).__val);
        }
    }
}

impl OptionalDestructBaseTrue<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_ir_object(p1: in_place_t, __args: *const VectorIRObject) -> Self {
        Self { __val: <Span<IRObject>>::from_vector(__args), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_bool_vector___bit_reference(
        p1: in_place_t,
        __args: __bit_reference<VectorBoolAllocator>,
    ) -> Self {
        Self { __val: __args.to_bool(), __engaged: true }
    }
}

impl OptionalStorageBaseIRObjectSpan {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: *const VectorIRObject) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<Span<IRObject>>::with_in_place_t_ir_object(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseBool {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector___bit_reference_move(
        p1: in_place_t,
        p2: __bit_reference<VectorBoolAllocator>,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<bool>::with_in_place_t_bool_vector___bit_reference(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_destruct_base::<TupleCopyableAnyElementOfImplCorpusType_2>::destroy_element_of_impl_corpus_type(
            this as *mut __optional_destruct_base<TupleCopyableAnyElementOfImplCorpusType_2>,
        );
    }
}

impl OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_destruct_base::<TupleElementOfImplCorpusTypeCopyableAny_2>::destroy_element_of_impl_corpus_type(
            this as *mut __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny_2>,
        );
    }
}

impl OptionalStorageBaseElementOfImplCorpusTypeTupleBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_destruct_base::<TupleCopyableAnyTupleCopyableAny>::destroy_element_of_impl_corpus_type(
            this as *mut __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
        );
    }
}

impl OptionalStorageBaseI32TupleBool {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_destruct_base::<TupleI32U8U8>::destroy_i32(this as *mut __optional_destruct_base<TupleI32U8U8>);
    }
}

impl OptionalStorageBaseI32TupleU8 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_destruct_base::<TupleI32U8U8Allocator>::destroy_i32(
            this as *mut __optional_destruct_base<TupleI32U8U8Allocator>,
        );
    }
}

impl OptionalStorageBaseU8TupleListTupleListTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        __optional_destruct_base::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(
            this as *mut __optional_destruct_base<TupleElementOfImplCorpusTypeListU8>,
        );
    }
}

impl OptionalStorageBaseTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        __optional_destruct_base::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>::destroy_tuple_variant_tuple_variant_tuple_list_tuple(this as *mut __optional_destruct_base<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>);
    }
}

impl OptionalStorageBaseCopyableAnyTupleTupleI32 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        __optional_destruct_base::<TupleCopyableAnyCopyableAnyTupleCopyableAny>::destroy_copyable_any(
            this as *mut __optional_destruct_base<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
        );
    }
}

impl OptionalStorageBaseU8TupleListTupleListTupleTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        __optional_destruct_base::<tuple<TupleElementOfImplCorpusTypeListU8>>::destroy_u8_tuple_list_tuple_list_tuple_tuple(this as *mut __optional_destruct_base<tuple<TupleElementOfImplCorpusTypeListU8>>);
    }
}

impl OptionalStorageBaseTupleVariantTupleListTupleVariantTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        __optional_destruct_base::<TupleBoolElementOfImplCorpusType>::destroy_tuple_variant_tuple_list_tuple_variant_tuple(this as *mut __optional_destruct_base<TupleBoolElementOfImplCorpusType>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalStorageBaseList {
    pub base: __optional_destruct_base<VariantTupleListTupleVariantTupleListTuple>,
}

impl OptionalStorageBaseList {
    #[inline]
    pub unsafe fn construct_tuple_variant_tuple_list_tuple_variant_move(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        __optional_destruct_base::<VariantTupleListTupleVariantTupleListTuple>::construct_with_in_place_t::<
            *mut VariantTupleListTupleVariantTupleListTuple,
            0,
        >(this as *mut __optional_destruct_base<VariantTupleListTupleVariantTupleListTuple>, p1, p2);
    }

    #[inline]
    pub unsafe fn construct_tuple_variant_tuple_list_tuple_variant_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        __optional_destruct_base::<VariantTupleListTupleVariantTupleListTuple>::construct_with_in_place_t_ref(
            this as *mut __optional_destruct_base<VariantTupleListTupleVariantTupleListTuple>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: __optional_destruct_base::<VariantTupleListTupleVariantTupleListTuple>::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __optional_destruct_base::<VariantTupleListTupleVariantTupleListTuple>::destroy(
            this as *mut __optional_destruct_base<VariantTupleListTupleVariantTupleListTuple>,
        );
    }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged }

    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        &raw mut (*this).base.__val
    }
}

impl OptionalStorageBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        __optional_destruct_base::<VectorStringAllocator>::destroy_string_vector(
            this as *mut __optional_destruct_base<VectorStringAllocator>,
        );
    }
}

impl OptionalStorageBaseUCollationResult {
    #[inline]
    pub unsafe fn __construct_usize_ref(this: *mut Self, __args: usize) {
        __construct_at_usize_i32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseStringBasicString {
    #[inline]
    pub unsafe fn __construct_i8_array(this: *mut Self, __args: *const [i8; 12]) {
        __construct_at_i8_string_basic_string::<12>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __assign_from_string___optional_copy_assign_base_2(
        this: *mut Self,
        __opt: *const OptionalCopyAssignBaseStringBasicString,
    ) {
        if (*this).base.__engaged == Self::has_value_2(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged {
                <basic_string<i8>>::assign_str_str_2(
                    &raw mut (*this).base.__val,
                    Self::__get_const_2(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<basic_string<i8>>::reset(
                this as *mut __optional_destruct_base<basic_string<i8>>,
            );
        } else {
            Self::__construct_string::<*const basic_string<i8>>(
                this,
                Self::__get_const_2(&raw const (*__opt).base.base.base),
            );
        }
    }
}

impl OptionalStorageBaseStringView {
    #[inline]
    pub unsafe fn __construct_string(this: *mut Self, __args: *const basic_string<i8>) {
        __construct_at_string(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseIsolateWrapper {
    #[inline]
    pub unsafe fn __construct_counters_mode(this: *mut Self, __args: CountersMode) {
        __construct_at_counters_mode(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_copy_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: *const VectorIRObject) -> Self {
        Self { base: OptionalStorageBaseIRObjectSpan::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_copy_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector___bit_reference_move(
        p1: in_place_t,
        p2: __bit_reference<VectorBoolAllocator>,
    ) -> Self {
        Self { base: OptionalStorageBaseBool::with_in_place_t_and__bool_vector___bit_reference_move(p1, p2) }
    }
}

impl OptionalCopyBaseElementOfImplCorpusTypeTupleFalse {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny,
        );
    }
}

impl OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3::destroy_element_of_impl_corpus_type(
            this as *mut OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        );
    }
}

impl OptionalCopyBaseElementOfImplCorpusTypeTupleBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalStorageBaseElementOfImplCorpusTypeTupleBool::destroy_element_of_impl_corpus_type(
            this as *mut OptionalStorageBaseElementOfImplCorpusTypeTupleBool,
        );
    }
}

impl OptionalCopyBaseI32TupleBool {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalStorageBaseI32TupleBool::destroy_i32(this as *mut OptionalStorageBaseI32TupleBool);
    }
}

impl OptionalCopyBaseI32TupleU8 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalStorageBaseI32TupleU8::destroy_i32(this as *mut OptionalStorageBaseI32TupleU8);
    }
}

impl OptionalCopyBaseU8TupleListTupleListTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        OptionalStorageBaseU8TupleListTupleListTuple::destroy_u8_tuple_list_tuple_list_tuple(
            this as *mut OptionalStorageBaseU8TupleListTupleListTuple,
        );
    }
}

impl OptionalCopyBaseTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        OptionalStorageBaseTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(
            this as *mut OptionalStorageBaseTupleVariantTupleVariantTupleListTuple,
        );
    }
}

impl OptionalCopyBaseCopyableAnyTupleTupleI32 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalStorageBaseCopyableAnyTupleTupleI32::destroy_copyable_any(
            this as *mut OptionalStorageBaseCopyableAnyTupleTupleI32,
        );
    }
}

impl OptionalCopyBaseU8TupleListTupleListTupleTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        OptionalStorageBaseU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
            this as *mut OptionalStorageBaseU8TupleListTupleListTupleTuple,
        );
    }
}

impl OptionalCopyBaseTupleVariantTupleListTupleVariantTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        OptionalStorageBaseTupleVariantTupleListTupleVariantTuple::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            this as *mut OptionalStorageBaseTupleVariantTupleListTupleVariantTuple,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCopyBaseList {
    pub base: OptionalStorageBaseList,
}

impl OptionalCopyBaseList {
    #[inline]
    pub unsafe fn construct_tuple_variant_tuple_list_tuple_variant_move(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        OptionalStorageBaseList::construct_tuple_variant_tuple_list_tuple_variant_move(
            this as *mut OptionalStorageBaseList,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_variant_tuple_list_tuple_variant_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        OptionalStorageBaseList::construct_tuple_variant_tuple_list_tuple_variant_ref(
            this as *mut OptionalStorageBaseList,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStorageBaseList::destroy(this as *mut OptionalStorageBaseList); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalStorageBaseList::new() } }
}

impl OptionalCopyBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalStorageBaseStringVector::destroy_string_vector(this as *mut OptionalStorageBaseStringVector);
    }
}

impl OptionalMoveBaseIRObjectSpan {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: *const VectorIRObject) -> Self {
        Self {
            base: __optional_copy_base::<Span<IRObject>>::with_in_place_t_and__in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseBool {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector___bit_reference_move(
        p1: in_place_t,
        p2: __bit_reference<VectorBoolAllocator>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<bool>::with_in_place_t_and__bool_vector___bit_reference_move(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyBaseElementOfImplCorpusTypeTupleFalse::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyBaseElementOfImplCorpusTypeTupleFalse,
        );
    }
}

impl OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny,
        );
    }
}

impl OptionalMoveBaseElementOfImplCorpusTypeTupleBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyBaseElementOfImplCorpusTypeTupleBool::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyBaseElementOfImplCorpusTypeTupleBool,
        );
    }
}

impl OptionalMoveBaseI32TupleBool {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyBaseI32TupleBool::destroy_i32(this as *mut OptionalCopyBaseI32TupleBool);
    }
}

impl OptionalMoveBaseI32TupleU8 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyBaseI32TupleU8::destroy_i32(this as *mut OptionalCopyBaseI32TupleU8);
    }
}

impl OptionalMoveBaseU8TupleListTupleListTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        OptionalCopyBaseU8TupleListTupleListTuple::destroy_u8_tuple_list_tuple_list_tuple(
            this as *mut OptionalCopyBaseU8TupleListTupleListTuple,
        );
    }
}

impl OptionalMoveBaseTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        OptionalCopyBaseTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(
            this as *mut OptionalCopyBaseTupleVariantTupleVariantTupleListTuple,
        );
    }
}

impl OptionalMoveBaseCopyableAnyTupleTupleI32 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalCopyBaseCopyableAnyTupleTupleI32::destroy_copyable_any(
            this as *mut OptionalCopyBaseCopyableAnyTupleTupleI32,
        );
    }
}

impl OptionalMoveBaseU8TupleListTupleListTupleTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        OptionalCopyBaseU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
            this as *mut OptionalCopyBaseU8TupleListTupleListTupleTuple,
        );
    }
}

impl OptionalMoveBaseTupleVariantTupleListTupleVariantTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        OptionalCopyBaseTupleVariantTupleListTupleVariantTuple::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            this as *mut OptionalCopyBaseTupleVariantTupleListTupleVariantTuple,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveBaseList {
    pub base: OptionalCopyBaseList,
}

impl OptionalMoveBaseList {
    #[inline]
    pub unsafe fn construct_tuple_variant_tuple_list_tuple_variant_move(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        OptionalCopyBaseList::construct_tuple_variant_tuple_list_tuple_variant_move(
            this as *mut OptionalCopyBaseList,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_variant_tuple_list_tuple_variant_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        OptionalCopyBaseList::construct_tuple_variant_tuple_list_tuple_variant_ref(
            this as *mut OptionalCopyBaseList,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalCopyBaseList::destroy(this as *mut OptionalCopyBaseList); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalCopyBaseList::new() } }
}

impl OptionalMoveBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalCopyBaseStringVector::destroy_string_vector(this as *mut OptionalCopyBaseStringVector);
    }
}

impl __optional_copy_assign_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: *const VectorIRObject) -> Self {
        Self { base: OptionalMoveBaseIRObjectSpan::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_copy_assign_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector___bit_reference_move(
        p1: in_place_t,
        p2: __bit_reference<VectorBoolAllocator>,
    ) -> Self {
        Self { base: OptionalMoveBaseBool::with_in_place_t_and__bool_vector___bit_reference_move(p1, p2) }
    }
}

impl
    OptionalCopyAssignBaseFalse<
        TupleCopyableAnyElementOfImplCorpusType_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        );
    }
}

impl
    OptionalCopyAssignBaseFalse<
        TupleElementOfImplCorpusTypeCopyableAny_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        );
    }
}

impl OptionalCopyAssignBaseFalse<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveBaseElementOfImplCorpusTypeTupleBool::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveBaseElementOfImplCorpusTypeTupleBool,
        );
    }
}

impl OptionalCopyAssignBaseFalse<TupleI32U8U8, OptionalMoveBaseI32TupleBool> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalMoveBaseI32TupleBool::destroy_i32(this as *mut OptionalMoveBaseI32TupleBool);
    }
}

impl OptionalCopyAssignBaseFalse<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalMoveBaseI32TupleU8::destroy_i32(this as *mut OptionalMoveBaseI32TupleU8);
    }
}

impl OptionalCopyAssignBaseFalse<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        OptionalMoveBaseU8TupleListTupleListTuple::destroy_u8_tuple_list_tuple_list_tuple(
            this as *mut OptionalMoveBaseU8TupleListTupleListTuple,
        );
    }
}

impl OptionalCopyAssignBaseTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        OptionalMoveBaseTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(
            this as *mut OptionalMoveBaseTupleVariantTupleVariantTupleListTuple,
        );
    }
}

impl
    OptionalCopyAssignBaseFalse<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>
{
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalMoveBaseCopyableAnyTupleTupleI32::destroy_copyable_any(
            this as *mut OptionalMoveBaseCopyableAnyTupleTupleI32,
        );
    }
}

impl OptionalCopyAssignBaseU8TupleListTupleListTupleTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        OptionalMoveBaseU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
            this as *mut OptionalMoveBaseU8TupleListTupleListTupleTuple,
        );
    }
}

impl
    OptionalCopyAssignBaseFalse<
        TupleBoolElementOfImplCorpusType,
        OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
    >
{
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        OptionalMoveBaseTupleVariantTupleListTupleVariantTuple::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            this as *mut OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
        );
    }
}

impl OptionalCopyAssignBaseFalse<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_list(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        OptionalMoveBaseList::construct_tuple_variant_tuple_list_tuple_variant_ref(
            this as *mut OptionalMoveBaseList,
            p1,
            p2,
        );
    }
}

impl OptionalCopyAssignBaseFalse<VectorStringAllocator, OptionalMoveBaseStringVector> {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalMoveBaseStringVector::destroy_string_vector(this as *mut OptionalMoveBaseStringVector);
    }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string_2(this: *mut Self, __opt: *const Self) -> *mut Self {
        OptionalStorageBaseStringBasicString::__assign_from_string___optional_copy_assign_base_2(
            &raw mut (*this).base.base.base,
            __opt,
        );
        this
    }
}

impl __optional_move_assign_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(p1: in_place_t, p2: *const VectorIRObject) -> Self {
        Self { base: __optional_copy_assign_base::<Span<IRObject>>::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_move_assign_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector___bit_reference_move(
        p1: in_place_t,
        p2: __bit_reference<VectorBoolAllocator>,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base::<bool>::with_in_place_t_and__bool_vector___bit_reference_move(p1, p2),
        }
    }
}

impl
    OptionalMoveAssignBaseFalse<
        TupleCopyableAnyElementOfImplCorpusType_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            TupleCopyableAnyElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        >::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyAssignBaseFalse<
                TupleCopyableAnyElementOfImplCorpusType_2,
                OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
            >,
        );
    }
}

impl
    OptionalMoveAssignBaseFalse<
        TupleElementOfImplCorpusTypeCopyableAny_2,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyAssignBaseFalse<
                TupleElementOfImplCorpusTypeCopyableAny_2,
                OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
            >,
        );
    }
}

impl OptionalMoveAssignBaseFalse<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::destroy_element_of_impl_corpus_type(this as *mut OptionalCopyAssignBaseFalse<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>);
    }
}

impl OptionalMoveAssignBaseFalse<TupleI32U8U8, OptionalMoveBaseI32TupleBool> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<TupleI32U8U8, OptionalMoveBaseI32TupleBool>::destroy_i32(
            this as *mut OptionalCopyAssignBaseFalse<TupleI32U8U8, OptionalMoveBaseI32TupleBool>,
        );
    }
}

impl OptionalMoveAssignBaseFalse<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>::destroy_i32(
            this as *mut OptionalCopyAssignBaseFalse<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>,
        );
    }
}

impl OptionalMoveAssignBaseFalse<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::destroy_u8_tuple_list_tuple_list_tuple(this as *mut OptionalCopyAssignBaseFalse<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>);
    }
}

impl OptionalMoveAssignBaseTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        OptionalCopyAssignBaseTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(this as *mut OptionalCopyAssignBaseTupleVariantTupleVariantTupleListTuple);
    }
}

impl
    OptionalMoveAssignBaseFalse<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>
{
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            TupleCopyableAnyCopyableAnyTupleCopyableAny,
            OptionalMoveBaseCopyableAnyTupleTupleI32,
        >::destroy_copyable_any(
            this as *mut OptionalCopyAssignBaseFalse<
                TupleCopyableAnyCopyableAnyTupleCopyableAny,
                OptionalMoveBaseCopyableAnyTupleTupleI32,
            >,
        );
    }
}

impl OptionalMoveAssignBaseU8TupleListTupleListTupleTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        OptionalCopyAssignBaseU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
            this as *mut OptionalCopyAssignBaseU8TupleListTupleListTupleTuple,
        );
    }
}

impl
    OptionalMoveAssignBaseFalse<
        TupleBoolElementOfImplCorpusType,
        OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
    >
{
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            TupleBoolElementOfImplCorpusType,
            OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
        >::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            this as *mut OptionalCopyAssignBaseFalse<
                TupleBoolElementOfImplCorpusType,
                OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
            >,
        );
    }
}

impl OptionalMoveAssignBaseFalse<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_list(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        OptionalCopyAssignBaseFalse::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::construct_with_in_place_t_list(this as *mut OptionalCopyAssignBaseFalse<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>, p1, p2);
    }
}

impl OptionalMoveAssignBaseFalse<VectorStringAllocator, OptionalMoveBaseStringVector> {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<VectorStringAllocator, OptionalMoveBaseStringVector>::destroy_string_vector(
            this as *mut OptionalCopyAssignBaseFalse<VectorStringAllocator, OptionalMoveBaseStringVector>,
        );
    }
}

impl optional_2<TupleCopyableAnyElementOfImplCorpusType_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            TupleCopyableAnyElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        >::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveAssignBaseFalse<
                TupleCopyableAnyElementOfImplCorpusType_2,
                OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
            >,
        );
    }
}

impl optional_2<TupleElementOfImplCorpusTypeCopyableAny_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveAssignBaseFalse<
                TupleElementOfImplCorpusTypeCopyableAny_2,
                OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
            >,
        );
    }
}

impl optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::destroy_element_of_impl_corpus_type(this as *mut OptionalMoveAssignBaseFalse<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>);
    }
}

impl optional_2<TupleI32U8U8, OptionalMoveBaseI32TupleBool> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<TupleI32U8U8, OptionalMoveBaseI32TupleBool>::destroy_i32(
            this as *mut OptionalMoveAssignBaseFalse<TupleI32U8U8, OptionalMoveBaseI32TupleBool>,
        );
    }
}

impl optional_2<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>::destroy_i32(
            this as *mut OptionalMoveAssignBaseFalse<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>,
        );
    }
}

impl optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::destroy_u8_tuple_list_tuple_list_tuple(this as *mut OptionalMoveAssignBaseFalse<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>);
    }

    #[inline]
    pub unsafe fn emplace_u8(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeListU8,
    ) -> *mut TupleElementOfImplCorpusTypeListU8 {
        __optional_destruct_base::<TupleElementOfImplCorpusTypeListU8>::reset_u8(
            this as *mut __optional_destruct_base<TupleElementOfImplCorpusTypeListU8>,
        );
        OptionalStorageBaseU8TupleListTupleListTuple::__construct_9::<*mut TupleElementOfImplCorpusTypeListU8>(
            this as *mut OptionalStorageBaseU8TupleListTupleListTuple,
            __args,
        );
        OptionalStorageBaseU8TupleListTupleListTuple::__get(this as *mut OptionalStorageBaseU8TupleListTupleListTuple)
    }
}

impl OptionalTupleVariantTupleVariantTupleListTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        OptionalMoveAssignBaseTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(this as *mut OptionalMoveAssignBaseTupleVariantTupleVariantTupleListTuple);
    }
}

impl optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            TupleCopyableAnyCopyableAnyTupleCopyableAny,
            OptionalMoveBaseCopyableAnyTupleTupleI32,
        >::destroy_copyable_any(
            this as *mut OptionalMoveAssignBaseFalse<
                TupleCopyableAnyCopyableAnyTupleCopyableAny,
                OptionalMoveBaseCopyableAnyTupleTupleI32,
            >,
        );
    }
}

impl OptionalU8TupleListTupleListTupleTuple {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        OptionalMoveAssignBaseU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
            this as *mut OptionalMoveAssignBaseU8TupleListTupleListTupleTuple,
        );
    }
}

impl optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple> {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            TupleBoolElementOfImplCorpusType,
            OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
        >::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            this as *mut OptionalMoveAssignBaseFalse<
                TupleBoolElementOfImplCorpusType,
                OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
            >,
        );
    }
}

impl optional_2<VectorStringAllocator, OptionalMoveBaseStringVector> {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<VectorStringAllocator, OptionalMoveBaseStringVector>::destroy_string_vector(
            this as *mut OptionalMoveAssignBaseFalse<VectorStringAllocator, OptionalMoveBaseStringVector>,
        );
    }
}

impl optional<HeapEntryType> {
    #[inline]
    pub unsafe fn from_nullopt_t_heap_entry_type(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<HeapEntryType>::new_heap_entry_type() }
    }
}

impl optional<Span<IRObject>> {
    #[inline]
    pub unsafe fn from_v_ir_object(__v: *const VectorIRObject) -> Self {
        Self { base: __optional_move_assign_base::<Span<IRObject>>::with_in_place_t_and__in_place_t(IN_PLACE, __v) }
    }
}

impl optional<bool> {
    #[inline]
    pub unsafe fn from_v_bool_vector___bit_reference(__v: __bit_reference<VectorBoolAllocator>) -> Self {
        Self {
            base: __optional_move_assign_base::<bool>::with_in_place_t_and__bool_vector___bit_reference_move(
                IN_PLACE, __v,
            ),
        }
    }
}

impl optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList> {
    #[inline]
    pub unsafe fn construct_from_v_tuple(this: *mut Self, __v: *mut VariantTupleListTupleVariantTupleListTuple) {
        OptionalMoveAssignBaseFalse::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::construct_with_in_place_t_list(this as *mut OptionalMoveAssignBaseFalse<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_v_list(this: *mut Self, __v: *mut VariantTupleListTupleVariantTupleListTuple) {
        OptionalMoveAssignBaseFalse::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::construct_with_in_place_t::<*mut VariantTupleListTupleVariantTupleListTuple, (), 0>(this as *mut OptionalMoveAssignBaseFalse<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn deref_mut_list(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        rt::check!(OptionalStorageBaseList::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        OptionalStorageBaseList::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn deref_mut_list_2(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        rt::check!(OptionalStorageBaseList::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        OptionalStorageBaseList::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool_list(this: *const Self) -> bool {
        OptionalStorageBaseList::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional<i32> {
    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_i32(this: *mut Self, __v: usize) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseUCollationResult::__get_2(&raw mut (*this).base.base.base.base.base) = __v as i32;
        } else {
            OptionalStorageBaseUCollationResult::__construct_usize_ref(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn assign_v_i8(this: *mut Self, __v: *const [i8; 12]) -> *mut Self {
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::assign_str_2(
                OptionalStorageBaseStringBasicString::__get(&raw mut (*this).base.base.base.base.base),
                __v as *const i8,
            );
        } else {
            OptionalStorageBaseStringBasicString::__construct_i8_array(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_string_basic_string(this: *mut Self, __args: *mut basic_string<i8>) -> *mut basic_string<i8> {
        __optional_destruct_base::<basic_string<i8>>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseStringBasicString::__construct_string::<*mut basic_string<i8>>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseStringBasicString::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn value_or_i8(ret: *mut basic_string<i8>, this: *const Self, __v: *const [i8; 14]) {
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::construct_copy(
                ret,
                OptionalStorageBaseStringBasicString::__get_const_2(&raw const (*this).base.base.base.base.base),
            );
        } else {
            <basic_string<i8>>::construct_with_s(ret, __v as *const i8, rt::zeroed!(allocator<i8>));
        }
    }
}

impl OptionalStringView {
    #[inline]
    pub unsafe fn assign_v_string_view_string(this: *mut Self, __v: *const basic_string<i8>) -> *mut Self {
        if OptionalStorageBaseStringView::has_value_3(&raw const (*this).base.base.base.base.base) {
            *OptionalStorageBaseStringView::__get_2(&raw mut (*this).base.base.base.base.base) =
                <basic_string<i8>>::to_string_view(__v);
        } else {
            OptionalStorageBaseStringView::__construct_string(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_2<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn emplace_copyable_any(
        this: *mut Self,
        __args: *mut TupleCopyableAnyCopyableAnyCopyableAny_2,
    ) -> *mut TupleCopyableAnyCopyableAnyCopyableAny_2 {
        __optional_destruct_base::<TupleCopyableAnyCopyableAnyCopyableAny_2>::reset(
            this as *mut __optional_destruct_base<TupleCopyableAnyCopyableAnyCopyableAny_2>,
        );
        OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny::__construct_8::<
            *mut TupleCopyableAnyCopyableAnyCopyableAny_2,
        >(this as *mut OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny, __args);
        OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny::__get(
            this as *mut OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny,
        )
    }
}

impl optional_2<IsolateWrapper, OptionalMoveBaseIsolateWrapper> {
    #[inline]
    pub unsafe fn emplace_counters_mode(this: *mut Self, __args: *mut CountersMode) -> *mut IsolateWrapper {
        __optional_destruct_base::<IsolateWrapper>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseIsolateWrapper::__construct_counters_mode(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseIsolateWrapper::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalTrivial {
    #[inline]
    pub unsafe fn emplace_with_il_trivial(
        this: *mut Self,
        __il: initializer_list<Trivial>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<Trivial> {
        __optional_destruct_base::<ZoneVector<Trivial>>::reset_3(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseTrivial::__construct_5::<initializer_list<Trivial>, *mut Zone>(
            &raw mut (*this).base.base.base.base.base,
            __il,
            *__args,
        );
        OptionalStorageBaseTrivial::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_2<CopyableAny, OptionalMoveBaseCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>) {
        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::destroy(this)
    }
}

impl rt::Destroy for OptionalStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringDictionaryEntry) { OptionalStringDictionaryEntry::destroy(this) }
}

impl rt::Destroy for OptionalI32VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32VectorDictionaryEntry) { OptionalI32VectorDictionaryEntry::destroy(this) }
}

impl rt::Destroy for OptionalU8VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8VectorDictionaryEntry) { OptionalU8VectorDictionaryEntry::destroy(this) }
}

impl rt::Destroy for OptionalU16VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU16VectorDictionaryEntry) { OptionalU16VectorDictionaryEntry::destroy(this) }
}

impl rt::Destroy for optional_2<ASTNode, OptionalMoveBaseASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ASTNode, OptionalMoveBaseASTNode>) {
        optional_2::<ASTNode, OptionalMoveBaseASTNode>::destroy(this)
    }
}

impl rt::Destroy for optional_2<IRObject, OptionalMoveBaseIRObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<IRObject, OptionalMoveBaseIRObject>) {
        optional_2::<IRObject, OptionalMoveBaseIRObject>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ListCopyableAny, OptionalMoveBaseCopyableAnyList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListCopyableAny, OptionalMoveBaseCopyableAnyList>) {
        optional_2::<ListCopyableAny, OptionalMoveBaseCopyableAnyList>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>,
    ) {
        optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::destroy_2(this)
    }
}

impl rt::Destroy for optional_2<ListI32Allocator, OptionalMoveBaseI32List> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListI32Allocator, OptionalMoveBaseI32List>) {
        optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::destroy_2(this)
    }
}

impl rt::Destroy for optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>) {
        optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::destroy_2(this)
    }
}

impl rt::Destroy
    for optional_2<
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
        >,
    ) {
        optional_2::<
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for optional_2<ListElementOfImplCorpusTypeTupleAllocatorU8, OptionalMoveBaseElementOfImplCorpusTypeTupleListU8>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            ListElementOfImplCorpusTypeTupleAllocatorU8,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListU8,
        >,
    ) {
        optional_2::<ListElementOfImplCorpusTypeTupleAllocatorU8, OptionalMoveBaseElementOfImplCorpusTypeTupleListU8>::destroy_2(this)
    }
}

impl rt::Destroy for optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>) {
        optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ListString, OptionalMoveBaseStringTupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListString, OptionalMoveBaseStringTupleList>) {
        optional_2::<ListString, OptionalMoveBaseStringTupleList>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>) {
        optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::destroy_2(this)
    }
}

impl rt::Destroy
    for optional_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
        >,
    ) {
        optional_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
        >::destroy_2(this)
    }
}

impl rt::Destroy for optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>) {
        optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >,
    ) {
        optional_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >::destroy_2(this)
    }
}

impl rt::Destroy for optional_2<ListU8TupleAllocator, OptionalMoveBaseU8TupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>) {
        optional_2::<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>::destroy_2(this)
    }
}

impl rt::Destroy for optional_2<ListTuple, OptionalMoveBaseTupleVariantTupleListTupleVariantList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ListTuple, OptionalMoveBaseTupleVariantTupleListTupleVariantList>) {
        optional_2::<ListTuple, OptionalMoveBaseTupleVariantTupleListTupleVariantList>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
    ) {
        optional_2::<TupleCopyableAnyCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>,
    ) {
        optional_2::<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>::destroy(
            this,
        )
    }
}

impl rt::Destroy for OptionalCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleCopyableAny) {
        OptionalCopyableAnyTupleCopyableAny::destroy(this)
    }
}

impl rt::Destroy for OptionalCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTuple) { OptionalCopyableAnyTuple::destroy(this) }
}

impl rt::Destroy
    for optional_2<TupleCopyableAnyElementOfImplCorpusType_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            TupleCopyableAnyElementOfImplCorpusType_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
        >,
    ) {
        optional_2::<TupleCopyableAnyElementOfImplCorpusType_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny::destroy_3(this)
    }
}

impl rt::Destroy
    for optional_2<TupleElementOfImplCorpusTypeCopyableAny_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        >,
    ) {
        optional_2::<TupleElementOfImplCorpusTypeCopyableAny_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy
    for optional_2<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
    ) {
        optional_2::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
    ) {
        optional_2::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >::destroy(this)
    }
}

impl rt::Destroy for optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>,
    ) {
        optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for optional_2<TupleCopyableAnyASTNode_2, OptionalMoveBaseASTNodeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TupleCopyableAnyASTNode_2, OptionalMoveBaseASTNodeTuple>) {
        optional_2::<TupleCopyableAnyASTNode_2, OptionalMoveBaseASTNodeTuple>::destroy(this)
    }
}

impl rt::Destroy for optional_2<TupleI32U8U8, OptionalMoveBaseI32TupleBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TupleI32U8U8, OptionalMoveBaseI32TupleBool>) {
        optional_2::<TupleI32U8U8, OptionalMoveBaseI32TupleBool>::destroy_i32(this)
    }
}

impl rt::Destroy for optional_2<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>) {
        optional_2::<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>::destroy_i32(this)
    }
}

impl rt::Destroy for OptionalCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyListTuple) { OptionalCopyableAnyListTuple::destroy(this) }
}

impl rt::Destroy for OptionalI32ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32ListTuple) { OptionalI32ListTuple::destroy_4(this) }
}

impl rt::Destroy for optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>,
    ) {
        optional_2::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::destroy_u8_tuple_list_tuple_list_tuple(this)
    }
}

impl rt::Destroy for OptionalStringTupleListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleListTuple) { OptionalStringTupleListTuple::destroy(this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple) {
        OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple::destroy_4(this)
    }
}

impl rt::Destroy for OptionalTupleListTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleListTupleVariantTupleListTuple) {
        OptionalTupleListTupleVariantTupleListTuple::destroy_5(this)
    }
}

impl rt::Destroy for OptionalTupleVariantTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantTupleVariantTupleListTuple) {
        OptionalTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(this)
    }
}

impl rt::Destroy
    for optional_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            OptionalMoveBaseU8TupleListTuple,
        >,
    ) {
        optional_2::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>::destroy(this)
    }
}

impl rt::Destroy for OptionalVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVariant) { OptionalVariant::destroy(this) }
}

impl rt::Destroy for optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>,
    ) {
        optional_2::<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>::destroy(this)
    }
}

impl rt::Destroy for optional_2<TupleStringBasicStringString, OptionalMoveBaseStringTupleString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>) {
        optional_2::<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>::destroy(this)
    }
}

impl rt::Destroy for OptionalStringTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTuple) { OptionalStringTuple::destroy(this) }
}

impl rt::Destroy for optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
    ) {
        optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::destroy_copyable_any(this)
    }
}

impl rt::Destroy for OptionalCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleTuple) { OptionalCopyableAnyTupleTuple::destroy(this) }
}

impl rt::Destroy for OptionalU8TupleListTupleListTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleListTupleListTupleTuple) {
        OptionalU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(this)
    }
}

impl rt::Destroy
    for optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
    ) {
        optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::destroy_tuple_variant_tuple_list_tuple_variant_tuple(this)
    }
}

impl rt::Destroy for OptionalI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32VectorTuple) { OptionalI32VectorTuple::destroy_5(this) }
}

impl rt::Destroy for optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>) {
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>,
    ) {
        optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>) {
        optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>) {
        optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        VariantTupleVariantTupleVariantTupleListTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
    ) {
        optional_2::<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >::destroy(this)
    }
}

impl rt::Destroy for optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>) {
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>) {
        optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>) {
        optional_2::<VectorI32Allocator, OptionalMoveBaseI32Vector>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorStringAllocator, OptionalMoveBaseStringVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorStringAllocator, OptionalMoveBaseStringVector>) {
        optional_2::<VectorStringAllocator, OptionalMoveBaseStringVector>::destroy_string_vector(this)
    }
}

impl rt::Destroy for optional_2<VectorWasmType, OptionalMoveBaseU8Vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>) {
        optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::destroy(this)
    }
}

impl rt::Destroy for optional_2<VectorU16Allocator, OptionalMoveBaseU16Vector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<VectorU16Allocator, OptionalMoveBaseU16Vector>) {
        optional_2::<VectorU16Allocator, OptionalMoveBaseU16Vector>::destroy(this)
    }
}

impl rt::Destroy for OptionalCppGCManagedPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCppGCManagedPtr) { OptionalCppGCManagedPtr::destroy(this) }
}

impl rt::Destroy for OptionalCopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignable) { OptionalCopyAssignable::destroy(this) }
}

impl rt::Destroy for OptionalMoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveAssignable) { OptionalMoveAssignable::destroy(this) }
}

impl rt::Destroy for OptionalNotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalNotAssignable) { OptionalNotAssignable::destroy(this) }
}

impl rt::Destroy for OptionalTrivial {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTrivial) { OptionalTrivial::destroy_8(this) }
}

impl rt::Destroy for OptionalAssemblerBranchEliminationReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerBranchEliminationReducerMachineOptimizationReducer) {
        OptionalAssemblerBranchEliminationReducerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerBranchEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerBranchEliminationReducer) {
        OptionalAssemblerBranchEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerDeadCodeEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerDeadCodeEliminationReducer) {
        OptionalAssemblerDeadCodeEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerDuplicationOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerDuplicationOptimizationReducer) {
        OptionalAssemblerDuplicationOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerInstructionSelectionNormalizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerInstructionSelectionNormalizationReducer) {
        OptionalAssemblerInstructionSelectionNormalizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLateLoadEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLateLoadEliminationReducer) {
        OptionalAssemblerLateLoadEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoadStoreSimplificationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLoadStoreSimplificationReducer) {
        OptionalAssemblerLoadStoreSimplificationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerLoopPeelingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerLoopPeelingReducer) {
        OptionalAssemblerLoopPeelingReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerMachineLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerMachineLoweringReducer) {
        OptionalAssemblerMachineLoweringReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerMachineOptimizationReducer) {
        OptionalAssemblerMachineOptimizationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerSelectLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerSelectLoweringReducer) {
        OptionalAssemblerSelectLoweringReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerStoreStoreEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerStoreStoreEliminationReducer) {
        OptionalAssemblerStoreStoreEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerValueNumberingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerValueNumberingReducer) {
        OptionalAssemblerValueNumberingReducer::destroy(this)
    }
}

impl rt::Destroy for OptionalAssemblerWasmLoadEliminationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalAssemblerWasmLoadEliminationReducer) {
        OptionalAssemblerWasmLoadEliminationReducer::destroy(this)
    }
}

impl rt::Destroy for optional_2<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>) {
        optional_2::<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>::destroy(this)
    }
}
