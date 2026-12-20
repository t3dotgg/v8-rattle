//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::lib::absl::types::span::Span;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{__construct_at_i8_string_basic_string, allocator};
use crate::lib::optional::{
    FakeH1Opt, FakeH2Opt, OptionalASTNode, OptionalASTNodeTuple, OptionalCodeSpaceWriteScope,
    OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalCopyAssignBaseCopyableAnyTupleTuple,
    OptionalCopyAssignBaseElementOfImplCorpusTypeTupleBool,
    OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3, OptionalCopyAssignBaseI32TupleBool,
    OptionalCopyAssignBaseI32TupleU8, OptionalCopyAssignBaseStringBasicString, OptionalCopyAssignBaseStringVector,
    OptionalCopyAssignBaseTrue, OptionalCopyAssignBaseTupleVariantList_2, OptionalCopyAssignBaseTupleVariantVariant,
    OptionalCopyAssignBaseU8DictionaryEntry, OptionalCopyAssignBaseU8TupleList, OptionalCopyAssignBaseU8Vector,
    OptionalCopyBaseCopyableAnyTuple, OptionalCopyBaseCopyableAnyTupleCopyableAny,
    OptionalCopyBaseElementOfImplCorpusTypeTuple, OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalCopyBaseFalse, OptionalCopyBaseStringVector, OptionalCopyBaseTupleVariant,
    OptionalCopyBaseU8DictionaryEntry, OptionalCopyBaseU8Vector, OptionalCopyableAny, OptionalCopyableAnyList,
    OptionalCopyableAnyListTuple, OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
    OptionalCopyableAnyTupleTuple, OptionalCopyableAnyVariant, OptionalDestructBaseCopyableAnyTuple,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse, OptionalDestructBaseTrue, OptionalDestructBaseTuple,
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeTupleBool,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_2, OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, OptionalElementOfImplCorpusTypeVariant,
    OptionalElementOfImplCorpusTypeVariantI8U16, OptionalElementOfImplCorpusTypeVariantI8U8,
    OptionalElementOfImplCorpusTypeVariantList, OptionalElementOfImplCorpusTypeVariantVariant,
    OptionalElementOfImplCorpusTypeVariant_2, OptionalI32List, OptionalI32ListTuple, OptionalI32TupleBool,
    OptionalI32TupleU8, OptionalI32Vector, OptionalI32VectorDictionaryEntry, OptionalI32VectorTuple, OptionalI8List,
    OptionalI8TupleList, OptionalIRObject, OptionalIsolateWrapper, OptionalList, OptionalMoveAssignBaseASTNode,
    OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalMoveAssignBaseCopyableAnyTupleTuple,
    OptionalMoveAssignBaseElementOfImplCorpusTypeTupleBool,
    OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3, OptionalMoveAssignBaseI32TupleBool,
    OptionalMoveAssignBaseI32TupleU8, OptionalMoveAssignBaseStringVector, OptionalMoveAssignBaseTrue,
    OptionalMoveAssignBaseTupleVariantList_2, OptionalMoveAssignBaseTupleVariantVariant,
    OptionalMoveAssignBaseU8DictionaryEntry, OptionalMoveAssignBaseU8TupleList, OptionalMoveAssignBaseU8Vector,
    OptionalMoveBaseAssemblerBranchEliminationReducer,
    OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducer, OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
    OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
    OptionalMoveBaseAssemblerLateLoadEliminationReducer, OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
    OptionalMoveBaseAssemblerLoopPeelingReducer, OptionalMoveBaseAssemblerMachineLoweringReducer,
    OptionalMoveBaseAssemblerMachineOptimizationReducer, OptionalMoveBaseAssemblerSelectLoweringReducer,
    OptionalMoveBaseAssemblerStoreStoreEliminationReducer, OptionalMoveBaseAssemblerValueNumberingReducer,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducer, OptionalMoveBaseCopyAssignable,
    OptionalMoveBaseCopyableAnyTuple, OptionalMoveBaseCopyableAnyTupleCopyableAny,
    OptionalMoveBaseCopyableAnyTupleTuple, OptionalMoveBaseCopyableAnyVariant, OptionalMoveBaseCppGCManagedPtr,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType, OptionalMoveBaseIRObject,
    OptionalMoveBaseMoveAssignable, OptionalMoveBaseNotAssignable, OptionalMoveBaseStringDictionaryEntry,
    OptionalMoveBaseStringVector, OptionalMoveBaseTrivial, OptionalMoveBaseTrue, OptionalMoveBaseTupleVariant,
    OptionalMoveBaseU8DictionaryEntry, OptionalMoveBaseU8Vector, OptionalRegexpDFAEdge,
    OptionalStorageBaseCopyableAnyTuple, OptionalStorageBaseCopyableAnyTupleCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType, OptionalStorageBaseIRObject,
    OptionalStorageBaseStringVector, OptionalStorageBaseTrivial, OptionalStorageBaseTupleVariant,
    OptionalStorageBaseU8DictionaryEntry, OptionalStorageBaseU8Vector, OptionalStringBasicString, OptionalStringList,
    OptionalStringTupleCopyableAny, OptionalStringTupleI8, OptionalStringTupleList, OptionalStringTupleString,
    OptionalStringVector, OptionalTupleList, OptionalTupleVariantList, OptionalTupleVariantList_2,
    OptionalTupleVariantVariant, OptionalU16, OptionalU16DictionaryEntry, OptionalU8DictionaryEntry, OptionalU8List,
    OptionalU8ListTuple, OptionalU8TupleList, OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalU8Vector,
    OptionalVariantList, OptionalVariantTuple, __optional_copy_base, __optional_destruct_base, __optional_move_base,
    __optional_storage_base, nullopt_t, optional, optional_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeVariantList, TupleI32I32U8, TupleI32I32U8Allocator, TupleList, TupleTuple,
    TupleU8ListTupleU8, tuple, tuple_4,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::variant::{CopyConstructorStringTuple, TraitsString, variant};
use crate::lib::vector::vector;
use crate::src::compiler::turboshaft::assembler::CatchScopeImpl;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::profiler::heap_snapshot_generator::HeapEntryType;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_counters_mode, __construct_at_string, __construct_at_u8_vector, __construct_at_usize_i32,
};
use crate::test_::unittests::copies::lib::tuple::{TupleCopyableAny, TupleElementOfImplCorpusTypeVariantVariant};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use rt::offset_of;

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
pub unsafe fn eq_fake_h1(__x: *const FakeH1Opt, __y: *const FakeH1Opt) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*FakeH1Opt::deref(__x)).eq(*FakeH1Opt::deref(__y))
}

#[inline]
pub unsafe fn eq_fake_h2(__x: *const FakeH2Opt, __y: *const FakeH2Opt) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*FakeH2Opt::deref(__x)).eq(*FakeH2Opt::deref(__y))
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

impl OptionalDestructBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if (*this).__engaged {
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_copyable_any(this: *mut Self) {
        if (*this).__engaged {
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl __optional_destruct_base<tuple<CopyableAny, CopyableAny, CopyableAny>> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if (*this).__engaged {
            tuple::<CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_copyable_any(this: *mut Self) {
        if (*this).__engaged {
            tuple::<CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl __optional_destruct_base<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if (*this).__engaged {
            tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_3(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        __args: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self {
            __val: tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::new_copy_element_of_impl_corpus_type(
                __args,
            ),
            __engaged: true,
        }
    }
}

impl OptionalDestructBaseElementOfImplCorpusTypeTupleFalse {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if (*this).__engaged {
            tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_2(
                &raw mut (*this).__val,
            );
        }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if (*this).__engaged {
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::destroy_copyable_any_tuple(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if (*this).__engaged {
            TupleI32I32U8Allocator::destroy_3(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleI32I32U8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if (*this).__engaged {
            TupleI32I32U8::destroy_4(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, __args: *const TupleI32I32U8) -> Self {
        Self { __val: TupleI32I32U8::new_copy_i32(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32_ref(p1: in_place_t, __args: *mut TupleI32I32U8) -> Self {
        Self { __val: TupleI32I32U8::new_copy_i32(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        if (*this).__engaged {
            TupleU8ListTupleU8::destroy_element_of_impl_corpus_type(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_u8(this: *mut Self) {
        if (*this).__engaged {
            TupleU8ListTupleU8::destroy_element_of_impl_corpus_type(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl OptionalDestructBaseTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        if (*this).__engaged {
            TupleList::<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >::destroy_element_of_impl_corpus_type(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        if (*this).__engaged {
            TupleCopyableAnyTupleCopyableAny::destroy_copyable_any(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        if (*this).__engaged {
            TupleElementOfImplCorpusTypeVariantList::destroy_5(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        if (*this).__engaged {
            vector::<string, allocator<string>>::destroy_2(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, __args: *const vector<u8, allocator<u8>>) -> Self {
        Self { __val: vector::<u8, allocator<u8>>::new_copy_vector(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_u8_ref(p1: in_place_t, __args: *mut vector<u8, allocator<u8>>) -> Self {
        Self { __val: vector::<u8, allocator<u8>>::new_copy_vector(__args), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_ir_object(
        p1: in_place_t,
        __args: *const vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self { __val: <Span<IRObject>>::from_vector(__args), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_bool_vector(p1: in_place_t, __args: __bit_reference<VectorBool>) -> Self {
        Self { __val: __args.to_bool(), __engaged: true }
    }
}

impl OptionalStorageBaseIRObject {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *const vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<Span<IRObject>>::with_in_place_t_ir_object(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base<bool, OptionalDestructBaseTrue<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<bool>::with_in_place_t_bool_vector(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalDestructBaseCopyableAnyTuple::destroy_copyable_any(this as *mut OptionalDestructBaseCopyableAnyTuple);
    }
}

impl OptionalStorageBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        __optional_destruct_base::<tuple<CopyableAny, CopyableAny, CopyableAny>>::destroy_copyable_any(
            this as *mut __optional_destruct_base<tuple<CopyableAny, CopyableAny, CopyableAny>>,
        );
    }
}

impl OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_and_copyable_any(
        p1: in_place_t,
        p2: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self { base: __optional_destruct_base::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_destruct_base::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>::destroy_element_of_impl_corpus_type(this as *mut __optional_destruct_base<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>);
    }
}

impl OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalDestructBaseElementOfImplCorpusTypeTupleFalse::destroy_element_of_impl_corpus_type(
            this as *mut OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
        );
    }
}

impl
    __optional_storage_base<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_destruct_base::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::destroy_element_of_impl_corpus_type(this as *mut __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>);
    }
}

impl __optional_storage_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_destruct_base::<TupleI32I32U8Allocator>::destroy_i32(
            this as *mut __optional_destruct_base<TupleI32I32U8Allocator>,
        );
    }
}

impl __optional_storage_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: *const TupleI32I32U8) -> Self {
        Self {
            base: __optional_destruct_base::<TupleI32I32U8>::with_in_place_t_i32(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i32_ref(p1: in_place_t, p2: *mut TupleI32I32U8) -> Self {
        Self {
            base: __optional_destruct_base::<TupleI32I32U8>::with_in_place_t_i32_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_destruct_base::<TupleI32I32U8>::destroy_i32(this as *mut __optional_destruct_base<TupleI32I32U8>);
    }
}

impl __optional_storage_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        __optional_destruct_base::<TupleU8ListTupleU8>::destroy_u8(
            this as *mut __optional_destruct_base<TupleU8ListTupleU8>,
        );
    }
}

impl OptionalStorageBaseTupleVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        OptionalDestructBaseTuple::destroy_tuple_variant(this as *mut OptionalDestructBaseTuple);
    }
}

impl
    __optional_storage_base<
        TupleCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        __optional_destruct_base::<TupleCopyableAnyTupleCopyableAny>::destroy_copyable_any_tuple(
            this as *mut __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
        );
    }
}

impl
    __optional_storage_base<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >
{
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        __optional_destruct_base::<TupleElementOfImplCorpusTypeVariantList>::destroy_tuple_list(
            this as *mut __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
        );
    }
}

impl OptionalStorageBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        __optional_destruct_base::<vector<string, allocator<string>>>::destroy_string_vector(
            this as *mut __optional_destruct_base<vector<string, allocator<string>>>,
        );
    }
}

impl OptionalStorageBaseU8Vector {
    #[inline]
    pub unsafe fn with_in_place_t_and__u8_allocator(p1: in_place_t, p2: *const vector<u8, allocator<u8>>) -> Self {
        Self {
            base: __optional_destruct_base::<vector<u8, allocator<u8>>>::with_in_place_t_u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__u8_allocator_ref(p1: in_place_t, p2: *mut vector<u8, allocator<u8>>) -> Self {
        Self {
            base: __optional_destruct_base::<vector<u8, allocator<u8>>>::with_in_place_t_u8_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseU8DictionaryEntry {
    #[inline]
    pub unsafe fn __construct_u8_vector(this: *mut Self, __args: *const DictionaryEntry<vector<u8, allocator<u8>>>) {
        __construct_at_u8_vector(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_u8(this: *mut Self, __opt: *const OptionalCopyBaseU8DictionaryEntry) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_u8_vector(this, Self::__get(__opt as *const Self));
        }
    }
}

impl __optional_storage_base<i32, OptionalDestructBaseTrue<i32>> {
    #[inline]
    pub unsafe fn __construct_i32(this: *mut Self, __args: usize) {
        __construct_at_usize_i32(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn __construct_string(this: *mut Self, __args: *const [i8; 12]) {
        __construct_at_i8_string_basic_string::<12>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __assign_from_string_optional_copy_assign_base_2(
        this: *mut Self,
        __opt: *const OptionalCopyAssignBaseStringBasicString,
    ) {
        if (*this).base.__engaged == Self::has_value(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged {
                string::assign_str_str_2(&raw mut (*this).base.__val, Self::__get(&raw const (*__opt).base.base.base));
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<string>::reset(this as *mut __optional_destruct_base<string>);
        } else {
            Self::__construct::<*const string>(this, Self::__get(&raw const (*__opt).base.base.base));
        }
    }
}

impl __optional_storage_base<string_view, OptionalDestructBaseTrue<string_view>> {
    #[inline]
    pub unsafe fn __construct_string_view(this: *mut Self, __args: *const string) {
        __construct_at_string(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_storage_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>> {
    #[inline]
    pub unsafe fn __construct_isolate_wrapper(this: *mut Self, __args: CountersMode) {
        __construct_at_counters_mode(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl __optional_copy_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *const vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self { base: OptionalStorageBaseIRObject::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_copy_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self {
            base: __optional_storage_base::<bool, OptionalDestructBaseTrue<bool>>::with_in_place_t_and__bool_vector(
                p1, p2,
            ),
        }
    }
}

impl OptionalCopyBaseCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalStorageBaseCopyableAnyTupleCopyableAny::destroy_copyable_any(
            this as *mut OptionalStorageBaseCopyableAnyTupleCopyableAny,
        );
    }
}

impl OptionalCopyBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalStorageBaseCopyableAnyTuple::destroy_copyable_any(this as *mut OptionalStorageBaseCopyableAnyTuple);
    }
}

impl OptionalCopyBaseElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self {
            base:
                OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny::with_in_place_t_and_copyable_any(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
        );
    }
}

impl OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType::destroy_element_of_impl_corpus_type(this as *mut OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType);
    }
}

impl
    OptionalCopyBaseFalse<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_storage_base::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::destroy_element_of_impl_corpus_type(
            this as *mut __optional_storage_base<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >,
        );
    }
}

impl OptionalCopyBaseFalse<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_storage_base::<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>::destroy_i32(this as *mut __optional_storage_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>);
    }
}

impl OptionalCopyBaseFalse<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>> {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: *const TupleI32I32U8) -> Self {
        Self { base: __optional_storage_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::with_in_place_t_and__i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32_ref(p1: in_place_t, p2: *mut TupleI32I32U8) -> Self {
        Self { base: __optional_storage_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::with_in_place_t_and__i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_storage_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::destroy_i32(
            this as *mut __optional_storage_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
        );
    }
}

impl OptionalCopyBaseFalse<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        __optional_storage_base::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::destroy_u8(
            this as *mut __optional_storage_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
        );
    }
}

impl OptionalCopyBaseTupleVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        OptionalStorageBaseTupleVariant::destroy_tuple_variant(this as *mut OptionalStorageBaseTupleVariant);
    }
}

impl
    OptionalCopyBaseFalse<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>
{
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        __optional_storage_base::<
            TupleCopyableAnyTupleCopyableAny,
            __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
        >::destroy_copyable_any_tuple(
            this as *mut __optional_storage_base<
                TupleCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
            >,
        );
    }
}

impl
    OptionalCopyBaseFalse<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >
{
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        __optional_storage_base::<
            TupleElementOfImplCorpusTypeVariantList,
            __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
        >::destroy_tuple_list(
            this as *mut __optional_storage_base<
                TupleElementOfImplCorpusTypeVariantList,
                __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
            >,
        );
    }
}

impl OptionalCopyBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalStorageBaseStringVector::destroy_string_vector(this as *mut OptionalStorageBaseStringVector);
    }
}

impl OptionalCopyBaseU8Vector {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, p2: *const vector<u8, allocator<u8>>) -> Self {
        Self {
            base: OptionalStorageBaseU8Vector::with_in_place_t_and__u8_allocator(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_u8_ref(p1: in_place_t, p2: *mut vector<u8, allocator<u8>>) -> Self {
        Self {
            base: OptionalStorageBaseU8Vector::with_in_place_t_and__u8_allocator_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalCopyBaseU8DictionaryEntry {
    #[inline]
    pub unsafe fn construct_copy_u8(this: *mut Self, __opt: *const Self) {
        let made = OptionalStorageBaseU8DictionaryEntry::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalStorageBaseU8DictionaryEntry, base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseU8DictionaryEntry::__construct_from_u8(
            this as *mut OptionalStorageBaseU8DictionaryEntry,
            __opt,
        );
    }
}

impl OptionalMoveBaseIRObject {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *const vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<Span<IRObject>>::with_in_place_t_and__in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<bool, __optional_copy_base<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self {
            base: __optional_copy_base::<bool>::with_in_place_t_and__bool_vector(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalMoveBaseCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalCopyBaseCopyableAnyTupleCopyableAny::destroy_copyable_any(
            this as *mut OptionalCopyBaseCopyableAnyTupleCopyableAny,
        );
    }
}

impl OptionalMoveBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalCopyBaseCopyableAnyTuple::destroy_copyable_any(this as *mut OptionalCopyBaseCopyableAnyTuple);
    }
}

impl OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self {
            base: OptionalCopyBaseElementOfImplCorpusTypeTuple::with_in_place_t_element_of_impl_corpus_type(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyBaseElementOfImplCorpusTypeTuple::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyBaseElementOfImplCorpusTypeTuple,
        );
    }
}

impl OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny,
        );
    }
}

impl
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyBaseFalse::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyBaseFalse<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >,
        );
    }
}

impl __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyBaseFalse::<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>::destroy_i32(
            this as *mut OptionalCopyBaseFalse<
                TupleI32I32U8Allocator,
                __optional_destruct_base<TupleI32I32U8Allocator>,
            >,
        );
    }
}

impl __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>> {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: *const TupleI32I32U8) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::with_in_place_t_i32(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32_ref(p1: in_place_t, p2: *mut TupleI32I32U8) -> Self {
        Self {
            base:
                OptionalCopyBaseFalse::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::with_in_place_t_i32_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyBaseFalse::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::destroy_i32(
            this as *mut OptionalCopyBaseFalse<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
        );
    }
}

impl __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        OptionalCopyBaseFalse::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::destroy_u8(
            this as *mut OptionalCopyBaseFalse<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
        );
    }
}

impl OptionalMoveBaseTupleVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        OptionalCopyBaseTupleVariant::destroy_tuple_variant(this as *mut OptionalCopyBaseTupleVariant);
    }
}

impl
    __optional_move_base<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>
{
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        OptionalCopyBaseFalse::<
            TupleCopyableAnyTupleCopyableAny,
            __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
        >::destroy_copyable_any_tuple(
            this as *mut OptionalCopyBaseFalse<
                TupleCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
            >,
        );
    }
}

impl
    __optional_move_base<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >
{
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        OptionalCopyBaseFalse::<
            TupleElementOfImplCorpusTypeVariantList,
            __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
        >::destroy_tuple_list(
            this as *mut OptionalCopyBaseFalse<
                TupleElementOfImplCorpusTypeVariantList,
                __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
            >,
        );
    }
}

impl OptionalMoveBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalCopyBaseStringVector::destroy_string_vector(this as *mut OptionalCopyBaseStringVector);
    }
}

impl OptionalMoveBaseU8Vector {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, p2: *const vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalCopyBaseU8Vector::with_in_place_t_u8(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_u8_ref(p1: in_place_t, p2: *mut vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalCopyBaseU8Vector::with_in_place_t_u8_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseU8DictionaryEntry {
    #[inline]
    pub unsafe fn construct_copy_u8(this: *mut Self, other: *const Self) {
        OptionalCopyBaseU8DictionaryEntry::construct_copy_u8(
            this as *mut OptionalCopyBaseU8DictionaryEntry,
            other as *const OptionalCopyBaseU8DictionaryEntry,
        );
    }
}

impl OptionalCopyAssignBaseTrue<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *const vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self { base: OptionalMoveBaseIRObject::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl OptionalCopyAssignBaseTrue<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::with_in_place_t_and__bool_vector(p1, p2),
        }
    }
}

impl OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalMoveBaseCopyableAnyTupleCopyableAny::destroy_copyable_any(
            this as *mut OptionalMoveBaseCopyableAnyTupleCopyableAny,
        );
    }
}

impl OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalMoveBaseCopyableAnyTuple::destroy_copyable_any(this as *mut OptionalMoveBaseCopyableAnyTuple);
    }
}

impl OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self { base: OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
        );
    }
}

impl OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType::destroy_element_of_impl_corpus_type(this as *mut OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType);
    }
}

impl OptionalCopyAssignBaseElementOfImplCorpusTypeTupleBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __optional_move_base::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::destroy_element_of_impl_corpus_type(
            this as *mut __optional_move_base<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >,
        );
    }
}

impl OptionalCopyAssignBaseI32TupleBool {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_move_base::<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>::destroy_i32(
            this as *mut __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
        );
    }
}

impl OptionalCopyAssignBaseI32TupleU8 {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: *const TupleI32I32U8) -> Self {
        Self {
            base: __optional_move_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::with_in_place_t_i32(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32_ref(p1: in_place_t, p2: *mut TupleI32I32U8) -> Self {
        Self {
            base:
                __optional_move_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::with_in_place_t_i32_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        __optional_move_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::destroy_i32(
            this as *mut __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
        );
    }
}

impl OptionalCopyAssignBaseU8TupleList {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        __optional_move_base::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::destroy_u8(
            this as *mut __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
        );
    }
}

impl OptionalCopyAssignBaseTupleVariantVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        OptionalMoveBaseTupleVariant::destroy_tuple_variant(this as *mut OptionalMoveBaseTupleVariant);
    }
}

impl OptionalCopyAssignBaseCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        __optional_move_base::<
            TupleCopyableAnyTupleCopyableAny,
            __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
        >::destroy_copyable_any_tuple(
            this as *mut __optional_move_base<
                TupleCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
            >,
        );
    }
}

impl OptionalCopyAssignBaseTupleVariantList_2 {
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        __optional_move_base::<
            TupleElementOfImplCorpusTypeVariantList,
            __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
        >::destroy_tuple_list(
            this as *mut __optional_move_base<
                TupleElementOfImplCorpusTypeVariantList,
                __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
            >,
        );
    }
}

impl OptionalCopyAssignBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalMoveBaseStringVector::destroy_string_vector(this as *mut OptionalMoveBaseStringVector);
    }
}

impl OptionalCopyAssignBaseU8Vector {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, p2: *const vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalMoveBaseU8Vector::with_in_place_t_u8(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_u8_ref(p1: in_place_t, p2: *mut vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalMoveBaseU8Vector::with_in_place_t_u8_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalCopyAssignBaseU8DictionaryEntry {
    #[inline]
    pub unsafe fn construct_copy_u8(this: *mut Self, other: *const Self) {
        OptionalMoveBaseU8DictionaryEntry::construct_copy_u8(
            this as *mut OptionalMoveBaseU8DictionaryEntry,
            other as *const OptionalMoveBaseU8DictionaryEntry,
        );
    }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string_2(this: *mut Self, __opt: *const Self) -> *mut Self {
        __optional_storage_base::<string, __optional_destruct_base<string>>::__assign_from_string_optional_copy_assign_base_2(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl OptionalMoveAssignBaseTrue<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *const vector<IRObject, allocator<IRObject>>,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<Span<IRObject>>::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl OptionalMoveAssignBaseTrue<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self { base: OptionalCopyAssignBaseTrue::<bool>::with_in_place_t_and__bool_vector(p1, p2) }
    }
}

impl OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny::destroy_copyable_any(
            this as *mut OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny,
        );
    }
}

impl OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2::destroy_copyable_any(
            this as *mut OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2,
        );
    }
}

impl OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny,
        );
    }
}

impl OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        );
    }
}

impl OptionalMoveAssignBaseElementOfImplCorpusTypeTupleBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalCopyAssignBaseElementOfImplCorpusTypeTupleBool::destroy_element_of_impl_corpus_type(
            this as *mut OptionalCopyAssignBaseElementOfImplCorpusTypeTupleBool,
        );
    }
}

impl OptionalMoveAssignBaseI32TupleBool {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyAssignBaseI32TupleBool::destroy_i32(this as *mut OptionalCopyAssignBaseI32TupleBool);
    }
}

impl OptionalMoveAssignBaseI32TupleU8 {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: *const TupleI32I32U8) -> Self {
        Self { base: OptionalCopyAssignBaseI32TupleU8::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32_ref(p1: in_place_t, p2: *mut TupleI32I32U8) -> Self {
        Self { base: OptionalCopyAssignBaseI32TupleU8::with_in_place_t_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalCopyAssignBaseI32TupleU8::destroy_i32(this as *mut OptionalCopyAssignBaseI32TupleU8);
    }
}

impl OptionalMoveAssignBaseU8TupleList {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        OptionalCopyAssignBaseU8TupleList::destroy_u8(this as *mut OptionalCopyAssignBaseU8TupleList);
    }
}

impl OptionalMoveAssignBaseTupleVariantVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        OptionalCopyAssignBaseTupleVariantVariant::destroy_tuple_variant(
            this as *mut OptionalCopyAssignBaseTupleVariantVariant,
        );
    }
}

impl OptionalMoveAssignBaseCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        OptionalCopyAssignBaseCopyableAnyTupleTuple::destroy_copyable_any_tuple(
            this as *mut OptionalCopyAssignBaseCopyableAnyTupleTuple,
        );
    }
}

impl OptionalMoveAssignBaseTupleVariantList_2 {
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        OptionalCopyAssignBaseTupleVariantList_2::destroy_tuple_list(
            this as *mut OptionalCopyAssignBaseTupleVariantList_2,
        );
    }
}

impl OptionalMoveAssignBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalCopyAssignBaseStringVector::destroy_string_vector(this as *mut OptionalCopyAssignBaseStringVector);
    }
}

impl OptionalMoveAssignBaseU8Vector {
    #[inline]
    pub unsafe fn with_in_place_t_u8(p1: in_place_t, p2: *const vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalCopyAssignBaseU8Vector::with_in_place_t_u8(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_u8_ref(p1: in_place_t, p2: *mut vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalCopyAssignBaseU8Vector::with_in_place_t_u8_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveAssignBaseU8DictionaryEntry {
    #[inline]
    pub unsafe fn construct_copy_u8(this: *mut Self, __opt: *const Self) {
        OptionalCopyAssignBaseU8DictionaryEntry::construct_copy_u8(
            this as *mut OptionalCopyAssignBaseU8DictionaryEntry,
            __opt as *const OptionalCopyAssignBaseU8DictionaryEntry,
        );
    }
}

impl OptionalMoveAssignBaseASTNode {
    #[inline]
    pub unsafe fn assign_move_ast_node(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<ASTNode, __optional_destruct_base<ASTNode>>::__assign_from(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

impl OptionalCopyableAnyTupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny::destroy_copyable_any(
            this as *mut OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny,
        );
    }

    #[inline]
    pub unsafe fn emplace_copyable_any(
        this: *mut Self,
        __args: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    ) -> *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
        OptionalDestructBaseCopyableAnyTuple::reset_copyable_any(this as *mut OptionalDestructBaseCopyableAnyTuple);
        OptionalStorageBaseCopyableAnyTupleCopyableAny::__construct::<
            *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        >(this as *mut OptionalStorageBaseCopyableAnyTupleCopyableAny, __args);
        OptionalStorageBaseCopyableAnyTupleCopyableAny::__get_mut(
            this as *mut OptionalStorageBaseCopyableAnyTupleCopyableAny,
        )
    }
}

impl OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2::destroy_copyable_any(
            this as *mut OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2,
        );
    }

    #[inline]
    pub unsafe fn emplace_copyable_any(
        this: *mut Self,
        __args: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
    ) -> *mut tuple<CopyableAny, CopyableAny, CopyableAny> {
        __optional_destruct_base::<tuple<CopyableAny, CopyableAny, CopyableAny>>::reset_copyable_any(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseCopyableAnyTuple::__construct::<*mut tuple<CopyableAny, CopyableAny, CopyableAny>>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseCopyableAnyTuple::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl OptionalElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny,
        );
    }

    #[inline]
    pub unsafe fn from_v_element_of_impl_corpus_type(
        __v: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny::with_in_place_t_element_of_impl_corpus_type(IN_PLACE, __v), _of: std::marker::PhantomData }
    }
}

impl OptionalElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3,
        );
    }
}

impl OptionalElementOfImplCorpusTypeTupleBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        OptionalMoveAssignBaseElementOfImplCorpusTypeTupleBool::destroy_element_of_impl_corpus_type(
            this as *mut OptionalMoveAssignBaseElementOfImplCorpusTypeTupleBool,
        );
    }
}

impl OptionalI32TupleBool {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalMoveAssignBaseI32TupleBool::destroy_i32(this as *mut OptionalMoveAssignBaseI32TupleBool);
    }
}

impl OptionalI32TupleU8 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        OptionalMoveAssignBaseI32TupleU8::destroy_i32(this as *mut OptionalMoveAssignBaseI32TupleU8);
    }

    #[inline]
    pub unsafe fn from_v_i32(__v: *const TupleI32I32U8) -> Self {
        Self {
            base: OptionalMoveAssignBaseI32TupleU8::with_in_place_t_i32(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_v_i32_ref(__v: *mut TupleI32I32U8) -> Self {
        Self {
            base: OptionalMoveAssignBaseI32TupleU8::with_in_place_t_i32_ref(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalU8TupleList {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        OptionalMoveAssignBaseU8TupleList::destroy_u8(this as *mut OptionalMoveAssignBaseU8TupleList);
    }

    #[inline]
    pub unsafe fn emplace_u8(this: *mut Self, __args: *mut TupleU8ListTupleU8) -> *mut TupleU8ListTupleU8 {
        __optional_destruct_base::<TupleU8ListTupleU8>::reset_u8(
            this as *mut __optional_destruct_base<TupleU8ListTupleU8>,
        );
        __optional_storage_base::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::__construct_move(
            this as *mut __optional_storage_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
            __args,
        );
        __optional_storage_base::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::__get_mut(
            this as *mut __optional_storage_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
        )
    }
}

impl OptionalTupleVariantVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        OptionalMoveAssignBaseTupleVariantVariant::destroy_tuple_variant(
            this as *mut OptionalMoveAssignBaseTupleVariantVariant,
        );
    }
}

impl OptionalCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        OptionalMoveAssignBaseCopyableAnyTupleTuple::destroy_copyable_any_tuple(
            this as *mut OptionalMoveAssignBaseCopyableAnyTupleTuple,
        );
    }
}

impl OptionalTupleVariantList_2 {
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        OptionalMoveAssignBaseTupleVariantList_2::destroy_tuple_list(
            this as *mut OptionalMoveAssignBaseTupleVariantList_2,
        );
    }
}

impl OptionalStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        OptionalMoveAssignBaseStringVector::destroy_string_vector(this as *mut OptionalMoveAssignBaseStringVector);
    }
}

impl OptionalU8DictionaryEntry {
    #[inline]
    pub unsafe fn construct_copy_u8(this: *mut Self, other: *const Self) {
        OptionalMoveAssignBaseU8DictionaryEntry::construct_copy_u8(
            this as *mut OptionalMoveAssignBaseU8DictionaryEntry,
            other as *const OptionalMoveAssignBaseU8DictionaryEntry,
        );
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_u8(this: *mut Self, __v: *const DictionaryEntry<vector<u8, allocator<u8>>>) -> *mut Self {
        if OptionalStorageBaseU8DictionaryEntry::has_value(&raw const (*this).base.base.base.base.base) {
            DictionaryEntry::<vector<u8, allocator<u8>>>::assign_u8(
                OptionalStorageBaseU8DictionaryEntry::__get_mut(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseU8DictionaryEntry::__construct_u8_vector(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional<HeapEntryType> {
    #[inline]
    pub unsafe fn from_nullopt_t_heap_entry_type(p1: nullopt_t) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<HeapEntryType>::new_heap_entry_type() }
    }
}

impl optional<Span<IRObject>> {
    #[inline]
    pub unsafe fn from_v_ir_object(__v: *const vector<IRObject, allocator<IRObject>>) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<Span<IRObject>>::with_in_place_t_and__in_place_t(IN_PLACE, __v) }
    }
}

impl optional<bool> {
    #[inline]
    pub unsafe fn from_v_bool_vector(__v: __bit_reference<VectorBool>) -> Self {
        Self { base: OptionalMoveAssignBaseTrue::<bool>::with_in_place_t_and__bool_vector(IN_PLACE, __v) }
    }
}

impl OptionalU8Vector {
    #[inline]
    pub unsafe fn from_v_u8(__v: *const vector<u8, allocator<u8>>) -> Self {
        Self { base: OptionalMoveAssignBaseU8Vector::with_in_place_t_u8(IN_PLACE, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_u8_ref(__v: *mut vector<u8, allocator<u8>>) -> Self {
        Self {
            base: OptionalMoveAssignBaseU8Vector::with_in_place_t_u8_ref(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl optional<i32> {
    #[inline]
    pub unsafe fn assign_v_i32(this: *mut Self, __v: usize) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as i32;
        } else {
            __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::__construct_i32(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn assign_v_string(this: *mut Self, __v: *const [i8; 12]) -> *mut Self {
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            string::assign_str_2(
                __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v as *const i8,
            );
        } else {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__construct_string(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn value_or(ret: *mut string, this: *const Self, __v: *const [i8; 14]) {
        *ret = if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            string::new_copy(__optional_storage_base::<string, __optional_destruct_base<string>>::__get(
                &raw const (*this).base.base.base.base.base,
            ))
        } else {
            string::with_s(__v as *const i8, rt::zeroed!(allocator<i8>))
        };
    }
}

impl optional<string_view> {
    #[inline]
    pub unsafe fn assign_v_string_view(this: *mut Self, __v: *const string) -> *mut Self {
        if __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = string::to_string_view(__v);
        } else {
            __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::__construct_string_view(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl OptionalIsolateWrapper {
    #[inline]
    pub unsafe fn emplace_counters_mode(this: *mut Self, __args: *mut CountersMode) -> *mut IsolateWrapper {
        __optional_destruct_base::<IsolateWrapper>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>::__construct_isolate_wrapper(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl optional_2<ZoneVector<Trivial>, OptionalMoveBaseTrivial> {
    #[inline]
    pub unsafe fn emplace_with_il_trivial(
        this: *mut Self,
        __il: initializer_list<Trivial>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<Trivial> {
        __optional_destruct_base::<ZoneVector<Trivial>>::reset_2(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseTrivial::__construct_4::<
            initializer_list<Trivial>,
            *mut Zone,
            *mut initializer_list<Trivial>,
            *mut Zone,
        >(&raw mut (*this).base.base.base.base.base, __il, *__args);
        OptionalStorageBaseTrivial::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for OptionalCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAny) { OptionalCopyableAny::destroy(this) }
}

impl rt::Destroy for optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>) {
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::destroy(this)
    }
}

impl rt::Destroy for OptionalI32VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32VectorDictionaryEntry) { OptionalI32VectorDictionaryEntry::destroy(this) }
}

impl rt::Destroy for OptionalU8DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8DictionaryEntry) { OptionalU8DictionaryEntry::destroy(this) }
}

impl rt::Destroy for OptionalU16DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU16DictionaryEntry) { OptionalU16DictionaryEntry::destroy(this) }
}

impl rt::Destroy for OptionalASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalASTNode) { OptionalASTNode::destroy(this) }
}

impl rt::Destroy for OptionalIRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalIRObject) { OptionalIRObject::destroy(this) }
}

impl rt::Destroy for OptionalCopyableAnyList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyList) { OptionalCopyableAnyList::destroy(this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeList) {
        OptionalElementOfImplCorpusTypeList::destroy_3(this)
    }
}

impl rt::Destroy for OptionalI32List {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32List) { OptionalI32List::destroy_3(this) }
}

impl rt::Destroy for OptionalI8List {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI8List) { OptionalI8List::destroy_3(this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeListElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeListElementOfImplCorpusType) {
        OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::destroy_3(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeListU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeListU8) {
        OptionalElementOfImplCorpusTypeListU8::destroy_3(this)
    }
}

impl rt::Destroy for OptionalU8ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8ListTuple) { OptionalU8ListTuple::destroy(this) }
}

impl rt::Destroy for OptionalStringList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringList) { OptionalStringList::destroy(this) }
}

impl rt::Destroy for OptionalI8TupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI8TupleList) { OptionalI8TupleList::destroy_3(this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariant) {
        OptionalElementOfImplCorpusTypeVariant::destroy_3(this)
    }
}

impl rt::Destroy for OptionalVariantTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVariantTuple) { OptionalVariantTuple::destroy(this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantList) {
        OptionalElementOfImplCorpusTypeVariantList::destroy_3(this)
    }
}

impl rt::Destroy for OptionalU8List {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8List) { OptionalU8List::destroy_3(this) }
}

impl rt::Destroy for OptionalTupleVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantList) { OptionalTupleVariantList::destroy(this) }
}

impl rt::Destroy for OptionalCopyableAnyTupleCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny) {
        OptionalCopyableAnyTupleCopyableAnyCopyableAny::destroy_copyable_any(this)
    }
}

impl rt::Destroy for OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2) {
        OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::destroy_copyable_any(this)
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

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny_2::destroy(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny_3::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType) {
        OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple) {
        OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::destroy(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleBool) {
        OptionalElementOfImplCorpusTypeTupleBool::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for OptionalASTNodeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalASTNodeTuple) { OptionalASTNodeTuple::destroy(this) }
}

impl rt::Destroy for OptionalI32TupleBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32TupleBool) { OptionalI32TupleBool::destroy_i32(this) }
}

impl rt::Destroy for OptionalI32TupleU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32TupleU8) { OptionalI32TupleU8::destroy_i32(this) }
}

impl rt::Destroy for OptionalCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyListTuple) { OptionalCopyableAnyListTuple::destroy(this) }
}

impl rt::Destroy for OptionalI32ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32ListTuple) { OptionalI32ListTuple::destroy(this) }
}

impl rt::Destroy for OptionalU8TupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleList) { OptionalU8TupleList::destroy_u8(this) }
}

impl rt::Destroy for OptionalStringTupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleList) { OptionalStringTupleList::destroy(this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariant_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariant_2) {
        OptionalElementOfImplCorpusTypeVariant_2::destroy(this)
    }
}

impl rt::Destroy for OptionalTupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleList) { OptionalTupleList::destroy(this) }
}

impl rt::Destroy for OptionalTupleVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantVariant) {
        OptionalTupleVariantVariant::destroy_tuple_variant(this)
    }
}

impl rt::Destroy for OptionalU8TupleList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleList_2) { OptionalU8TupleList_2::destroy(this) }
}

impl rt::Destroy for OptionalVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVariantList) { OptionalVariantList::destroy(this) }
}

impl rt::Destroy for OptionalStringTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleCopyableAny) { OptionalStringTupleCopyableAny::destroy(this) }
}

impl rt::Destroy for OptionalStringTupleString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleString) { OptionalStringTupleString::destroy(this) }
}

impl rt::Destroy for OptionalStringTupleI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleI8) { OptionalStringTupleI8::destroy(this) }
}

impl rt::Destroy for OptionalCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleTuple) {
        OptionalCopyableAnyTupleTuple::destroy_copyable_any_tuple(this)
    }
}

impl rt::Destroy for optional_2<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>) {
        optional_2::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::destroy(this)
    }
}

impl rt::Destroy for OptionalU8TupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleTuple) { OptionalU8TupleTuple::destroy(this) }
}

impl rt::Destroy for OptionalTupleVariantList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantList_2) { OptionalTupleVariantList_2::destroy_tuple_list(this) }
}

impl rt::Destroy for OptionalI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32VectorTuple) { OptionalI32VectorTuple::destroy(this) }
}

impl rt::Destroy for OptionalCopyableAnyVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyVariant) { OptionalCopyableAnyVariant::destroy(this) }
}

impl rt::Destroy for optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
    ) {
        optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::destroy(
            this,
        )
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantI8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantI8U8) {
        OptionalElementOfImplCorpusTypeVariantI8U8::destroy(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantI8U16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantI8U16) {
        OptionalElementOfImplCorpusTypeVariantI8U16::destroy(this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantVariant) {
        OptionalElementOfImplCorpusTypeVariantVariant::destroy(this)
    }
}

impl rt::Destroy for OptionalList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalList) { OptionalList::destroy(this) }
}

impl rt::Destroy for OptionalRegexpDFAEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRegexpDFAEdge) { OptionalRegexpDFAEdge::destroy(this) }
}

impl rt::Destroy for OptionalI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32Vector) { OptionalI32Vector::destroy(this) }
}

impl rt::Destroy for OptionalStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringVector) { OptionalStringVector::destroy_string_vector(this) }
}

impl rt::Destroy for OptionalU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8Vector) { OptionalU8Vector::destroy(this) }
}

impl rt::Destroy for OptionalU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU16) { OptionalU16::destroy(this) }
}

impl rt::Destroy for optional_2<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>) {
        optional_2::<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>) {
        optional_2::<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>) {
        optional_2::<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>) {
        optional_2::<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ZoneVector<Trivial>, OptionalMoveBaseTrivial> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ZoneVector<Trivial>, OptionalMoveBaseTrivial>) {
        optional_2::<ZoneVector<Trivial>, OptionalMoveBaseTrivial>::destroy_2(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerBranchEliminationReducer>, OptionalMoveBaseAssemblerBranchEliminationReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerBranchEliminationReducer>,
            OptionalMoveBaseAssemblerBranchEliminationReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerBranchEliminationReducer>, OptionalMoveBaseAssemblerBranchEliminationReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
        OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
        OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
            OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
            OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
        OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
            OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
            OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
        OptionalMoveBaseAssemblerLateLoadEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
        OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>,
    ) {
        optional_2::<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerMachineLoweringReducer>, OptionalMoveBaseAssemblerMachineLoweringReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerMachineLoweringReducer>,
            OptionalMoveBaseAssemblerMachineLoweringReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerMachineLoweringReducer>, OptionalMoveBaseAssemblerMachineLoweringReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerSelectLoweringReducer>, OptionalMoveBaseAssemblerSelectLoweringReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerSelectLoweringReducer>,
            OptionalMoveBaseAssemblerSelectLoweringReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerSelectLoweringReducer>, OptionalMoveBaseAssemblerSelectLoweringReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
        OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
            OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
            OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<CatchScopeImpl<AssemblerValueNumberingReducer>, OptionalMoveBaseAssemblerValueNumberingReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerValueNumberingReducer>,
            OptionalMoveBaseAssemblerValueNumberingReducer,
        >,
    ) {
        optional_2::<CatchScopeImpl<AssemblerValueNumberingReducer>, OptionalMoveBaseAssemblerValueNumberingReducer>::destroy(this)
    }
}

impl rt::Destroy
    for optional_2<
        CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
        OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional_2<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
        >,
    ) {
        optional_2::<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
        >::destroy(this)
    }
}

impl rt::Destroy for OptionalCodeSpaceWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCodeSpaceWriteScope) { OptionalCodeSpaceWriteScope::destroy(this) }
}
