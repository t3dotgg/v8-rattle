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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_copy_value, construct_with_file_and_failure_msg};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::{find_bit_iterator, find_wrap_iter_6};
use crate::lib::bit_reference::{eq, sub};
use crate::lib::iterator::{eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorU16Vector, VectorU8Vector, vector};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::algorithm::find_str_wrap_iter;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolElementOfImpl, DomainBaseU16ElementOfImpl, DomainBaseU8ElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    IntegralPrinter, StringPrinter, autodetect_type_printer, autodetect_type_printer_5,
};

impl ElementOfImpl<Value> {
    #[inline]
    pub unsafe fn new_copy_value(other: *const Self) -> Self {
        Self {
            base: <DomainBase<ElementOfImpl<Value>, Value, ElementOfImplCorpusType>>::new_copy_domain_base_2(
                other as *const DomainBase<ElementOfImpl<Value>, Value, ElementOfImplCorpusType>,
            ),
            values: vector::<Value, allocator<Value>>::new_copy_value(&raw const (*other).values),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        vector::<Value, allocator<Value>>::destroy_value(&raw mut (*this).values);
        <DomainBase<ElementOfImpl<Value>, Value, ElementOfImplCorpusType>>::destroy(
            this as *mut DomainBase<ElementOfImpl<Value>, Value, ElementOfImplCorpusType>,
        );
    }

    #[inline]
    pub unsafe fn get_value_value(ret: *mut Value, this: *const Self, value: ElementOfImplCorpusType) {
        construct_copy_value(ret, vector::<Value, allocator<Value>>::index(&raw const (*this).values, value));
    }
}

impl ElementOfImpl<bool, VectorBool> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseBoolElementOfImpl) =
            DomainBaseBoolElementOfImpl::new_copy_domain_base_2(other as *const DomainBaseBoolElementOfImpl);
        VectorBool::construct_copy(&raw mut (*this).values, &raw const (*other).values);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut VectorBool) {
        *(this as *mut DomainBaseBoolElementOfImpl) = DomainBaseBoolElementOfImpl::new();
        (*this).values = VectorBool::new_move(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!VectorBool::empty(&raw const (*this).values) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<37>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"ElementOf requires a non empty list.\0"),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> bool {
        VectorBool::index(&raw const (*this).values, value)
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: bool) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_bit_iterator::<VectorBool>(
            VectorBool::begin(&raw const (*this).values),
            VectorBool::end(&raw const (*this).values),
            v,
        );
        if eq::<VectorBool>(it, VectorBool::end(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(
                sub::<VectorBool>(it, VectorBool::begin(&raw const (*this).values)) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn new_copy_u8(other: *const Self) -> Self {
        Self {
            base: DomainBaseU8ElementOfImpl::new_copy_domain_base_2(other as *const DomainBaseU8ElementOfImpl),
            values: VectorU8Vector::new_copy_u8(&raw const (*other).values),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_value_u8(ret: *mut vector<u8, allocator<u8>>, this: *const Self, value: ElementOfImplCorpusType) {
        *ret = vector::<u8, allocator<u8>>::new_copy_vector(VectorU8Vector::index(&raw const (*this).values, value));
    }

    #[inline]
    pub unsafe fn get_printer_u8(this: *const Self) -> StringPrinter { autodetect_type_printer_5() }
}

impl ElementOfImpl<vector<u16, allocator<u16>>> {
    #[inline]
    pub unsafe fn new_copy_u16(other: *const Self) -> Self {
        Self {
            base: DomainBaseU16ElementOfImpl::new_copy_domain_base_2(other as *const DomainBaseU16ElementOfImpl),
            values: VectorU16Vector::new_copy_vector_vector(&raw const (*other).values),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_value_u16(
        ret: *mut vector<u16, allocator<u16>>,
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) {
        *ret = vector::<u16, allocator<u16>>::new_copy(VectorU16Vector::index(&raw const (*this).values, value));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImplGenericKind {
    pub base: DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType>,
    pub values: vector<u32, allocator<u32>>,
}

impl ElementOfImplGenericKind {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::new_copy_generic_kind(
                other as *const DomainBase<Self, GenericKind, ElementOfImplCorpusType>,
            ),
            values: vector::<u32, allocator<u32>>::new_copy(&raw const (*other).values),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::new_move_generic_kind(
                other as *mut DomainBase<Self, GenericKind, ElementOfImplCorpusType>,
            ),
            values: vector::<u32, allocator<u32>>::new_move(&raw mut (*other).values),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).values);
        <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::destroy_generic_kind(
            this as *mut DomainBase<Self, GenericKind, ElementOfImplCorpusType>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut vector<u32, allocator<u32>>) {
        *(this as *mut DomainBase<Self, GenericKind, ElementOfImplCorpusType>) =
            <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::new_generic_kind();
        (*this).values = vector::<u32, allocator<u32>>::new_move(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!vector::<u32, allocator<u32>>::empty(&raw const (*this).values) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<37>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"ElementOf requires a non empty list.\0"),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = <DomainBase<Self, GenericKind, ElementOfImplCorpusType>>::maybe_get_random_seed_generic_kind(
            this as *mut DomainBase<Self, GenericKind, ElementOfImplCorpusType>,
            prng,
        );
        if seed.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            vector::<u32, allocator<u32>>::size(&raw const (*this).values),
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector::<u32, allocator<u32>>::size(&raw const (*this).values) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            1,
            vector::<u32, allocator<u32>>::size(&raw const (*this).values),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector::<u32, allocator<u32>>::size(&raw const (*this).values) {
            index = index.wrapping_sub(vector::<u32, allocator<u32>>::size(&raw const (*this).values));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> GenericKind {
        *vector::<u32, allocator<u32>>::index(&raw const (*this).values, value)
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: GenericKind) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_wrap_iter_6::<GenericKind>(
            vector::<u32, allocator<u32>>::begin(&raw const (*this).values),
            vector::<u32, allocator<u32>>::end(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<GenericKind>(it, vector::<u32, allocator<u32>>::end(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<GenericKind>(
                it,
                vector::<u32, allocator<u32>>::begin(&raw const (*this).values),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { autodetect_type_printer() }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        IRObject::to_corpus_element_of_impl_corpus_type(obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::from_corpus::<ElementOfImplCorpusType>(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector::<u32, allocator<u32>>::size(&raw const (*this).values) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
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

impl ElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::new_copy_wasm_opcode_element_of_impl(
                other as *const DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>,
            ),
            values: vector::<u32, allocator<u32>>::new_copy(&raw const (*other).values),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::new_move_wasm_opcode(
                other as *mut DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>,
            ),
            values: vector::<u32, allocator<u32>>::new_move(&raw mut (*other).values),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).values);
        <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::destroy_wasm_opcode(
            this as *mut DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut vector<u32, allocator<u32>>) {
        *(this as *mut DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>) =
            <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::new_wasm_opcode();
        (*this).values = vector::<u32, allocator<u32>>::new_move(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!vector::<u32, allocator<u32>>::empty(&raw const (*this).values) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<37>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"ElementOf requires a non empty list.\0"),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            <DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>>::maybe_get_random_seed_wasm_opcode_element_of_impl(
                this as *mut DomainBase<Self, WasmOpcode, ElementOfImplCorpusType>,
                prng,
            );
        if seed.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            vector::<u32, allocator<u32>>::size(&raw const (*this).values),
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector::<u32, allocator<u32>>::size(&raw const (*this).values) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            1,
            vector::<u32, allocator<u32>>::size(&raw const (*this).values),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector::<u32, allocator<u32>>::size(&raw const (*this).values) {
            index = index.wrapping_sub(vector::<u32, allocator<u32>>::size(&raw const (*this).values));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> WasmOpcode {
        *vector::<u32, allocator<u32>>::index(&raw const (*this).values, value)
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: WasmOpcode) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_wrap_iter_6::<WasmOpcode>(
            vector::<u32, allocator<u32>>::begin(&raw const (*this).values),
            vector::<u32, allocator<u32>>::end(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<WasmOpcode>(it, vector::<u32, allocator<u32>>::end(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<WasmOpcode>(
                it,
                vector::<u32, allocator<u32>>::begin(&raw const (*this).values),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { autodetect_type_printer() }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<usize> {
        IRObject::to_corpus_element_of_impl_corpus_type(obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::from_corpus::<ElementOfImplCorpusType>(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector::<u32, allocator<u32>>::size(&raw const (*this).values) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Invalid ElementOf() value"),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl<i8> {
    #[inline]
    pub unsafe fn from_value_i8(this: *const Self, v: i8) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_str_wrap_iter(
            vector::<i8, allocator<i8>>::begin(&raw const (*this).values),
            vector::<i8, allocator<i8>>::end(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<i8>(it, vector::<i8, allocator<i8>>::end(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<i8>(
                it,
                vector::<i8, allocator<i8>>::begin(&raw const (*this).values),
            ) as ElementOfImplCorpusType)
        }
    }
}

impl rt::Destroy for ElementOfImpl<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Value>) { <ElementOfImpl<Value>>::destroy_value(this) }
}

impl rt::Destroy for ElementOfImpl<bool, VectorBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<bool, VectorBool>) { ElementOfImpl::<bool, VectorBool>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i8>) { <ElementOfImpl<i8>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i32>) { <ElementOfImpl<i32>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<vector<u8, allocator<u8>>>) {
        <ElementOfImpl<vector<u8, allocator<u8>>>>::destroy_2(this)
    }
}

impl rt::Destroy for ElementOfImpl<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<vector<u16, allocator<u16>>>) {
        <ElementOfImpl<vector<u16, allocator<u16>>>>::destroy_2(this)
    }
}

impl rt::Destroy for ElementOfImpl<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<u32>) { <ElementOfImpl<u32>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<DefaultExportKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<DefaultExportKind>) { <ElementOfImpl<DefaultExportKind>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<DriverActionKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<DriverActionKind>) { <ElementOfImpl<DriverActionKind>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<EdgeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<EdgeKind>) { <ElementOfImpl<EdgeKind>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<OpKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<OpKind>) { <ElementOfImpl<OpKind>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<SyntheticModuleKind>) {
        <ElementOfImpl<SyntheticModuleKind>>::destroy(this)
    }
}

impl rt::Destroy for ElementOfImpl<ThenSettleKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<ThenSettleKind>) { <ElementOfImpl<ThenSettleKind>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<WrapperKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<WrapperKind>) { <ElementOfImpl<WrapperKind>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<SharedFlag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<SharedFlag>) { <ElementOfImpl<SharedFlag>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<FuzzExtMulPairwiseTree>) {
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::destroy(this)
    }
}

impl rt::Destroy for ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImplGenericKind) { ElementOfImplGenericKind::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<Nullability> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Nullability>) { <ElementOfImpl<Nullability>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<ValueType>) { <ElementOfImpl<ValueType>>::destroy(this) }
}

impl rt::Destroy for ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImplWasmOpcode) { ElementOfImplWasmOpcode::destroy(this) }
}
