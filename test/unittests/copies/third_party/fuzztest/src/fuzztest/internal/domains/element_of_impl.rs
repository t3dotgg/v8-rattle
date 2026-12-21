// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_copy_value, construct_with_file_and_failure_msg};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::{find_bit_iterator, find_ptr_wrap_iter_4};
use crate::lib::bit_reference::{eq, sub};
use crate::lib::iterator::{eq_wrap_iter, sub_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{DomainBase, DomainBaseBoolElementOfImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    IntegralPrinter, StringPrinter, autodetect_type_printer, autodetect_type_printer_5,
};
use rt::{Place as _, Ptr, Text as _};

impl ElementOfImpl<Value> {
    #[inline]
    pub unsafe fn new_copy_value(other: Ptr<Self>) -> Self {
        Self {
            base: DomainBase::new_copy_domain_base(other.cast()),
            values: vector::new_copy_vector_4(other.values.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_value_value(&self, ret: Ptr<Value>, value: ElementOfImplCorpusType) {
        construct_copy_value(ret.raw(), self.values.index(value).raw());
    }
}

impl ElementOfImpl<bool, VectorBool> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseBoolElementOfImpl>().m() =
            DomainBaseBoolElementOfImpl::new_copy_domain_base(other.cast());
        self.values.construct_copy(other.values.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.values.destroy();
        DomainBaseBoolElementOfImpl::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, values: Ptr<VectorBool>) {
        *self.p().cast::<DomainBaseBoolElementOfImpl>().m() = DomainBaseBoolElementOfImpl::new();
        self.m().values = VectorBool::new_move(values);
        if !!self.values.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                47,
                c"!values_.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<37>(Ptr::new(rt::literal(b"ElementOf requires a non empty list.\0"))),
            );
        }
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, self.values.size())
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<ElementOfImplCorpusType>,
        mut prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if self.values.size() <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, index);
            *val.m() = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, self.values.size());
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= self.values.size() {
            index = index.wrapping_sub(self.values.size());
        }
        *val.m() = index;
    }

    #[inline]
    pub unsafe fn get_value(&self, value: ElementOfImplCorpusType) -> bool { self.values.index(value) }

    #[inline]
    pub unsafe fn from_value(&self, v: bool) -> optional_2<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_bit_iterator(self.values.begin(), self.values.end(), v);
        if eq(it, self.values.end()) {
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::from_value(sub(it, self.values.begin()) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < self.values.size() {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".p(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImplGenericKind {
    pub base: DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType>,
    pub values: vector<u32, allocator<u32>>,
}

rt::derives!(ElementOfImplGenericKind, base: DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType>);

impl ElementOfImplGenericKind {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::new_copy_generic_kind(other.cast()),
            values: vector::new_copy(other.values.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base: <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::new_move_generic_kind(other.cast()),
            values: vector::new_move(other.values.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.values.destroy();
        <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::destroy_generic_kind(self);
    }

    #[inline]
    pub unsafe fn construct(&self, values: Ptr<vector<u32, allocator<u32>>>) {
        *self.p().cast::<DomainBase<Self, GenericKind, ElementOfImplCorpusType>>().m() =
            <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::new_generic_kind();
        self.m().values = vector::new_move(values);
        if !!self.values.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                47,
                c"!values_.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<37>(Ptr::new(rt::literal(b"ElementOf requires a non empty list.\0"))),
            );
        }
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let seed = self.maybe_get_random_seed_generic_kind(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, self.values.size())
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<ElementOfImplCorpusType>,
        mut prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if self.values.size() <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, index);
            *val.m() = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, self.values.size());
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= self.values.size() {
            index = index.wrapping_sub(self.values.size());
        }
        *val.m() = index;
    }

    #[inline]
    pub unsafe fn get_value(&self, value: ElementOfImplCorpusType) -> GenericKind { *self.values.index(value) }

    #[inline]
    pub unsafe fn from_value(&self, v: GenericKind) -> optional_2<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_ptr_wrap_iter_4(self.values.begin(), self.values.end(), v);
        if eq_wrap_iter(it, self.values.end()) {
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::from_value(sub_wrap_iter(it, self.values.begin()) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { autodetect_type_printer() }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<usize> {
        obj.to_corpus_element_of_impl_corpus_type()
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: ElementOfImplCorpusType) {
        IRObject::from_corpus(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < self.values.size() {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".p(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImplWasmOpcode {
    pub base: DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>,
    pub values: vector<u32, allocator<u32>>,
}

rt::derives!(ElementOfImplWasmOpcode, base: DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>);

impl ElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::new_copy_wasm_opcode(other.cast()),
            values: vector::new_copy(other.values.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base: <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::new_move_wasm_opcode(other.cast()),
            values: vector::new_move(other.values.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.values.destroy();
        <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::destroy_wasm_opcode(self);
    }

    #[inline]
    pub unsafe fn construct(&self, values: Ptr<vector<u32, allocator<u32>>>) {
        *self.p().cast::<DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>().m() =
            <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::new_wasm_opcode();
        self.m().values = vector::new_move(values);
        if !!self.values.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                47,
                c"!values_.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<37>(Ptr::new(rt::literal(b"ElementOf requires a non empty list.\0"))),
            );
        }
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let seed = self.maybe_get_random_seed_wasm_opcode_element_of_impl(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, self.values.size())
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<ElementOfImplCorpusType>,
        mut prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if self.values.size() <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, index);
            *val.m() = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, self.values.size());
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= self.values.size() {
            index = index.wrapping_sub(self.values.size());
        }
        *val.m() = index;
    }

    #[inline]
    pub unsafe fn get_value(&self, value: ElementOfImplCorpusType) -> WasmOpcode { *self.values.index(value) }

    #[inline]
    pub unsafe fn from_value(&self, v: WasmOpcode) -> optional_2<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_ptr_wrap_iter_4(self.values.begin(), self.values.end(), v);
        if eq_wrap_iter(it, self.values.end()) {
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        } else {
            optional_2::from_value(sub_wrap_iter(it, self.values.begin()) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { autodetect_type_printer() }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<usize> {
        obj.to_corpus_element_of_impl_corpus_type()
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: ElementOfImplCorpusType) {
        IRObject::from_corpus(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < self.values.size() {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".p(),
            ),
        );
    }
}

impl ElementOfImpl<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn get_printer_u8(&self) -> StringPrinter { autodetect_type_printer_5() }
}

impl rt::Destroy for ElementOfImpl<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Value>) { <ElementOfImpl<Value>>::destroy_2(&*this) }
}

impl rt::Destroy for ElementOfImpl<bool, VectorBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<bool, VectorBool>) { ElementOfImpl::<bool, VectorBool>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i8>) { <ElementOfImpl<i8>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i32>) { <ElementOfImpl<i32>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<vector<u8, allocator<u8>>>) {
        <ElementOfImpl<vector<u8, allocator<u8>>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for ElementOfImpl<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<vector<u16, allocator<u16>>>) {
        <ElementOfImpl<vector<u16, allocator<u16>>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for ElementOfImpl<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<u32>) { <ElementOfImpl<u32>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<DefaultExportKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<DefaultExportKind>) {
        <ElementOfImpl<DefaultExportKind>>::destroy(&*this)
    }
}

impl rt::Destroy for ElementOfImpl<DriverActionKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<DriverActionKind>) { <ElementOfImpl<DriverActionKind>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<EdgeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<EdgeKind>) { <ElementOfImpl<EdgeKind>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<OpKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<OpKind>) { <ElementOfImpl<OpKind>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<SyntheticModuleKind>) {
        <ElementOfImpl<SyntheticModuleKind>>::destroy(&*this)
    }
}

impl rt::Destroy for ElementOfImpl<ThenSettleKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<ThenSettleKind>) { <ElementOfImpl<ThenSettleKind>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<WrapperKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<WrapperKind>) { <ElementOfImpl<WrapperKind>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<SharedFlag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<SharedFlag>) { <ElementOfImpl<SharedFlag>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<FuzzExtMulPairwiseTree>) {
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::destroy(&*this)
    }
}

impl rt::Destroy for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImplGenericKind) { ElementOfImplGenericKind::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<Nullability> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Nullability>) { <ElementOfImpl<Nullability>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImpl<ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<ValueType>) { <ElementOfImpl<ValueType>>::destroy(&*this) }
}

impl rt::Destroy for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImplWasmOpcode) { ElementOfImplWasmOpcode::destroy(&*this) }
}
