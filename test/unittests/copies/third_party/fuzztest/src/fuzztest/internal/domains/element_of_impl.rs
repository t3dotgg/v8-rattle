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
use crate::lib::algorithm::{find_bit_iterator, find_ptr___wrap_iter_3};
use crate::lib::bit_reference::{eq, sub};
use crate::lib::iterator::{eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorI8Allocator, VectorU16Allocator, VectorU32Allocator, VectorValueAllocator, VectorWasmType};
use crate::src::copies::lib::algorithm::find_str___wrap_iter;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseGenericKindElementOfImpl, DomainBaseValueElementOfImpl, DomainBaseWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    IntegralPrinter, StringPrinter, autodetect_type_printer, autodetect_type_printer_4,
};

impl ElementOfImpl<Value> {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        VectorValueAllocator::destroy_value(&raw mut (*this).values);
        DomainBaseValueElementOfImpl::destroy(this as *mut DomainBaseValueElementOfImpl);
    }

    #[inline]
    pub unsafe fn get_value_value(ret: *mut Value, this: *const Self, value: ElementOfImplCorpusType) {
        construct_copy_value(ret, VectorValueAllocator::index_const(&raw const (*this).values, value));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImplGenericKind {
    pub base: DomainBaseGenericKindElementOfImpl,
    pub values: VectorU32Allocator,
}

impl ElementOfImplGenericKind {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: DomainBaseGenericKindElementOfImpl::new_move_generic_kind(
                p1 as *mut DomainBaseGenericKindElementOfImpl,
            ),
            values: VectorU32Allocator::new_move(&raw mut (*p1).values),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseGenericKindElementOfImpl::construct_copy_generic_kind(
            this as *mut DomainBaseGenericKindElementOfImpl,
            p1 as *const DomainBaseGenericKindElementOfImpl,
        );
        VectorU32Allocator::construct_copy(&raw mut (*this).values, &raw const (*p1).values);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU32Allocator::destroy(&raw mut (*this).values);
        DomainBaseGenericKindElementOfImpl::destroy_generic_kind(this as *mut DomainBaseGenericKindElementOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut VectorU32Allocator) {
        *(this as *mut DomainBaseGenericKindElementOfImpl) = DomainBaseGenericKindElementOfImpl::new_generic_kind();
        (*this).values = VectorU32Allocator::new_move(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!VectorU32Allocator::empty(&raw const (*this).values) {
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
        let mut seed = DomainBaseGenericKindElementOfImpl::maybe_get_random_seed_generic_kind(
            this as *mut DomainBaseGenericKindElementOfImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            VectorU32Allocator::size(&raw const (*this).values),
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
        if VectorU32Allocator::size(&raw const (*this).values) <= 1 {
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
            VectorU32Allocator::size(&raw const (*this).values),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= VectorU32Allocator::size(&raw const (*this).values) {
            index = index.wrapping_sub(VectorU32Allocator::size(&raw const (*this).values));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> GenericKind {
        *VectorU32Allocator::index_const(&raw const (*this).values, value)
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
        let it = find_ptr___wrap_iter_3::<GenericKind>(
            VectorU32Allocator::begin_const(&raw const (*this).values),
            VectorU32Allocator::end_const(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<GenericKind>(it, VectorU32Allocator::end_const(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<GenericKind>(
                it,
                VectorU32Allocator::begin_const(&raw const (*this).values),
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
        if corpus_value < VectorU32Allocator::size(&raw const (*this).values) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid ElementOf() value".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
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
    pub base: DomainBaseWasmOpcodeElementOfImpl,
    pub values: VectorU32Allocator,
}

impl ElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: DomainBaseWasmOpcodeElementOfImpl::new_move_wasm_opcode(p1 as *mut DomainBaseWasmOpcodeElementOfImpl),
            values: VectorU32Allocator::new_move(&raw mut (*p1).values),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseWasmOpcodeElementOfImpl::construct_copy_wasm_opcode(
            this as *mut DomainBaseWasmOpcodeElementOfImpl,
            p1 as *const DomainBaseWasmOpcodeElementOfImpl,
        );
        VectorU32Allocator::construct_copy(&raw mut (*this).values, &raw const (*p1).values);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU32Allocator::destroy(&raw mut (*this).values);
        DomainBaseWasmOpcodeElementOfImpl::destroy_wasm_opcode(this as *mut DomainBaseWasmOpcodeElementOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, values: *mut VectorU32Allocator) {
        *(this as *mut DomainBaseWasmOpcodeElementOfImpl) = DomainBaseWasmOpcodeElementOfImpl::new_wasm_opcode();
        (*this).values = VectorU32Allocator::new_move(values);
        {
            rt::temp!(t, LogMessageFatal);
            if !!VectorU32Allocator::empty(&raw const (*this).values) {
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
        let mut seed = DomainBaseWasmOpcodeElementOfImpl::maybe_get_random_seed_wasm_opcode_element_of_impl(
            this as *mut DomainBaseWasmOpcodeElementOfImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            0,
            VectorU32Allocator::size(&raw const (*this).values),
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
        if VectorU32Allocator::size(&raw const (*this).values) <= 1 {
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
            VectorU32Allocator::size(&raw const (*this).values),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= VectorU32Allocator::size(&raw const (*this).values) {
            index = index.wrapping_sub(VectorU32Allocator::size(&raw const (*this).values));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: ElementOfImplCorpusType) -> WasmOpcode {
        *VectorU32Allocator::index_const(&raw const (*this).values, value)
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
        let it = find_ptr___wrap_iter_3::<WasmOpcode>(
            VectorU32Allocator::begin_const(&raw const (*this).values),
            VectorU32Allocator::end_const(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<WasmOpcode>(it, VectorU32Allocator::end_const(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub_wrap_iter::<WasmOpcode>(
                it,
                VectorU32Allocator::begin_const(&raw const (*this).values),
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
        if corpus_value < VectorU32Allocator::size(&raw const (*this).values) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid ElementOf() value".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl<bool, VectorBoolAllocator> {
    #[inline]
    pub unsafe fn get_value_bool(this: *const Self, value: ElementOfImplCorpusType) -> bool {
        VectorBoolAllocator::index_const(&raw const (*this).values, value)
    }

    #[inline]
    pub unsafe fn from_value_bool(this: *const Self, v: bool) -> optional<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_bit_iterator::<VectorBoolAllocator>(
            VectorBoolAllocator::begin_const(&raw const (*this).values),
            VectorBoolAllocator::end_const(&raw const (*this).values),
            v,
        );
        if eq::<VectorBoolAllocator>(it, VectorBoolAllocator::end_const(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(sub::<VectorBoolAllocator>(
                it,
                VectorBoolAllocator::begin_const(&raw const (*this).values),
            ) as ElementOfImplCorpusType)
        }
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
        let it = find_str___wrap_iter(
            VectorI8Allocator::begin_const(&raw const (*this).values),
            VectorI8Allocator::end_const(&raw const (*this).values),
            v,
        );
        if eq_wrap_iter_wrap_iter::<i8>(it, VectorI8Allocator::end_const(&raw const (*this).values)) {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        } else {
            optional::<usize>::from_v(
                sub_wrap_iter::<i8>(it, VectorI8Allocator::begin_const(&raw const (*this).values))
                    as ElementOfImplCorpusType,
            )
        }
    }
}

impl ElementOfImpl<VectorWasmType> {
    #[inline]
    pub unsafe fn get_printer_u8(this: *const Self) -> StringPrinter { autodetect_type_printer_4() }
}

impl rt::Destroy for ElementOfImpl<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Value>) { <ElementOfImpl<Value>>::destroy_value(this) }
}

impl rt::Destroy for ElementOfImpl<bool, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<bool, VectorBoolAllocator>) {
        ElementOfImpl::<bool, VectorBoolAllocator>::destroy(this)
    }
}

impl rt::Destroy for ElementOfImpl<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i8>) { <ElementOfImpl<i8>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i32>) { <ElementOfImpl<i32>>::destroy(this) }
}

impl rt::Destroy for ElementOfImpl<VectorWasmType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<VectorWasmType>) { <ElementOfImpl<VectorWasmType>>::destroy_2(this) }
}

impl rt::Destroy for ElementOfImpl<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<VectorU16Allocator>) {
        <ElementOfImpl<VectorU16Allocator>>::destroy_2(this)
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

impl rt::Destroy for ElementOfImplSharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImplSharedFlag) { ElementOfImplSharedFlag::destroy(this) }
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
