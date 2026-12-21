//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use std::marker::PhantomData;
use crate::lib::absl::types::span::Span;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::__list_node;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    FakeH1Opt, FakeH2Opt, OptionalASTNode, OptionalASTNodeTuple, OptionalCodeSpaceWriteScope,
    OptionalCopyAssignBaseCopyableAny, OptionalCopyAssignBaseCopyableAnyTuple,
    OptionalCopyAssignBaseCopyableAnyTupleCopyableAny, OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalCopyAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType, OptionalCopyAssignBaseFalse,
    OptionalCopyAssignBaseI32VectorTuple, OptionalCopyAssignBaseStringBasicString,
    OptionalCopyAssignBaseStringTupleCopyableAny, OptionalCopyAssignBaseStringTupleI8,
    OptionalCopyAssignBaseStringTupleString, OptionalCopyAssignBaseStringVector, OptionalCopyBaseCopyableAnyTupleTuple,
    OptionalCopyBaseFalse, OptionalCopyBaseStringVector, OptionalCopyableAny, OptionalCopyableAnyList,
    OptionalCopyableAnyListTuple, OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
    OptionalCopyableAnyTupleTuple, OptionalCopyableAnyVariant, OptionalDestructBaseCopyableAnyTuple,
    OptionalDestructBaseTrue, OptionalElementOfImplCorpusTypeList,
    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, OptionalElementOfImplCorpusTypeListU8,
    OptionalElementOfImplCorpusTypeTupleBool, OptionalElementOfImplCorpusTypeTupleCopyableAny,
    OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeVariant, OptionalElementOfImplCorpusTypeVariantI8U16,
    OptionalElementOfImplCorpusTypeVariantI8U8, OptionalElementOfImplCorpusTypeVariantList,
    OptionalElementOfImplCorpusTypeVariantVariant, OptionalElementOfImplCorpusTypeVariant_2,
    OptionalFuzzTestFuzzerImplInput, OptionalI32List, OptionalI32ListTuple, OptionalI32TupleBool, OptionalI32TupleU8,
    OptionalI32Vector, OptionalI32VectorDictionaryEntry, OptionalI32VectorTuple, OptionalI8List, OptionalI8TupleList,
    OptionalIRObject, OptionalList, OptionalMoveAssignBaseASTNode, OptionalMoveAssignBaseCopyableAny,
    OptionalMoveAssignBaseCopyableAnyTuple, OptionalMoveAssignBaseCopyableAnyTupleCopyableAny,
    OptionalMoveAssignBaseElementOfImplCorpusTypeList, OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalMoveAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType, OptionalMoveAssignBaseFalse,
    OptionalMoveAssignBaseI32VectorTuple, OptionalMoveAssignBaseStringBasicString,
    OptionalMoveAssignBaseStringTupleCopyableAny, OptionalMoveAssignBaseStringTupleI8,
    OptionalMoveAssignBaseStringTupleString, OptionalMoveAssignBaseStringVector,
    OptionalMoveBaseAssemblerBranchEliminationReducer,
    OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducer, OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
    OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
    OptionalMoveBaseAssemblerLateLoadEliminationReducer, OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
    OptionalMoveBaseAssemblerLoopPeelingReducer, OptionalMoveBaseAssemblerMachineLoweringReducer,
    OptionalMoveBaseAssemblerMachineOptimizationReducer, OptionalMoveBaseAssemblerSelectLoweringReducer,
    OptionalMoveBaseAssemblerStoreStoreEliminationReducer, OptionalMoveBaseAssemblerValueNumberingReducer,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducer, OptionalMoveBaseCopyAssignable,
    OptionalMoveBaseCopyableAnyTupleTuple, OptionalMoveBaseCopyableAnyVariant, OptionalMoveBaseCppGCManagedPtr,
    OptionalMoveBaseIRObject, OptionalMoveBaseMoveAssignable, OptionalMoveBaseNotAssignable,
    OptionalMoveBaseStringDictionaryEntry, OptionalMoveBaseStringVector, OptionalMoveBaseTrivial, OptionalMoveBaseTrue,
    OptionalRegexpDFAEdge, OptionalSourceFileMap, OptionalStorageBaseCopyAssignable,
    OptionalStorageBaseCopyableAnyTupleTuple, OptionalStorageBaseIRObject, OptionalStorageBaseMoveAssignable,
    OptionalStorageBaseNotAssignable, OptionalStorageBaseStringDictionaryEntry, OptionalStorageBaseStringVector,
    OptionalStorageBaseU8DictionaryEntry, OptionalStringBasicString, OptionalStringFlatHashMap, OptionalStringList,
    OptionalStringTupleCopyableAny, OptionalStringTupleI8, OptionalStringTupleList, OptionalStringTupleString,
    OptionalStringVector, OptionalTupleList, OptionalTupleVariantList, OptionalTupleVariantList_2,
    OptionalTupleVariantVariant, OptionalU16, OptionalU16DictionaryEntry, OptionalU8DictionaryEntry, OptionalU8List,
    OptionalU8ListTuple, OptionalU8TupleList, OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalU8Vector,
    OptionalVariantList, OptionalVariantTuple, __optional_copy_assign_base, __optional_copy_base,
    __optional_destruct_base, __optional_move_assign_base, __optional_move_base, __optional_storage_base, optional,
    optional_2, optional_3,
};
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleTuple, TupleU8ListU8,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::variant::{CopyConstructorStringTuple, TraitsString, VariantElementOfImplCorpusType, variant};
use crate::lib::vector::vector;
use crate::src::base::platform::time::TimeTicks;
use crate::src::compiler::turboshaft::assembler::CatchScopeImpl;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::torque::source_positions::SourceFileMap;
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_copy_assignable, __construct_at_move_assignable, __construct_at_not_assignable,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny, TupleI32VectorI32,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString, TupleU8Tuple,
    TupleVariant,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::test_utils::IsolateWrapper;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapString;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use rt::{Place as _, Ptr, Text as _};

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_usize(__x: Ptr<optional_2<usize>>, __y: Ptr<optional_2<usize>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    *(*__x).deref() == *(*__y).deref()
}

#[inline]
pub unsafe fn eq_fake_h1(__x: Ptr<FakeH1Opt>, __y: Ptr<FakeH1Opt>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    (*(*__x).deref()).eq(*(*__y).deref())
}

#[inline]
pub unsafe fn eq_fake_h2(__x: Ptr<FakeH2Opt>, __y: Ptr<FakeH2Opt>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    (*(*__x).deref()).eq(*(*__y).deref())
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_usize_2(__x: Ptr<optional_2<usize>>, __v: Ptr<usize>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[inline]
pub unsafe fn eq_u32(__v: Ptr<u32>, __x: Ptr<optional_2<usize>>) -> bool {
    if __x.has_value() {
        return *__v as usize == *(*__x).deref();
    }
    false
}

#[inline]
pub unsafe fn ne(__x: Ptr<optional_2<i32>>, __v: Ptr<i32>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() != *__v;
    }
    true
}

impl __optional_destruct_base<CopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_ref(p1: in_place_t, __args: Ptr<CopyableAny>) -> Self {
        Self { __val: CopyableAny::new_copy(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_copyable_any(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<FuzzTestFuzzerImplInput> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl __optional_destruct_base<ASTNode> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<ASTNode>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_ast_node(&self, p1: in_place_t, __args: Ptr<ASTNode>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn reset_ast_node(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<IRObject> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<IRObject>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, __args: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self { __val: TupleCopyableAnyCopyableAny::new_move(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_copyable_any_tuple(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<TupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, __args: Ptr<TupleCopyableAny>) -> Self {
        Self { __val: TupleCopyableAny::new_move(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_copyable_any_tuple(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        __args: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self { __val: TupleElementOfImplCorpusTypeCopyableAny::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        __args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            __val: TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_move(__args),
            __engaged: true,
        }
    }
}

impl __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(
        &self,
        p1: in_place_t,
        __args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        __args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<TupleVariant> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<TupleVariant>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_tuple(&self, p1: in_place_t, __args: Ptr<TupleVariant>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<TupleU8ListU8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<TupleU8ListU8>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_u8(&self, p1: in_place_t, __args: Ptr<TupleU8ListU8>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, __args: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self { __val: TupleStringBasicStringCopyableAny::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, __args: Ptr<TupleStringBasicStringString>) -> Self {
        Self { __val: TupleStringBasicStringString::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, __args: Ptr<TupleStringBasicStringI8>) -> Self {
        Self { __val: TupleStringBasicStringI8::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TupleTuple<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple_tuple(
        p1: in_place_t,
        __args: Ptr<TupleTuple<TupleCopyableAny>>,
    ) -> Self {
        Self { __val: TupleTuple::<TupleCopyableAny>::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<TupleU8Tuple> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<TupleU8Tuple>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_u8_list(&self, p1: in_place_t, __args: Ptr<TupleU8Tuple>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, __args: Ptr<TupleI32VectorI32>) -> Self {
        Self { __val: TupleI32VectorI32::new_move(__args), __engaged: true }
    }
}

impl __optional_destruct_base<VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<VariantElementOfImplCorpusType>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_element_of_impl_corpus_type_variant(
        &self,
        p1: in_place_t,
        __args: Ptr<VariantElementOfImplCorpusType>,
    ) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy_string(&self) {
        if self.__engaged {
            self.__val.destroy_2();
        }
    }
}

impl __optional_destruct_base<IsolateWrapper> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_isolate_wrapper(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CppGCManagedPtr<NativeModule>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_cpp_gc_managed_ptr(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<HandleScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_handle_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<PersistentHandlesScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_persistent_handles_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<CodeSpaceWriteScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_code_space_write_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl OptionalDestructBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn reset_copyable_any_tuple(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl OptionalDestructBaseTrue<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_ir_object(
        p1: in_place_t,
        __args: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self {
        Self { __val: Span::from_vector(__args), __engaged: true }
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
    pub unsafe fn with_in_place_t_and_in_place_t_ir_object(
        p1: in_place_t,
        p2: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::<Span<IRObject>>::with_in_place_t_ir_object(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<bool, OptionalDestructBaseTrue<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self { base: OptionalDestructBaseTrue::<bool>::with_in_place_t_bool_vector(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_copyable_any_ref(p1: in_place_t, p2: Ptr<CopyableAny>) -> Self {
        Self {
            base: __optional_destruct_base::<CopyableAny>::with_in_place_t_copyable_any_ref(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_copyable_any(p1: in_place_t, p2: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self {
            base: __optional_destruct_base::<TupleCopyableAnyCopyableAny>::with_in_place_t_copyable_any_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_copyable_any(p1: in_place_t, p2: Ptr<TupleCopyableAny>) -> Self {
        Self {
            base: __optional_destruct_base::<TupleCopyableAny>::with_in_place_t_copyable_any_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl
    __optional_storage_base<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_and_copyable_any(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self { base: __optional_destruct_base::<TupleElementOfImplCorpusTypeCopyableAny>::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: PhantomData }
    }
}

impl
    __optional_storage_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_and_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self { base: __optional_destruct_base::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: PhantomData }
    }
}

impl
    __optional_storage_base<
        TupleStringBasicStringCopyableAny,
        __optional_destruct_base<TupleStringBasicStringCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_and_copyable_any(p1: in_place_t, p2: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self {
            base: __optional_destruct_base::<TupleStringBasicStringCopyableAny>::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__string(p1: in_place_t, p2: Ptr<TupleStringBasicStringString>) -> Self {
        Self {
            base: __optional_destruct_base::<TupleStringBasicStringString>::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8(p1: in_place_t, p2: Ptr<TupleStringBasicStringI8>) -> Self {
        Self {
            base: __optional_destruct_base::<TupleStringBasicStringI8>::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalStorageBaseCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn with_in_place_t_and_copyable_any(p1: in_place_t, p2: Ptr<TupleTuple<TupleCopyableAny>>) -> Self {
        Self {
            base: __optional_destruct_base::<TupleTuple<TupleCopyableAny>>::with_in_place_t_copyable_any_tuple_tuple(
                p1, p2,
            ),
            _of: PhantomData,
        }
    }
}

impl __optional_storage_base<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i32(p1: in_place_t, p2: Ptr<TupleI32VectorI32>) -> Self {
        Self { base: __optional_destruct_base::<TupleI32VectorI32>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }
}

impl OptionalStorageBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string(&self) {
        __optional_destruct_base::<vector<string, allocator<string>>>::destroy_string(self);
    }
}

impl OptionalStorageBaseCopyAssignable {
    #[inline]
    pub unsafe fn __construct_copy_assignable(&self, __args: initializer_list<CopyAssignable>, __args_2: Ptr<Zone>) {
        __construct_at_copy_assignable(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl OptionalStorageBaseMoveAssignable {
    #[inline]
    pub unsafe fn __construct_move_assignable(&self, __args: initializer_list<MoveAssignable>, __args_2: Ptr<Zone>) {
        __construct_at_move_assignable(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl OptionalStorageBaseNotAssignable {
    #[inline]
    pub unsafe fn __construct_not_assignable(&self, __args: initializer_list<NotAssignable>, __args_2: Ptr<Zone>) {
        __construct_at_not_assignable(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_storage_base<ASTNode, __optional_destruct_base<ASTNode>> {
    #[inline]
    pub unsafe fn __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseASTNode>) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_ast_node();
        } else {
            self.__construct::<ASTNode, _>(Self::__get_move(&*__opt));
        }
    }
}

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn __assign_from_string_optional_copy_assign_base(
        &self,
        __opt: Ptr<OptionalCopyAssignBaseStringBasicString>,
    ) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_str_str_2(Self::__get(&*__opt));
            }
        } else if self.__engaged {
            self.reset_2();
        } else {
            self.__construct::<Ptr<string>, _>(Self::__get(&*__opt));
        }
    }
}

impl __optional_copy_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_ir_object(
        p1: in_place_t,
        p2: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self {
        Self { base: OptionalStorageBaseIRObject::with_in_place_t_and_in_place_t_ir_object(p1, p2) }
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

impl OptionalCopyBaseFalse<CopyableAny, __optional_destruct_base<CopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any(p1: in_place_t, p2: Ptr<CopyableAny>) -> Self {
        Self { base: __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::with_in_place_t_and_copyable_any_ref(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyBaseFalse<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self {
            base: __optional_storage_base::<
                TupleCopyableAnyCopyableAny,
                __optional_destruct_base<TupleCopyableAnyCopyableAny>,
            >::with_in_place_t_and_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyBaseFalse<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAny>) -> Self {
        Self { base: __optional_storage_base::<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>::with_in_place_t_and_in_place_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl
    OptionalCopyBaseFalse<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: __optional_storage_base::<
                TupleElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
            >::with_in_place_t_and_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl
    OptionalCopyBaseFalse<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: __optional_storage_base::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::with_in_place_t_and_element_of_impl_corpus_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl
    OptionalCopyBaseFalse<
        TupleStringBasicStringCopyableAny,
        __optional_destruct_base<TupleStringBasicStringCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self {
            base: __optional_storage_base::<
                TupleStringBasicStringCopyableAny,
                __optional_destruct_base<TupleStringBasicStringCopyableAny>,
            >::with_in_place_t_and_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyBaseFalse<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>> {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringString>) -> Self {
        Self {
            base: __optional_storage_base::<
                TupleStringBasicStringString,
                __optional_destruct_base<TupleStringBasicStringString>,
            >::with_in_place_t_and__string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyBaseFalse<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>> {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringI8>) -> Self {
        Self { base: __optional_storage_base::<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>::with_in_place_t_and__i8(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyBaseCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple_tuple(
        p1: in_place_t,
        p2: Ptr<TupleTuple<TupleCopyableAny>>,
    ) -> Self {
        Self {
            base: OptionalStorageBaseCopyableAnyTupleTuple::with_in_place_t_and_copyable_any(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyBaseFalse<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>> {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: Ptr<TupleI32VectorI32>) -> Self {
        Self { base: __optional_storage_base::<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>::with_in_place_t_and__i32(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string(&self) { OptionalStorageBaseStringVector::destroy_string(self); }
}

impl OptionalMoveBaseIRObject {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_ir_object(
        p1: in_place_t,
        p2: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<Span<IRObject>>::with_in_place_t_and_in_place_t_ir_object(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveBaseTrue<bool, __optional_copy_base<bool>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self { base: __optional_copy_base::<bool>::with_in_place_t_and__bool_vector(p1, p2), _of: PhantomData }
    }
}

impl __optional_move_base<CopyableAny, __optional_destruct_base<CopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any(p1: in_place_t, p2: Ptr<CopyableAny>) -> Self {
        Self { base: OptionalCopyBaseFalse::<CopyableAny, __optional_destruct_base<CopyableAny>>::with_in_place_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl __optional_move_base<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<
                TupleCopyableAnyCopyableAny,
                __optional_destruct_base<TupleCopyableAnyCopyableAny>,
            >::with_in_place_t_copyable_any_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_move_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAny>) -> Self {
        Self { base: OptionalCopyBaseFalse::<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>::with_in_place_t_copyable_any_tuple(p1, p2), _of: PhantomData }
    }
}

impl
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<
                TupleElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
            >::with_in_place_t_element_of_impl_corpus_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::with_in_place_t_element_of_impl_corpus_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl
    __optional_move_base<TupleStringBasicStringCopyableAny, __optional_destruct_base<TupleStringBasicStringCopyableAny>>
{
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<
                TupleStringBasicStringCopyableAny,
                __optional_destruct_base<TupleStringBasicStringCopyableAny>,
            >::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_move_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>> {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringString>) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<
                TupleStringBasicStringString,
                __optional_destruct_base<TupleStringBasicStringString>,
            >::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_move_base<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>> {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringI8>) -> Self {
        Self { base: OptionalCopyBaseFalse::<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>::with_in_place_t_string(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple_tuple(
        p1: in_place_t,
        p2: Ptr<TupleTuple<TupleCopyableAny>>,
    ) -> Self {
        Self {
            base: OptionalCopyBaseCopyableAnyTupleTuple::with_in_place_t_copyable_any_tuple_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl __optional_move_base<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>> {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: Ptr<TupleI32VectorI32>) -> Self {
        Self { base: OptionalCopyBaseFalse::<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string(&self) { OptionalCopyBaseStringVector::destroy_string(self); }
}

impl __optional_copy_assign_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_ir_object(
        p1: in_place_t,
        p2: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self {
        Self { base: OptionalMoveBaseIRObject::with_in_place_t_and_in_place_t_ir_object(p1, p2) }
    }
}

impl __optional_copy_assign_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<bool, __optional_copy_base<bool>>::with_in_place_t_and__bool_vector(p1, p2),
        }
    }
}

impl OptionalCopyAssignBaseCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any(p1: in_place_t, p2: Ptr<CopyableAny>) -> Self {
        Self {
            base:
                __optional_move_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::with_in_place_t_copyable_any(
                    p1, p2,
                ),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self {
            base: __optional_move_base::<
                TupleCopyableAnyCopyableAny,
                __optional_destruct_base<TupleCopyableAnyCopyableAny>,
            >::with_in_place_t_copyable_any_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAny>) -> Self {
        Self { base: __optional_move_base::<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>::with_in_place_t_copyable_any_tuple(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: __optional_move_base::<
                TupleElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
            >::with_in_place_t_element_of_impl_corpus_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self {
            base: __optional_move_base::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::with_in_place_t_element_of_impl_corpus_type(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseStringTupleCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self {
            base: __optional_move_base::<
                TupleStringBasicStringCopyableAny,
                __optional_destruct_base<TupleStringBasicStringCopyableAny>,
            >::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseStringTupleString {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringString>) -> Self {
        Self {
            base: __optional_move_base::<
                TupleStringBasicStringString,
                __optional_destruct_base<TupleStringBasicStringString>,
            >::with_in_place_t_string(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseStringTupleI8 {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringI8>) -> Self {
        Self { base: __optional_move_base::<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>::with_in_place_t_string(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseFalse<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple_tuple(
        p1: in_place_t,
        p2: Ptr<TupleTuple<TupleCopyableAny>>,
    ) -> Self {
        Self {
            base: OptionalMoveBaseCopyableAnyTupleTuple::with_in_place_t_copyable_any_tuple_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyAssignBaseI32VectorTuple {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: Ptr<TupleI32VectorI32>) -> Self {
        Self { base: __optional_move_base::<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }
}

impl OptionalCopyAssignBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string(&self) { OptionalMoveBaseStringVector::destroy_string(self); }
}

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string_2(&self, __opt: Ptr<Self>) -> Ptr<Self> {
        __optional_storage_base::<string, __optional_destruct_base<string>>::__assign_from_string_optional_copy_assign_base(self, __opt);
        self.p()
    }
}

impl __optional_move_assign_base<Span<IRObject>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_in_place_t_ir_object(
        p1: in_place_t,
        p2: Ptr<vector<IRObject, allocator<IRObject>>>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<Span<IRObject>>::with_in_place_t_and_in_place_t_ir_object(p1, p2) }
    }
}

impl __optional_move_assign_base<bool> {
    #[inline]
    pub unsafe fn with_in_place_t_and__bool_vector(p1: in_place_t, p2: __bit_reference<VectorBool>) -> Self {
        Self { base: __optional_copy_assign_base::<bool>::with_in_place_t_and__bool_vector(p1, p2) }
    }
}

impl OptionalMoveAssignBaseCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any(p1: in_place_t, p2: Ptr<CopyableAny>) -> Self {
        Self { base: OptionalCopyAssignBaseCopyableAny::with_in_place_t_copyable_any(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self {
            base: OptionalCopyAssignBaseCopyableAnyTupleCopyableAny::with_in_place_t_copyable_any_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseCopyableAnyTuple {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple(p1: in_place_t, p2: Ptr<TupleCopyableAny>) -> Self {
        Self {
            base: OptionalCopyAssignBaseCopyableAnyTuple::with_in_place_t_copyable_any_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

impl OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_in_place_t_element_of_impl_corpus_type(
        p1: in_place_t,
        p2: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType::with_in_place_t_element_of_impl_corpus_type(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseStringTupleCopyableAny {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self { base: OptionalCopyAssignBaseStringTupleCopyableAny::with_in_place_t_string(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseStringTupleString {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringString>) -> Self {
        Self { base: OptionalCopyAssignBaseStringTupleString::with_in_place_t_string(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseStringTupleI8 {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, p2: Ptr<TupleStringBasicStringI8>) -> Self {
        Self { base: OptionalCopyAssignBaseStringTupleI8::with_in_place_t_string(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseFalse<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> {
    #[inline]
    pub unsafe fn with_in_place_t_copyable_any_tuple_tuple(
        p1: in_place_t,
        p2: Ptr<TupleTuple<TupleCopyableAny>>,
    ) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::with_in_place_t_copyable_any_tuple_tuple(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseI32VectorTuple {
    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, p2: Ptr<TupleI32VectorI32>) -> Self {
        Self { base: OptionalCopyAssignBaseI32VectorTuple::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveAssignBaseStringVector {
    #[inline]
    pub unsafe fn destroy_string(&self) { OptionalCopyAssignBaseStringVector::destroy_string(self); }
}

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_string(&self, other: Ptr<Self>) -> Ptr<Self> {
        OptionalCopyAssignBaseStringBasicString::assign_string_2(self, other.cast());
        self.p()
    }
}

impl OptionalElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(&self) {
        self.p().cast::<OptionalMoveAssignBaseElementOfImplCorpusTypeList>().destroy::<allocator<__list_node<usize>>>();
    }
}

impl OptionalStringVector {
    #[inline]
    pub unsafe fn destroy_string(&self) { self.p().cast::<OptionalMoveAssignBaseStringVector>().destroy_string(); }
}

impl optional_3<Span<IRObject>> {
    #[inline]
    pub unsafe fn from_value_ir_object(__v: Ptr<vector<IRObject, allocator<IRObject>>>) -> Self {
        Self {
            base: __optional_move_assign_base::<Span<IRObject>>::with_in_place_t_and_in_place_t_ir_object(
                IN_PLACE, __v,
            ),
        }
    }
}

impl optional_2<bool> {
    #[inline]
    pub unsafe fn from_value_bool_vector(__v: __bit_reference<VectorBool>) -> Self {
        Self { base: __optional_move_assign_base::<bool>::with_in_place_t_and__bool_vector(IN_PLACE, __v) }
    }
}

impl OptionalCopyableAny {
    #[inline]
    pub unsafe fn from_value_copyable_any(__v: Ptr<CopyableAny>) -> Self {
        Self { base: OptionalMoveAssignBaseCopyableAny::with_in_place_t_copyable_any(IN_PLACE, __v), _of: PhantomData }
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<CopyableAny>) -> Ptr<Self> {
        if __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&self.base) {
            __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::__get_mut(&self.base)
                .assign_move(__v);
        } else {
            __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::__construct::<
                CopyableAny,
                Ptr<CopyableAny>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn from_value_copyable_any_tuple(__v: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self {
            base: OptionalMoveAssignBaseCopyableAnyTupleCopyableAny::with_in_place_t_copyable_any_tuple(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl OptionalCopyableAnyTuple {
    #[inline]
    pub unsafe fn from_value_copyable_any_tuple(__v: Ptr<TupleCopyableAny>) -> Self {
        Self {
            base: OptionalMoveAssignBaseCopyableAnyTuple::with_in_place_t_copyable_any_tuple(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl OptionalElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline]
    pub unsafe fn from_value_element_of_impl_corpus_type(__v: Ptr<TupleElementOfImplCorpusTypeCopyableAny>) -> Self {
        Self { base: OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2::with_in_place_t_element_of_impl_corpus_type(IN_PLACE, __v), _of: PhantomData }
    }
}

impl OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline]
    pub unsafe fn from_value_element_of_impl_corpus_type(
        __v: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> Self {
        Self { base: OptionalMoveAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType::with_in_place_t_element_of_impl_corpus_type(IN_PLACE, __v), _of: PhantomData }
    }
}

impl OptionalStringTupleCopyableAny {
    #[inline]
    pub unsafe fn from_value_string(__v: Ptr<TupleStringBasicStringCopyableAny>) -> Self {
        Self {
            base: OptionalMoveAssignBaseStringTupleCopyableAny::with_in_place_t_string(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl OptionalStringTupleString {
    #[inline]
    pub unsafe fn from_value_string(__v: Ptr<TupleStringBasicStringString>) -> Self {
        Self { base: OptionalMoveAssignBaseStringTupleString::with_in_place_t_string(IN_PLACE, __v), _of: PhantomData }
    }
}

impl OptionalStringTupleI8 {
    #[inline]
    pub unsafe fn from_value_string(__v: Ptr<TupleStringBasicStringI8>) -> Self {
        Self { base: OptionalMoveAssignBaseStringTupleI8::with_in_place_t_string(IN_PLACE, __v), _of: PhantomData }
    }
}

impl optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> {
    #[inline]
    pub unsafe fn from_value_copyable_any_tuple_tuple(__v: Ptr<TupleTuple<TupleCopyableAny>>) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::with_in_place_t_copyable_any_tuple_tuple(IN_PLACE, __v), _of: PhantomData }
    }
}

impl OptionalI32VectorTuple {
    #[inline]
    pub unsafe fn from_value_i32(__v: Ptr<TupleI32VectorI32>) -> Self {
        Self { base: OptionalMoveAssignBaseI32VectorTuple::with_in_place_t_i32(IN_PLACE, __v), _of: PhantomData }
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn assign_optional_string(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<OptionalMoveAssignBaseStringBasicString>().assign_string(other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<[i8; 12]>) -> Ptr<Self> {
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(&self.base)
                .assign_str_2(__v.cast());
        } else {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__construct::<
                Ptr<[i8; 12]>,
                Ptr<[i8; 12]>,
            >(&self.base, __v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_string_2(&self, __v: Ptr<string>) -> Ptr<Self> {
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__get_mut(&self.base)
                .assign_str_str_2(__v);
        } else {
            __optional_storage_base::<string, __optional_destruct_base<string>>::__construct::<Ptr<string>, Ptr<string>>(
                &self.base, __v,
            );
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_or_i8(&self, ret: Ptr<string>, __v: Ptr<[i8; 14]>) {
        *ret.m() = if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.base) {
            string::new_copy(__optional_storage_base::<string, __optional_destruct_base<string>>::__get(&self.base))
        } else {
            string::with_value(__v.cast(), rt::zeroed!(allocator<i8>))
        };
    }
}

impl optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry> {
    #[inline]
    pub unsafe fn assign_value_string_dictionary_entry(&self, __v: Ptr<DictionaryEntry<string>>) -> Ptr<Self> {
        if OptionalStorageBaseStringDictionaryEntry::has_value(&self.base) {
            OptionalStorageBaseStringDictionaryEntry::__get_mut(&self.base).assign(__v);
        } else {
            OptionalStorageBaseStringDictionaryEntry::__construct::<
                Ptr<DictionaryEntry<string>>,
                Ptr<DictionaryEntry<string>>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalU8DictionaryEntry {
    #[inline]
    pub unsafe fn assign_value_u8(&self, __v: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>) -> Ptr<Self> {
        if OptionalStorageBaseU8DictionaryEntry::has_value(&self.base) {
            OptionalStorageBaseU8DictionaryEntry::__get_mut(&self.base).assign_u8(__v);
        } else {
            OptionalStorageBaseU8DictionaryEntry::__construct::<
                Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
                Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl OptionalFuzzTestFuzzerImplInput {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<FuzzTestFuzzerImplInput>) -> Ptr<Self> {
        if __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::has_value(&self.base) {
            __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::__get_mut(&self.base).assign(__v);
        } else {
            __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::__construct::<Ptr<FuzzTestFuzzerImplInput>, Ptr<FuzzTestFuzzerImplInput>>(&self.base, __v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_fuzz_test_fuzzer_impl_input(&self, __v: Ptr<FuzzTestFuzzerImplInput>) -> Ptr<Self> {
        if __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::has_value(&self.base) {
            __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::__get_mut(&self.base).assign_move(__v);
        } else {
            __optional_storage_base::<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>::__construct::<FuzzTestFuzzerImplInput, Ptr<FuzzTestFuzzerImplInput>>(&self.base, __v);
        }
        self.p()
    }
}

impl optional_2<i32> {
    #[inline]
    pub unsafe fn assign_value(&self, __v: usize) -> Ptr<Self> {
        if self.has_value() {
            *self.__get_mut().m() = __v as i32;
        } else {
            self.__construct::<Ptr<usize>, usize>(__v);
        }
        self.p()
    }
}

impl OptionalSourceFileMap {
    #[inline]
    pub unsafe fn assign_value_source_file_map(&self, __v: Ptr<SourceFileMap>) -> Ptr<Self> {
        if __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::has_value(&self.base) {
            __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::__get_mut(&self.base)
                .assign(__v);
        } else {
            __optional_storage_base::<SourceFileMap, __optional_destruct_base<SourceFileMap>>::__construct::<
                Ptr<SourceFileMap>,
                Ptr<SourceFileMap>,
            >(&self.base, __v);
        }
        self.p()
    }
}

impl optional_3<TimeTicks> {
    #[inline]
    pub unsafe fn value_or(&self, __v: Ptr<TimeTicks>) -> TimeTicks {
        if self.base.has_value() { *self.base.__get() } else { *__v }
    }
}

rt::leads!(OptionalStringFlatHashMap => FlatHashMapString, |this| this.arrow());

impl rt::Destroy for OptionalCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAny) { OptionalCopyableAny::destroy(&*this) }
}

impl rt::Destroy for optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>) {
        optional::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalI32VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32VectorDictionaryEntry) { OptionalI32VectorDictionaryEntry::destroy(&*this) }
}

impl rt::Destroy for OptionalU8DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8DictionaryEntry) { OptionalU8DictionaryEntry::destroy(&*this) }
}

impl rt::Destroy for OptionalU16DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU16DictionaryEntry) { OptionalU16DictionaryEntry::destroy(&*this) }
}

impl rt::Destroy for OptionalASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalASTNode) { OptionalASTNode::destroy(&*this) }
}

impl rt::Destroy for OptionalIRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalIRObject) { OptionalIRObject::destroy(&*this) }
}

impl rt::Destroy for OptionalCopyableAnyList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyList) { OptionalCopyableAnyList::destroy(&*this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeList) {
        OptionalElementOfImplCorpusTypeList::destroy_element_of_impl_corpus_type(&*this)
    }
}

impl rt::Destroy for OptionalI32List {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32List) { OptionalI32List::destroy(&*this) }
}

impl rt::Destroy for OptionalI8List {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI8List) { OptionalI8List::destroy(&*this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeListElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeListElementOfImplCorpusType) {
        OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeListU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeListU8) {
        OptionalElementOfImplCorpusTypeListU8::destroy(&*this)
    }
}

impl rt::Destroy for OptionalU8ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8ListTuple) { OptionalU8ListTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalStringList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringList) { OptionalStringList::destroy(&*this) }
}

impl rt::Destroy for OptionalI8TupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI8TupleList) { OptionalI8TupleList::destroy(&*this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariant) {
        OptionalElementOfImplCorpusTypeVariant::destroy(&*this)
    }
}

impl rt::Destroy for OptionalVariantTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVariantTuple) { OptionalVariantTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantList) {
        OptionalElementOfImplCorpusTypeVariantList::destroy(&*this)
    }
}

impl rt::Destroy for OptionalU8List {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8List) { OptionalU8List::destroy(&*this) }
}

impl rt::Destroy for OptionalTupleVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantList) { OptionalTupleVariantList::destroy(&*this) }
}

impl rt::Destroy for OptionalCopyableAnyTupleCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny) {
        OptionalCopyableAnyTupleCopyableAnyCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2) {
        OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::destroy(&*this)
    }
}

impl rt::Destroy for OptionalCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleCopyableAny) {
        OptionalCopyableAnyTupleCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for OptionalCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTuple) { OptionalCopyableAnyTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny_2::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAny_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3) {
        OptionalElementOfImplCorpusTypeTupleCopyableAny_3::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType) {
        OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple) {
        OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeTupleBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeTupleBool) {
        OptionalElementOfImplCorpusTypeTupleBool::destroy(&*this)
    }
}

impl rt::Destroy for OptionalASTNodeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalASTNodeTuple) { OptionalASTNodeTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalI32TupleBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32TupleBool) { OptionalI32TupleBool::destroy(&*this) }
}

impl rt::Destroy for OptionalI32TupleU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32TupleU8) { OptionalI32TupleU8::destroy(&*this) }
}

impl rt::Destroy for OptionalCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyListTuple) { OptionalCopyableAnyListTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalI32ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32ListTuple) { OptionalI32ListTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalU8TupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleList) { OptionalU8TupleList::destroy(&*this) }
}

impl rt::Destroy for OptionalStringTupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleList) { OptionalStringTupleList::destroy(&*this) }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariant_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariant_2) {
        OptionalElementOfImplCorpusTypeVariant_2::destroy(&*this)
    }
}

impl rt::Destroy for OptionalTupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleList) { OptionalTupleList::destroy(&*this) }
}

impl rt::Destroy for OptionalTupleVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantVariant) { OptionalTupleVariantVariant::destroy(&*this) }
}

impl rt::Destroy for OptionalU8TupleList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleList_2) { OptionalU8TupleList_2::destroy(&*this) }
}

impl rt::Destroy for OptionalVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalVariantList) { OptionalVariantList::destroy(&*this) }
}

impl rt::Destroy for OptionalStringTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleCopyableAny) { OptionalStringTupleCopyableAny::destroy(&*this) }
}

impl rt::Destroy for OptionalStringTupleString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleString) { OptionalStringTupleString::destroy(&*this) }
}

impl rt::Destroy for OptionalStringTupleI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringTupleI8) { OptionalStringTupleI8::destroy(&*this) }
}

impl rt::Destroy for OptionalCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyTupleTuple) { OptionalCopyableAnyTupleTuple::destroy(&*this) }
}

impl rt::Destroy for optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>) {
        optional::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::destroy(&*this)
    }
}

impl rt::Destroy for OptionalU8TupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8TupleTuple) { OptionalU8TupleTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalTupleVariantList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTupleVariantList_2) { OptionalTupleVariantList_2::destroy(&*this) }
}

impl rt::Destroy for OptionalI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32VectorTuple) { OptionalI32VectorTuple::destroy(&*this) }
}

impl rt::Destroy for OptionalCopyableAnyVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyableAnyVariant) { OptionalCopyableAnyVariant::destroy(&*this) }
}

impl rt::Destroy for optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
    ) {
        optional::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantI8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantI8U8) {
        OptionalElementOfImplCorpusTypeVariantI8U8::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantI8U16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantI8U16) {
        OptionalElementOfImplCorpusTypeVariantI8U16::destroy(&*this)
    }
}

impl rt::Destroy for OptionalElementOfImplCorpusTypeVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalElementOfImplCorpusTypeVariantVariant) {
        OptionalElementOfImplCorpusTypeVariantVariant::destroy(&*this)
    }
}

impl rt::Destroy for OptionalList {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalList) { OptionalList::destroy(&*this) }
}

impl rt::Destroy for OptionalRegexpDFAEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalRegexpDFAEdge) { OptionalRegexpDFAEdge::destroy(&*this) }
}

impl rt::Destroy for OptionalI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalI32Vector) { OptionalI32Vector::destroy(&*this) }
}

impl rt::Destroy for OptionalStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringVector) { OptionalStringVector::destroy_string(&*this) }
}

impl rt::Destroy for OptionalU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU8Vector) { OptionalU8Vector::destroy(&*this) }
}

impl rt::Destroy for OptionalU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalU16) { OptionalU16::destroy(&*this) }
}

impl rt::Destroy for optional<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>) {
        optional::<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>::destroy(&*this)
    }
}

impl rt::Destroy for optional<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>) {
        optional::<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>::destroy(&*this)
    }
}

impl rt::Destroy for optional<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>) {
        optional::<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>::destroy(&*this)
    }
}

impl rt::Destroy for optional<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>) {
        optional::<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>::destroy(&*this)
    }
}

impl rt::Destroy for optional<ZoneVector<Trivial>, OptionalMoveBaseTrivial> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<ZoneVector<Trivial>, OptionalMoveBaseTrivial>) {
        optional::<ZoneVector<Trivial>, OptionalMoveBaseTrivial>::destroy_2(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerBranchEliminationReducer>, OptionalMoveBaseAssemblerBranchEliminationReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerBranchEliminationReducer>,
            OptionalMoveBaseAssemblerBranchEliminationReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerBranchEliminationReducer>, OptionalMoveBaseAssemblerBranchEliminationReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
        OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
            OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
        OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
            OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
            OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
        OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
            OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
            OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
        OptionalMoveBaseAssemblerLateLoadEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
            OptionalMoveBaseAssemblerLateLoadEliminationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
        OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
            OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>,
    ) {
        optional::<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerMachineLoweringReducer>, OptionalMoveBaseAssemblerMachineLoweringReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerMachineLoweringReducer>,
            OptionalMoveBaseAssemblerMachineLoweringReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerMachineLoweringReducer>, OptionalMoveBaseAssemblerMachineLoweringReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerMachineOptimizationReducer>,
            OptionalMoveBaseAssemblerMachineOptimizationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerSelectLoweringReducer>, OptionalMoveBaseAssemblerSelectLoweringReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerSelectLoweringReducer>,
            OptionalMoveBaseAssemblerSelectLoweringReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerSelectLoweringReducer>, OptionalMoveBaseAssemblerSelectLoweringReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
        OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
            OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
            OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<CatchScopeImpl<AssemblerValueNumberingReducer>, OptionalMoveBaseAssemblerValueNumberingReducer>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerValueNumberingReducer>,
            OptionalMoveBaseAssemblerValueNumberingReducer,
        >,
    ) {
        optional::<CatchScopeImpl<AssemblerValueNumberingReducer>, OptionalMoveBaseAssemblerValueNumberingReducer>::destroy(&*this)
    }
}

impl rt::Destroy
    for optional<
        CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
        OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut optional<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
        >,
    ) {
        optional::<
            CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
            OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
        >::destroy(&*this)
    }
}

impl rt::Destroy for OptionalCodeSpaceWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCodeSpaceWriteScope) { OptionalCodeSpaceWriteScope::destroy(&*this) }
}
