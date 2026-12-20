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

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_cd1c3;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_ElementOfImplCorpusType, vector__ConstructTransaction};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::opaque::SharedFlagTag;
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_SharedFlag;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::distributions::Uniform_usize_BitGenRef_ref;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::status::InvalidArgumentError;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, IntegralPrinter, UnknownPrinter, internal_AutodetectTypePrinter_658_46841,
    internal_AutodetectTypePrinter_658_c09b9, internal_AutodetectTypePrinter_658_d6e31,
};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;

pub type ElementOfImplCorpusType = usize;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl<T, U> {
    pub base: DomainBase<ElementOfImpl<T, U>, T, ElementOfImplCorpusType, vector_ElementOfImplCorpusType, U>,
    pub values_: U,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type ElementOfImpl_SharedFlag = ElementOfImpl<StrongAlias<SharedFlagTag, bool>, vector_SharedFlag>;

#[cfg(feature = "unittests")]
impl<T: Copy> ElementOfImpl<T, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            1,
            __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).values_),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).values_) {
            index = index.wrapping_sub(__Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn internal_GetValue_ElementOfImplCorpusType_const_b261d(
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) -> T {
        *__Cr_vector_a38e9::<T, allocator<T>>::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn internal_FromValue_T_const_a3af7(this: *const Self, v: *const T) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
    }

    #[inline]
    pub unsafe fn internal_FromValue_T_const_b36cf(this: *const Self, v: T) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<T>(
            __Cr_vector_a38e9::<T, allocator<T>>::begin_const(&raw const (*this).values_),
            __Cr_vector_a38e9::<T, allocator<T>>::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<T>(it, __Cr_vector_a38e9::<T, allocator<T>>::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<T>(
                it,
                __Cr_vector_a38e9::<T, allocator<T>>::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn internal_GetPrinter_const_deb33(this: *const Self) -> UnknownPrinter {
        internal_AutodetectTypePrinter_658_d6e31()
    }

    #[inline]
    pub unsafe fn internal_GetPrinter_const_717d1(this: *const Self) -> AutodetectAggregatePrinter {
        internal_AutodetectTypePrinter_658_c09b9()
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
        ret: *mut Status,
        this: *const Self,
        corpus_value: ElementOfImplCorpusType,
    ) {
        if corpus_value < __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    ElementOfImpl<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn internal_GetValue_ElementOfImplCorpusType_const_2afcb(
        ret: *mut __Cr_vector_a38e9<T, allocator<T>>,
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(ret, __Cr_vector_a38e9::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::op_index_const(&raw const (*this).values_, value));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementOfImpl<T, U> {
    #[inline]
    pub unsafe fn internal_GetPrinter_const_42c09(this: *const Self) -> IntegralPrinter {
        internal_AutodetectTypePrinter_658_46841()
    }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }
}
