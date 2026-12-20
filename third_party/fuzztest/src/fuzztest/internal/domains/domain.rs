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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain.h

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphSpec;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_514d_e514d, __Cr_unique_ptr_9782_d9782,
    __Cr_unique_ptr_a4bc_da4bc, make_unique_T_712, unique_ptr_01d6, unique_ptr_1713, unique_ptr_180b, unique_ptr_2046,
    unique_ptr_33cd, unique_ptr_40e9, unique_ptr_426e, unique_ptr_453f, unique_ptr_9035, unique_ptr_9cbd,
    unique_ptr_TypedDomainConcept_Flags, unique_ptr_TypedDomainConcept_Float32,
    unique_ptr_TypedDomainConcept_FuzzBinopOp, unique_ptr_TypedDomainConcept_Module,
    unique_ptr_TypedDomainConcept_Simd128, unique_ptr_TypedDomainConcept_Value,
    unique_ptr_TypedDomainConcept_tuple_i32, unique_ptr_TypedDomainConcept_tuple_string,
    unique_ptr_TypedDomainConcept_vector_u16, unique_ptr_TypedDomainConcept_vector_u8, unique_ptr_UntypedDomainConcept,
    unique_ptr_b094, unique_ptr_b572, unique_ptr_c4ab, unique_ptr_d506, unique_ptr_fed5,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_CopyableAny_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{__Cr_vector_Value_e452e, vector_FuzzBinopOp, vector_JsType, vector_Module, vector_u16};
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32,
    tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_set_i32_set_i32, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8,
    tuple_string_string, tuple_vector_i32_i32,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_07c6, make_unique_1b8e, make_unique_239f, make_unique_2493, make_unique_296a, make_unique_326d,
    make_unique_5304, make_unique_62ec, make_unique_650b, make_unique_6bf6, make_unique_6f2f, make_unique_70f3,
    make_unique_713b, make_unique_761f, make_unique_77e5, make_unique_8103, make_unique_91dd, make_unique_9dd6,
    make_unique_DomainModel_FilterImpl_Flags_0, make_unique_DomainModel_OwningDomain_Value_0, make_unique_a634,
    make_unique_adf7, make_unique_ba64, make_unique_bf48, make_unique_c62b, make_unique_c703, make_unique_c8e5,
    make_unique_d059, make_unique_d58b, make_unique_e26c, make_unique_e309, make_unique_eab5, make_unique_ed1d,
    make_unique_efa1, make_unique_efc8,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr_CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    DomainBuilder_IndirectDomain_Value, DomainBuilder_OwningDomain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_0700, AggregateOfImpl_0be6, AggregateOfImpl_0eec, AggregateOfImpl_501d,
    AggregateOfImpl_6a30, AggregateOfImpl_85b5, AggregateOfImpl_860a, AggregateOfImpl_Module_1_7774,
    AggregateOfImpl_a0e1, AggregateOfImpl_a415, AggregateOfImpl_aa58, AggregateOfImpl_c116, AggregateOfImpl_daa3,
    AggregateOfImpl_ef16, AggregateOfImpl_fd18, AggregateOfImpl_fdc7, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl_a678;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_04c2, DomainBase_052d, DomainBase_0ac7, DomainBase_0b2a, DomainBase_10e0, DomainBase_1879,
    DomainBase_2360, DomainBase_2799, DomainBase_2914, DomainBase_29c2, DomainBase_35d0, DomainBase_37e8,
    DomainBase_4325, DomainBase_4868, DomainBase_49a0, DomainBase_4eac, DomainBase_57a8, DomainBase_58c0,
    DomainBase_5c71, DomainBase_5e44, DomainBase_7be0, DomainBase_7ff8, DomainBase_8c57, DomainBase_8d27,
    DomainBase_FilterImpl_Flags_f0f9, DomainBase_adc5, DomainBase_af1a, DomainBase_b87e, DomainBase_bd3e,
    DomainBase_d061, DomainBase_d879, DomainBase_dc40, DomainBase_e16f, DomainBase_e3a6, DomainBase_e618,
    DomainBase_f3e1, domain_implementor_DomainBase_0147_00147,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, DomainModel_007d, DomainModel_114c, DomainModel_6ad8, DomainModel_898a,
    DomainModel_ElementOfImpl_Value, DomainModel_FilterImpl_Flags, DomainModel_b4be, DomainModel_f683,
    TypedDomainConcept, TypedDomainConcept_Flags, TypedDomainConcept_vtable, UntypedDomainConcept,
    UntypedDomainConcept_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl_Flags;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_1679, MapImpl_Lambda_8872, MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64,
    MapImpl_Lambda_ArbitraryImpl_string, ReversibleMapImpl_Lambda_Lambda_6b8c,
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2674, OneOfImpl_9a48, OneOfImpl_9f26, OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

/// Generic printer used by `Domain<T>` and `UntypedDomain` that delegates
/// printing to the actual printers through `UntypedDomainConcept`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericPrinter {
    pub domain: *const UntypedDomainConcept,
}

impl GenericPrinter {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        ((**((*this).domain as *const *const UntypedDomainConcept_vtable)).UntypedPrintCorpusValue)(
            (*this).domain,
            val,
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        val: *const CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    ) {
        ((**((*this).domain as *const *const UntypedDomainConcept_vtable)).UntypedPrintFormattedAggregateValue)(
            (*this).domain,
            val,
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

/// `Domain<T>` is the type-erased domain interface.
///
/// It can be constructed from any object derived from `DomainBase` that
/// implements the domain methods for the value type `T`. A Domain object is not
/// thread-safe. It's the domain object owner's responsibility to make sure the
/// domain object is not accessed concurrently by multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain<T> {
    /// The wrapped inner domain.
    pub inner_: __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl rt::Destroy for Domain<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Value>) {
        Domain::<Value>::dtor::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(this)
    }
}

impl<T: Copy> Domain<T> {
    #[inline]
    pub unsafe fn dtor<U: Copy, V: Copy>(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>::__Cr_dtor_bd187::<U, V>(&raw mut (*this).inner_);
    }

    #[inline]
    pub unsafe fn ctor<U: Copy, V: Copy>(this: *mut Self, other: *const Self)
    where
        __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>: rt::Destroy,
    {
        (*this).inner_ =
            __Cr_unique_ptr_3dab3::<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>::new_157();
        Self::op_assign::<U, V>(this, other);
    }

    #[inline]
    pub unsafe fn op_assign<U: Copy, V: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>: rt::Destroy,
    {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<T>;
        __Cr_unique_ptr_3dab3::<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>::__Cr_op_assign_T_b37cf::<U, V>(&raw mut (*this).inner_, &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_vtable<T, __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>, U, V>)).TypedClone)(this_1)).0);
        this
    }

    // The methods below are used by the FuzzTest framework and custom domain
    // implementations.

    /// `Init()` generates a random value of `corpus_type`.
    ///
    /// Used to create initial values for fuzzing.The generated value can often be
    /// a "special value" (e.g., 0, MAX_INT, NaN, infinity, empty vector, etc.).
    /// For basic, fixed-size data types (e.g., `optional<int>`), `Init()` might
    /// give any value. For variable-size data types (e.g., containers, linked
    /// lists, trees, etc.), `Init()` typically returns a smaller-sized value.
    /// Larger-sized values however can be created through calls to `Mutate()`.
    ///
    /// ENSURES: That `Init()` is non-deterministic, i.e., it doesn't always return
    /// the same value. This is because `Mutate()` often relies on `Init()` giving
    /// different values (e.g., when growing a `std::set<T>` and adding new `T`
    /// values).
    #[inline]
    pub unsafe fn fuzztest_Init_BitGenRef_aaa2f(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext<UntypedDomainConcept>);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext::<UntypedDomainConcept>::Passthrough::<Domain<T>>(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }

    /// Mutate() makes a relatively small modification on `val` of `corpus_type`.
    ///
    /// Used during coverage-guided fuzzing. When `only_shrink` is true,
    /// the mutated value is always "simpler" (e.g., smaller). This is used for
    /// input minimization ("shrinking").
    ///
    /// ENSURES: That the mutated value is not the same as the original.
    #[inline]
    pub unsafe fn fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }

    // The methods below are responsible for transforming between the above
    // described three types that domains deal with. Here's a quick overview:
    //
    //        +------ GetValue() <----+     +---- ParseCorpus() <---+
    //        |                       |     |                       |
    //        v                       |     v                       |
    //
    //   value_type                 corpus_type                  IRObject
    //
    //        |                       ^     |                       ^
    //        |                       |     |                       |
    //        +----> FromValue() -----+     +-> SerializeCorpus() --+

    /// Turns `corpus_value` into the user value.
    ///
    /// Used before passing the user value to the property function.
    #[inline]
    pub unsafe fn fuzztest_GetValue_CopyableAny_ref_const_9e2d5(
        ret: *mut T,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<T>;
        ((**(this_1
            as *const *const TypedDomainConcept_vtable<
                T,
                __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>,
                unsafe fn(*mut T, *mut TypedDomainConcept<T>, BitGenRef),
                unsafe fn(*mut T, *const TypedDomainConcept<T>, *const CopyableAny),
            >))
            .TypedGetValue)(ret, this_1, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_GetValue_CopyableAny_ref_const_ab205(
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) -> T {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<T>;
        ((**(this_1
            as *const *const TypedDomainConcept_vtable<
                T,
                __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>,
                unsafe fn(*mut TypedDomainConcept<T>, BitGenRef) -> T,
                unsafe fn(*const TypedDomainConcept<T>, *const CopyableAny) -> T,
            >))
            .TypedGetValue)(this_1, corpus_value)
    }

    /// Turns `user_value` back to a corpus value **without validation**.
    ///
    /// This is necessary to support `WithSeeds()` for a domain: `WithSeeds()`
    /// takes user values. In order to mutate the provided seeds, they need to be
    /// turned into corpus values first. Some domains might not support this
    /// method.
    ///
    /// Note that validation must be done with `ValidateCorpusValue()` after
    /// calling this function.
    #[inline]
    pub unsafe fn FromValue<U: Copy, V: Copy>(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const T,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<T>;
        ((**(this_1
            as *const *const TypedDomainConcept_vtable<
                T,
                __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>,
                U,
                V,
            >))
            .TypedFromValue)(ret, this_1, user_value);
    }

    /// Turns an `IRObject` value `obj` into corpus value **without validation**.
    ///
    /// Validation must be done with `ValidateCorpusValue()` after parsing.
    ///
    /// TODO(lszekeres): Return StatusOr<corpus_type>.
    #[inline]
    pub unsafe fn fuzztest_ParseCorpus_IRObject_ref_const_dac29(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }

    /// Turns `corpus_value` to an `IRObject`.
    #[inline]
    pub unsafe fn fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
        ret: *mut IRObject,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }

    /// Checks the validity of `corpus_value`, e.g., if it matches the domain's
    /// constraints.
    ///
    /// After creating a corpus value, either via `ParseCorpus()` or via
    /// `FromValue()`, this method should be used to determine if the corpus value
    /// is valid.
    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }

    /// Returns the printer to be used to print values.
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref() as *const UntypedDomainConcept }
    }

    /// Try to update the dynamic memory dictionary.
    /// If it propagates to a domain that's compatible with dynamic
    /// dictionary, it will try to match and save dictionary entries from
    /// dynamic data collected by SanCov.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn fuzztest_UpdateMemoryDictionary_CopyableAny_ref_TablesOfRecentCompares_ptr_eb261(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}

impl rt::Destroy for Domain<tuple_i32_i32_vector_u8_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_i32_i32_vector_u8_bool>) {
        Domain::<tuple_i32_i32_vector_u8_bool>::dtor::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_i32_i32_vector_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_i32_i32_vector_u8>) {
        Domain::<tuple_i32_i32_vector_u8>::dtor::<
            unsafe fn(*mut tuple_i32_i32_vector_u8, *mut TypedDomainConcept<tuple_i32_i32_vector_u8>, BitGenRef),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<__Cr_tuple_39ed7<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<__Cr_tuple_39ed7<i32>>) {
        Domain::<__Cr_tuple_39ed7<i32>>::dtor::<
            unsafe fn(*mut TypedDomainConcept<__Cr_tuple_39ed7<i32>>, BitGenRef) -> __Cr_tuple_39ed7<i32>,
            unsafe fn(*const TypedDomainConcept<__Cr_tuple_39ed7<i32>>, *const CopyableAny) -> __Cr_tuple_39ed7<i32>,
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_array_Simd128_4_a123> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_array_Simd128_4_a123>) {
        Domain::<tuple_array_Simd128_4_a123>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_array_Simd128_4_a123>, BitGenRef) -> tuple_array_Simd128_4_a123,
            unsafe fn(
                *const TypedDomainConcept<tuple_array_Simd128_4_a123>,
                *const CopyableAny,
            ) -> tuple_array_Simd128_4_a123,
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_set_i32_set_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_set_i32_set_i32>) {
        Domain::<tuple_set_i32_set_i32>::dtor::<
            unsafe fn(*mut tuple_set_i32_set_i32, *mut TypedDomainConcept<tuple_set_i32_set_i32>, BitGenRef),
            unsafe fn(*mut tuple_set_i32_set_i32, *const TypedDomainConcept<tuple_set_i32_set_i32>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_string_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_string_string>) {
        Domain::<tuple_string_string>::dtor::<
            unsafe fn(*mut tuple_string_string, *mut TypedDomainConcept<tuple_string_string>, BitGenRef),
            unsafe fn(*mut tuple_string_string, *const TypedDomainConcept<tuple_string_string>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_string_Flags_vector_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_string_Flags_vector_u8>) {
        Domain::<tuple_string_Flags_vector_u8>::dtor::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *const TypedDomainConcept<tuple_string_Flags_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_string_Flags_vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_string_Flags_vector_u16>) {
        Domain::<tuple_string_Flags_vector_u16>::dtor::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *const TypedDomainConcept<tuple_string_Flags_vector_u16>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<__Cr_tuple_39ed7<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<__Cr_tuple_39ed7<string>>) {
        Domain::<__Cr_tuple_39ed7<string>>::dtor::<
            unsafe fn(*mut __Cr_tuple_39ed7<string>, *mut TypedDomainConcept<__Cr_tuple_39ed7<string>>, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<string>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<string>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_vector_i32_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_vector_i32_i32>) {
        Domain::<tuple_vector_i32_i32>::dtor::<
            unsafe fn(*mut tuple_vector_i32_i32, *mut TypedDomainConcept<tuple_vector_i32_i32>, BitGenRef),
            unsafe fn(*mut tuple_vector_i32_i32, *const TypedDomainConcept<tuple_vector_i32_i32>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for Domain<__Cr_tuple_39ed7<vector_Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<__Cr_tuple_39ed7<vector_Module>>) {
        Domain::<__Cr_tuple_39ed7<vector_Module>>::dtor::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<__Cr_tuple_39ed7<ModuleGraphSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<__Cr_tuple_39ed7<ModuleGraphSpec>>) {
        Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::dtor::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_WasmOpcode_7741> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_WasmOpcode_7741>) {
        Domain::<tuple_WasmOpcode_7741>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_WasmOpcode_Float32_Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_WasmOpcode_Float32_Float32>) {
        Domain::<tuple_WasmOpcode_Float32_Float32>::dtor::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_WasmOpcode_Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_WasmOpcode_Float32>) {
        Domain::<tuple_WasmOpcode_Float32>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_WasmOpcode_ca5a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_WasmOpcode_ca5a>) {
        Domain::<tuple_WasmOpcode_ca5a>::dtor::<
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *mut TypedDomainConcept<tuple_WasmOpcode_ca5a>, BitGenRef),
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *const TypedDomainConcept<tuple_WasmOpcode_ca5a>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_WasmOpcode_913c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_WasmOpcode_913c>) {
        Domain::<tuple_WasmOpcode_913c>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_913c>, BitGenRef) -> tuple_WasmOpcode_913c,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_913c>, *const CopyableAny) -> tuple_WasmOpcode_913c,
        >(this)
    }
}

impl rt::Destroy for Domain<tuple_WasmOpcode_25df> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<tuple_WasmOpcode_25df>) {
        Domain::<tuple_WasmOpcode_25df>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_25df>, BitGenRef) -> tuple_WasmOpcode_25df,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_25df>, *const CopyableAny) -> tuple_WasmOpcode_25df,
        >(this)
    }
}

impl rt::Destroy for Domain<vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector_JsType>) {
        Domain::<vector_JsType>::dtor::<
            unsafe fn(*mut vector_JsType, *mut TypedDomainConcept<vector_JsType>, BitGenRef),
            unsafe fn(*mut vector_JsType, *const TypedDomainConcept<vector_JsType>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for Domain<vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector_u16>) {
        Domain::<vector_u16>::dtor::<
            unsafe fn(*mut vector_u16, *mut TypedDomainConcept<vector_u16>, BitGenRef),
            unsafe fn(*mut vector_u16, *const TypedDomainConcept<vector_u16>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for Domain<vector_FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<vector_FuzzBinopOp>) {
        Domain::<vector_FuzzBinopOp>::dtor::<
            unsafe fn(*mut vector_FuzzBinopOp, *mut TypedDomainConcept<vector_FuzzBinopOp>, BitGenRef),
            unsafe fn(*mut vector_FuzzBinopOp, *const TypedDomainConcept<vector_FuzzBinopOp>, *const CopyableAny),
        >(this)
    }
}

pub type Domain_Flags = Domain<Flags<i32, i32>>;

impl rt::Destroy for Domain_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_Flags) {
        Domain_Flags::dtor::<
            unsafe fn(*mut TypedDomainConcept_Flags, BitGenRef) -> Flags<i32, i32>,
            unsafe fn(*const TypedDomainConcept_Flags, *const CopyableAny) -> Flags<i32, i32>,
        >(this)
    }
}

impl rt::Destroy for Domain<Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Float32>) {
        Domain::<Float32>::dtor::<
            unsafe fn(*mut TypedDomainConcept<Float32>, BitGenRef) -> Float32,
            unsafe fn(*const TypedDomainConcept<Float32>, *const CopyableAny) -> Float32,
        >(this)
    }
}

impl rt::Destroy for Domain<Simd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Simd128>) {
        Domain::<Simd128>::dtor::<
            unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
        >(this)
    }
}

impl rt::Destroy for Domain<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FuzzBinopOp>) {
        Domain::<FuzzBinopOp>::dtor::<
            unsafe fn(*mut TypedDomainConcept<FuzzBinopOp>, BitGenRef) -> FuzzBinopOp,
            unsafe fn(*const TypedDomainConcept<FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp,
        >(this)
    }
}

impl rt::Destroy for Domain<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<FuzzExtMulPairwiseTree>) {
        Domain::<FuzzExtMulPairwiseTree>::dtor::<
            unsafe fn(*mut TypedDomainConcept<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree,
            unsafe fn(*const TypedDomainConcept<FuzzExtMulPairwiseTree>, *const CopyableAny) -> FuzzExtMulPairwiseTree,
        >(this)
    }
}

impl rt::Destroy for Domain<Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain<Module>) {
        Domain::<Module>::dtor::<
            unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef),
            unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny),
        >(this)
    }
}

impl Domain<Value> {
    #[inline]
    pub unsafe fn new_IndirectDomain_Value_CopyableAny(inner: *mut DomainBase_5c71) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<DomainBuilder_IndirectDomain_Value, Value>,
                >(
                    &mut rt::scoped(make_unique_T_712::<DomainModel<DomainBuilder_IndirectDomain_Value, Value>>(
                        DomainModel::<DomainBuilder_IndirectDomain_Value, Value>::new_IndirectDomain_Value_ref(
                            inner as *mut DomainBuilder_IndirectDomain_Value,
                        ),
                    ))
                    .0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_OwningDomain_Value_CopyableAny(inner: *mut DomainBase_57a8) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<DomainBuilder_OwningDomain_Value, Value>,
                >(
                    &mut rt::scoped(make_unique_DomainModel_OwningDomain_Value_0(
                        inner as *mut DomainBuilder_OwningDomain_Value,
                    ))
                    .0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_fe8e(inner: *mut DomainBase_d061) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<DomainModel_ElementOfImpl_Value>(
                    &mut rt::scoped(make_unique_T_712::<DomainModel_ElementOfImpl_Value>(
                        DomainModel_ElementOfImpl_Value::new(
                            inner as *mut ElementOfImpl<Value, __Cr_vector_Value_e452e>,
                        ),
                    ))
                    .0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_b506(inner: *mut DomainBase_2914) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<MapImpl_Lambda_ArbitraryImpl_bool, Value>,
                >(&mut rt::scoped(make_unique_ed1d(inner as *mut MapImpl_Lambda_ArbitraryImpl_bool)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_d6ff(inner: *mut DomainBase_0b2a) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<MapImpl_Lambda_ArbitraryImpl_f64, Value>,
                >(&mut rt::scoped(make_unique_296a(inner as *mut MapImpl_Lambda_ArbitraryImpl_f64)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_3e66(inner: *mut DomainBase_1879) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<MapImpl_Lambda_ArbitraryImpl_string, Value>,
                >(&mut rt::scoped(make_unique_a634(inner as *mut MapImpl_Lambda_ArbitraryImpl_string)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_ca83(inner: *mut DomainBase_5e44) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<OneOfImpl_Domain_Value_566e, Value>,
                >(&mut rt::scoped(make_unique_8103(inner as *mut OneOfImpl_Domain_Value_566e)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_b4bf(inner: *mut DomainBase_bd3e) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::__Cr_new_T_192_5224d::<
                    DomainModel<OneOfImpl_Domain_Value_48b3, Value>,
                >(&mut rt::scoped(make_unique_ba64(inner as *mut OneOfImpl_Domain_Value_48b3)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    /// Return the field counts of `corpus_value` if `corpus_value` is
    /// a `ProtobufDomainImpl::corpus_type`. Otherwise propagate it
    /// to inner domains and returns the sum of inner results. The corpus value is
    /// taken as mutable reference to allow memoization.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn fuzztest_CountNumberOfFields_CopyableAny_ref_d177a(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedCountNumberOfFields)(this_1, corpus_value)
    }

    /// Mutate the selected protobuf field using `selected_field_index`.
    /// Return value is the same as CountNumberOfFields.
    ///
    /// TODO(b/303324603): Using an extension mechanism, expose this method in
    /// the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn fuzztest_MutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__6126d(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutateSelectedField)(
            this_1,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl Domain<tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn new_b7cd(inner: *mut DomainBase_dc40) -> Self {
        Self {
            inner_: {
                __Cr_unique_ptr_a4bc_da4bc::__Cr_new_T_192_5224d::<
                    DomainModel<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>,
                >(&mut rt::scoped(make_unique_239f(inner as *mut AggregateOfImpl_a415)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8_bool_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = __Cr_unique_ptr_a4bc_da4bc::new_157();
        Self::op_assign_Domain_tuple_i32_i32_vector_u8_bool_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_i32_i32_vector_u8_bool_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>;
        __Cr_unique_ptr_a4bc_da4bc::__Cr_op_assign_T_b37cf::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>::internal_TypedClone_const_3ea2e(
                    this_1 as *const DomainModel<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>,
                ),
            )
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn FromValue_tuple_i32_i32_vector_u8_bool_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const tuple_i32_i32_vector_u8_bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>;
        DomainModel::<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>::TypedFromValue_tuple_i32_i32_vector_u8_bool_ref(ret, this_1 as *const DomainModel<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>, user_value);
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_0bce2(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_c66f8(ret, this_1 as *const DomainModel<AggregateOfImpl_a415, tuple_i32_i32_vector_u8_bool>, corpus_value);
    }
}

impl Domain<tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn new_ffe3(inner: *mut DomainBase_2360) -> Self {
        Self {
            inner_: {
                unique_ptr_c4ab::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_daa3, tuple_i32_i32_vector_u8>>(
                    &mut rt::scoped(make_unique_c8e5(inner as *mut AggregateOfImpl_daa3)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_c4ab::new_157();
        Self::op_assign_Domain_tuple_i32_i32_vector_u8_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_i32_i32_vector_u8_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_i32_i32_vector_u8>;
        unique_ptr_c4ab::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut tuple_i32_i32_vector_u8, *mut TypedDomainConcept<tuple_i32_i32_vector_u8>, BitGenRef),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8>,
                *const CopyableAny,
            ),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_daa3, tuple_i32_i32_vector_u8>::internal_TypedClone_const_9a64b(
                    this_1 as *const DomainModel<AggregateOfImpl_daa3, tuple_i32_i32_vector_u8>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<__Cr_tuple_39ed7<i32>> {
    #[inline]
    pub unsafe fn new_29c5(inner: *mut DomainBase_7ff8) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_tuple_i32::__Cr_new_T_192_5224d::<DomainModel_f683>(
                    &mut rt::scoped(make_unique_07c6(inner as *mut AggregateOfImpl_tuple_i32_0_InRangeImpl_i32)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_tuple_i32::new_157();
        Self::op_assign_Domain_tuple_i32_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_i32_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<__Cr_tuple_39ed7<i32>>;
        unique_ptr_TypedDomainConcept_tuple_i32::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<__Cr_tuple_39ed7<i32>>, BitGenRef) -> __Cr_tuple_39ed7<i32>,
            unsafe fn(*const TypedDomainConcept<__Cr_tuple_39ed7<i32>>, *const CopyableAny) -> __Cr_tuple_39ed7<i32>,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_f683::internal_TypedClone_const_5c779(this_1 as *const DomainModel_f683)).0,
        );
        this
    }
}

impl Domain<tuple_array_Simd128_4_a123> {
    #[inline]
    pub unsafe fn new_2671(inner: *mut DomainBase_29c2) -> Self {
        Self {
            inner_: {
                unique_ptr_01d6::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_0eec, tuple_array_Simd128_4_a123>>(
                    &mut rt::scoped(make_unique_761f(inner as *mut AggregateOfImpl_0eec)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_7d8e_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_01d6::new_157();
        Self::op_assign_Domain_7d8e_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_7d8e_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_array_Simd128_4_a123>;
        unique_ptr_01d6::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<tuple_array_Simd128_4_a123>, BitGenRef) -> tuple_array_Simd128_4_a123,
            unsafe fn(
                *const TypedDomainConcept<tuple_array_Simd128_4_a123>,
                *const CopyableAny,
            ) -> tuple_array_Simd128_4_a123,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_0eec, tuple_array_Simd128_4_a123>::internal_TypedClone_const_a2822(
                    this_1 as *const DomainModel<AggregateOfImpl_0eec, tuple_array_Simd128_4_a123>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<tuple_set_i32_set_i32> {
    #[inline]
    pub unsafe fn new_cd39(inner: *mut DomainBase_04c2) -> Self {
        Self {
            inner_: {
                unique_ptr_b572::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_0700, tuple_set_i32_set_i32>>(
                    &mut rt::scoped(make_unique_713b(inner as *mut AggregateOfImpl_0700)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_set_i32_set_i32_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_b572::new_157();
        Self::op_assign_Domain_tuple_set_i32_set_i32_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_set_i32_set_i32_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_set_i32_set_i32>;
        unique_ptr_b572::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut tuple_set_i32_set_i32, *mut TypedDomainConcept<tuple_set_i32_set_i32>, BitGenRef),
            unsafe fn(*mut tuple_set_i32_set_i32, *const TypedDomainConcept<tuple_set_i32_set_i32>, *const CopyableAny),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_0700, tuple_set_i32_set_i32>::internal_TypedClone_const_0e71e(
                    this_1 as *const DomainModel<AggregateOfImpl_0700, tuple_set_i32_set_i32>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<tuple_string_string> {
    #[inline]
    pub unsafe fn new_e596(inner: *mut DomainBase_49a0) -> Self {
        Self {
            inner_: {
                unique_ptr_1713::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_ef16, tuple_string_string>>(
                    &mut rt::scoped(make_unique_77e5(inner as *mut AggregateOfImpl_ef16)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_string_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_1713::new_157();
        Self::op_assign_Domain_tuple_string_string_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_string_string_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_string_string>;
        unique_ptr_1713::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut tuple_string_string, *mut TypedDomainConcept<tuple_string_string>, BitGenRef),
            unsafe fn(*mut tuple_string_string, *const TypedDomainConcept<tuple_string_string>, *const CopyableAny),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel::<AggregateOfImpl_ef16, tuple_string_string>::internal_TypedClone_const_7e13b(
                this_1 as *const DomainModel<AggregateOfImpl_ef16, tuple_string_string>,
            ))
            .0,
        );
        this
    }
}

impl Domain<tuple_string_Flags_vector_u8> {
    #[inline]
    pub unsafe fn new_56a7(inner: *mut DomainBase_e618) -> Self {
        Self {
            inner_: {
                __Cr_unique_ptr_514d_e514d::__Cr_new_T_192_5224d::<
                    DomainModel<AggregateOfImpl_fd18, tuple_string_Flags_vector_u8>,
                >(&mut rt::scoped(make_unique_9dd6(inner as *mut AggregateOfImpl_fd18)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u8_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = __Cr_unique_ptr_514d_e514d::new_157();
        Self::op_assign_Domain_tuple_string_Flags_vector_u8_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_string_Flags_vector_u8_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_string_Flags_vector_u8>;
        __Cr_unique_ptr_514d_e514d::__Cr_op_assign_T_b37cf::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *const TypedDomainConcept<tuple_string_Flags_vector_u8>,
                *const CopyableAny,
            ),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_fd18, tuple_string_Flags_vector_u8>::internal_TypedClone_const_114c3(
                    this_1 as *const DomainModel<AggregateOfImpl_fd18, tuple_string_Flags_vector_u8>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<tuple_string_Flags_vector_u16> {
    #[inline]
    pub unsafe fn new_42dc(inner: *mut DomainBase_2799) -> Self {
        Self {
            inner_: {
                unique_ptr_426e::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_6a30, tuple_string_Flags_vector_u16>>(
                    &mut rt::scoped(make_unique_326d(inner as *mut AggregateOfImpl_6a30)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u16_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_426e::new_157();
        Self::op_assign_Domain_tuple_string_Flags_vector_u16_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_string_Flags_vector_u16_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_string_Flags_vector_u16>;
        unique_ptr_426e::__Cr_op_assign_T_b37cf::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *const TypedDomainConcept<tuple_string_Flags_vector_u16>,
                *const CopyableAny,
            ),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_6a30, tuple_string_Flags_vector_u16>::internal_TypedClone_const_d594b(
                    this_1 as *const DomainModel<AggregateOfImpl_6a30, tuple_string_Flags_vector_u16>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<__Cr_tuple_39ed7<string>> {
    #[inline]
    pub unsafe fn new_a3ca(inner: *mut DomainBase_7be0) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_tuple_string::__Cr_new_T_192_5224d::<DomainModel_b4be>(
                    &mut rt::scoped(make_unique_d059(inner as *mut AggregateOfImpl_tuple_string_0_cf4a)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_095a(inner: *mut DomainBase_0ac7) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_tuple_string::__Cr_new_T_192_5224d::<DomainModel_898a>(
                    &mut rt::scoped(make_unique_e309(inner as *mut AggregateOfImpl_tuple_string_0_4be0)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain<tuple_vector_i32_i32> {
    #[inline]
    pub unsafe fn new_ffb7(inner: *mut DomainBase_052d) -> Self {
        Self {
            inner_: {
                unique_ptr_2046::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_85b5, tuple_vector_i32_i32>>(
                    &mut rt::scoped(make_unique_70f3(inner as *mut AggregateOfImpl_85b5)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_i32_i32_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_2046::new_157();
        Self::op_assign_Domain_tuple_vector_i32_i32_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_vector_i32_i32_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_vector_i32_i32>;
        unique_ptr_2046::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut tuple_vector_i32_i32, *mut TypedDomainConcept<tuple_vector_i32_i32>, BitGenRef),
            unsafe fn(*mut tuple_vector_i32_i32, *const TypedDomainConcept<tuple_vector_i32_i32>, *const CopyableAny),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_85b5, tuple_vector_i32_i32>::internal_TypedClone_const_05f56(
                    this_1 as *const DomainModel<AggregateOfImpl_85b5, tuple_vector_i32_i32>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<__Cr_tuple_39ed7<vector_Module>> {
    #[inline]
    pub unsafe fn new_e3bf(inner: *mut DomainBase_58c0) -> Self {
        Self {
            inner_: {
                unique_ptr_33cd::__Cr_new_T_192_5224d::<DomainModel_6ad8>(
                    &mut rt::scoped(make_unique_c703(inner as *mut AggregateOfImpl_0512)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_Module_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_33cd::new_157();
        Self::op_assign_Domain_tuple_vector_Module_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_vector_Module_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>;
        unique_ptr_33cd::__Cr_op_assign_T_b37cf::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                *const CopyableAny,
            ),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_6ad8::internal_TypedClone_const_304a3(this_1 as *const DomainModel_6ad8)).0,
        );
        this
    }
}

impl Domain<__Cr_tuple_39ed7<ModuleGraphSpec>> {
    #[inline]
    pub unsafe fn new_b4b2(inner: *mut DomainBase_adc5) -> Self {
        Self {
            inner_: {
                unique_ptr_453f::__Cr_new_T_192_5224d::<DomainModel_007d>(
                    &mut rt::scoped(make_unique_650b(inner as *mut AggregateOfImpl_c116)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_ModuleGraphSpec_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_453f::new_157();
        Self::op_assign_Domain_tuple_ModuleGraphSpec_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_ModuleGraphSpec_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>;
        unique_ptr_453f::__Cr_op_assign_T_b37cf::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_007d::internal_TypedClone_const_92023(this_1 as *const DomainModel_007d)).0,
        );
        this
    }
}

impl Domain<tuple_WasmOpcode_7741> {
    #[inline]
    pub unsafe fn new_d2a5(inner: *mut DomainBase_f3e1) -> Self {
        Self {
            inner_: {
                unique_ptr_40e9::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>>(
                    &mut rt::scoped(make_unique_bf48(inner as *mut AggregateOfImpl_a0e1)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_e303_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_40e9::new_157();
        Self::op_assign_Domain_e303_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_e303_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_7741>;
        unique_ptr_40e9::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>::internal_TypedClone_const_44f17(
                    this_1 as *const DomainModel<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>,
                ),
            )
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn FromValue_tuple_WasmOpcode_7741_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_7741,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_7741>;
        DomainModel::<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>::TypedFromValue_tuple_WasmOpcode_7741_ref(
            ret,
            this_1 as *const DomainModel<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_474c2(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_6806e(ret, this_1 as *const DomainModel<AggregateOfImpl_a0e1, tuple_WasmOpcode_7741>, corpus_value);
    }
}

impl Domain<tuple_WasmOpcode_Float32_Float32> {
    #[inline]
    pub unsafe fn new_b791(inner: *mut DomainBase_4868) -> Self {
        Self {
            inner_: {
                unique_ptr_9cbd::__Cr_new_T_192_5224d::<
                    DomainModel<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>,
                >(&mut rt::scoped(make_unique_c62b(inner as *mut AggregateOfImpl_fdc7)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32_Float32_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_9cbd::new_157();
        Self::op_assign_Domain_tuple_WasmOpcode_Float32_Float32_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_WasmOpcode_Float32_Float32_ref(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>;
        unique_ptr_9cbd::__Cr_op_assign_T_b37cf::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>::internal_TypedClone_const_33b45(
                    this_1 as *const DomainModel<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>,
                ),
            )
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn FromValue_tuple_WasmOpcode_Float32_Float32_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_Float32_Float32,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>;
        DomainModel::<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>::TypedFromValue_tuple_WasmOpcode_Float32_Float32_ref(ret, this_1 as *const DomainModel<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>, user_value);
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_f186c(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_9cf54(ret, this_1 as *const DomainModel<AggregateOfImpl_fdc7, tuple_WasmOpcode_Float32_Float32>, corpus_value);
    }
}

impl Domain<tuple_WasmOpcode_Float32> {
    #[inline]
    pub unsafe fn new_bf92(inner: *mut DomainBase_10e0) -> Self {
        Self {
            inner_: {
                __Cr_unique_ptr_9782_d9782::__Cr_new_T_192_5224d::<
                    DomainModel<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>,
                >(&mut rt::scoped(make_unique_eab5(inner as *mut AggregateOfImpl_501d)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = __Cr_unique_ptr_9782_d9782::new_157();
        Self::op_assign_Domain_tuple_WasmOpcode_Float32_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_tuple_WasmOpcode_Float32_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_Float32>;
        __Cr_unique_ptr_9782_d9782::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>::internal_TypedClone_const_0e44e(
                    this_1 as *const DomainModel<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>,
                ),
            )
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn FromValue_tuple_WasmOpcode_Float32_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_Float32,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_Float32>;
        DomainModel::<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>::TypedFromValue_tuple_WasmOpcode_Float32_ref(
            ret,
            this_1 as *const DomainModel<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_fe689(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_097f0(ret, this_1 as *const DomainModel<AggregateOfImpl_501d, tuple_WasmOpcode_Float32>, corpus_value);
    }
}

impl Domain<tuple_WasmOpcode_ca5a> {
    #[inline]
    pub unsafe fn new_bff4(inner: *mut DomainBase_af1a) -> Self {
        Self {
            inner_: {
                unique_ptr_9035::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_860a, tuple_WasmOpcode_ca5a>>(
                    &mut rt::scoped(make_unique_6f2f(inner as *mut AggregateOfImpl_860a)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_5b9d_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_9035::new_157();
        Self::op_assign_Domain_5b9d_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_5b9d_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_ca5a>;
        unique_ptr_9035::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *mut TypedDomainConcept<tuple_WasmOpcode_ca5a>, BitGenRef),
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *const TypedDomainConcept<tuple_WasmOpcode_ca5a>, *const CopyableAny),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_860a, tuple_WasmOpcode_ca5a>::internal_TypedClone_const_e5f49(
                    this_1 as *const DomainModel<AggregateOfImpl_860a, tuple_WasmOpcode_ca5a>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<tuple_WasmOpcode_913c> {
    #[inline]
    pub unsafe fn new_f1f8(inner: *mut DomainBase_b87e) -> Self {
        Self {
            inner_: {
                unique_ptr_fed5::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_aa58, tuple_WasmOpcode_913c>>(
                    &mut rt::scoped(make_unique_e26c(inner as *mut AggregateOfImpl_aa58)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_e5c6_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_fed5::new_157();
        Self::op_assign_Domain_e5c6_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_e5c6_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_913c>;
        unique_ptr_fed5::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_913c>, BitGenRef) -> tuple_WasmOpcode_913c,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_913c>, *const CopyableAny) -> tuple_WasmOpcode_913c,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_aa58, tuple_WasmOpcode_913c>::internal_TypedClone_const_a0211(
                    this_1 as *const DomainModel<AggregateOfImpl_aa58, tuple_WasmOpcode_913c>,
                ),
            )
            .0,
        );
        this
    }
}

impl Domain<tuple_WasmOpcode_25df> {
    #[inline]
    pub unsafe fn new_25a6(inner: *mut DomainBase_d879) -> Self {
        Self {
            inner_: {
                unique_ptr_d506::__Cr_new_T_192_5224d::<DomainModel<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>>(
                    &mut rt::scoped(make_unique_1b8e(inner as *mut AggregateOfImpl_0be6)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_38bd_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_d506::new_157();
        Self::op_assign_Domain_38bd_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_38bd_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_25df>;
        unique_ptr_d506::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_25df>, BitGenRef) -> tuple_WasmOpcode_25df,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_25df>, *const CopyableAny) -> tuple_WasmOpcode_25df,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>::internal_TypedClone_const_e9847(
                    this_1 as *const DomainModel<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>,
                ),
            )
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn FromValue_tuple_WasmOpcode_25df_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_25df,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<tuple_WasmOpcode_25df>;
        DomainModel::<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>::TypedFromValue_tuple_WasmOpcode_25df_ref(
            ret,
            this_1 as *const DomainModel<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e1739(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_91a66(ret, this_1 as *const DomainModel<AggregateOfImpl_0be6, tuple_WasmOpcode_25df>, corpus_value);
    }
}

impl Domain<vector_JsType> {
    #[inline]
    pub unsafe fn new_9040(inner: *mut DomainBase_35d0) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_vector_u8::__Cr_new_T_192_5224d::<
                    DomainModel<OneOfImpl_9a48, vector_JsType>,
                >(&mut rt::scoped(make_unique_efc8(inner as *mut OneOfImpl_9a48)).0)
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain<vector_u16> {
    #[inline]
    pub unsafe fn new_3461(inner: *mut DomainBase_e16f) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_vector_u16::__Cr_new_T_192_5224d::<DomainModel<OneOfImpl_2674, vector_u16>>(
                    &mut rt::scoped(make_unique_d58b(inner as *mut OneOfImpl_2674)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain<vector_FuzzBinopOp> {
    #[inline]
    pub unsafe fn new_6f0a(inner: *mut domain_implementor_DomainBase_0147_00147) -> Self {
        Self {
            inner_: {
                unique_ptr_b094::__Cr_new_T_192_5224d::<DomainModel<SequenceContainerOfImpl_a678, vector_FuzzBinopOp>>(
                    &mut rt::scoped(make_unique_6bf6(inner as *mut SequenceContainerOfImpl_a678)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn new_FilterImpl_Flags_CopyableAny(inner: *mut DomainBase_FilterImpl_Flags_f0f9) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Flags::__Cr_new_T_192_5224d::<DomainModel_FilterImpl_Flags>(
                    &mut rt::scoped(make_unique_DomainModel_FilterImpl_Flags_0(inner as *mut FilterImpl_Flags)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_5caa(inner: *mut DomainBase_8c57) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Flags::__Cr_new_T_192_5224d::<DomainModel_114c>(
                    &mut rt::scoped(make_unique_62ec(inner as *mut MapImpl_Lambda_1679)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain<Float32> {
    #[inline]
    pub unsafe fn new_5867(inner: *mut DomainBase_4eac) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Float32::__Cr_new_T_192_5224d::<
                    DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>,
                >(
                    &mut rt::scoped(make_unique_5304(inner as *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32))
                        .0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_Float32_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Float32::new_157();
        Self::op_assign_Domain_Float32_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_Float32_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<Float32>;
        unique_ptr_TypedDomainConcept_Float32::__Cr_op_assign_T_b37cf::<unsafe fn(*mut TypedDomainConcept<Float32>, BitGenRef) -> Float32, unsafe fn(*const TypedDomainConcept<Float32>, *const CopyableAny) -> Float32>(&raw mut (*this).inner_, &mut rt::scoped(DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_TypedClone_const_29bcd(this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>)).0);
        this
    }

    #[inline]
    pub unsafe fn fuzztest_Init_BitGenRef_0252b(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedInit_BitGenRef_211cb(
            ret,
            this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>,
            prng,
        );
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_Domain_Float32(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Float32>>,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext<UntypedDomainConcept>);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedInitWithTraversalCtx_BitGenRef_InitTraversalContext_UntypedDomainCon_c17e9(ret, this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, prng, {
                InitTraversalContext::<UntypedDomainConcept>::Passthrough::<Domain<Float32>>(t_2.p(), ctx);
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__e8947(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedMutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__ef6c3(this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn fuzztest_GetValue_CopyableAny_ref_const_30046(
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) -> Float32 {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<Float32>;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_TypedGetValue_CopyableAny_ref_const_c841e(this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, corpus_value)
    }

    #[inline]
    pub unsafe fn FromValue_Float32_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const Float32,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<Float32>;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::TypedFromValue_Float32_ref(
            ret,
            this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ParseCorpus_IRObject_ref_const_00a25(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedParseCorpus_IRObject_ref_const_0f8e8(ret, this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, obj);
    }

    #[inline]
    pub unsafe fn fuzztest_SerializeCorpus_CopyableAny_ref_const_428e3(
        ret: *mut IRObject,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedSerializeCorpus_CopyableAny_ref_const_1578f(ret, this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_4570d(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_4e3f7(ret, this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_UpdateMemoryDictionary_CopyableAny_ref_TablesOfRecentCompares_ptr_44c96(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>::internal_UntypedUpdateMemoryDictionary_CopyableAny_ref_TablesOfRecentCompares_ptr_99506(this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, Float32>, corpus_value, cmp_tables);
    }
}

impl Domain<Simd128> {
    #[inline]
    pub unsafe fn new_5181(inner: *mut DomainBase_4325) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Simd128::__Cr_new_T_192_5224d::<
                    DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>,
                >(
                    &mut rt::scoped(make_unique_2493(inner as *mut ReversibleMapImpl_Lambda_Lambda_6b8c)).0
                )
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_Simd128_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Simd128::new_157();
        Self::op_assign_Domain_Simd128_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_Simd128_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<Simd128>;
        unique_ptr_TypedDomainConcept_Simd128::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
            unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_TypedClone_const_4e689(
                    this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>,
                ),
            )
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn fuzztest_Init_BitGenRef_99e6c(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedInit_BitGenRef_3d78e(
            ret,
            this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>,
            prng,
        );
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_Domain_Simd128(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Simd128>>,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext<UntypedDomainConcept>);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedInitWithTraversalCtx_BitGenRef_InitTraversalContext_UntypedDomainCon_9e8b2(ret, this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>, prng, {
                InitTraversalContext::<UntypedDomainConcept>::Passthrough::<Domain<Simd128>>(t_2.p(), ctx);
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__a4d3a(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedMutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__ce94c(this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn fuzztest_GetValue_CopyableAny_ref_const_07f53(
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) -> Simd128 {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<Simd128>;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_TypedGetValue_CopyableAny_ref_const_7ed98(
            this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>,
            corpus_value,
        )
    }

    #[inline]
    pub unsafe fn FromValue_Simd128_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const Simd128,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<Simd128>;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::TypedFromValue_Simd128_ref(
            ret,
            this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedParseCorpus_IRObject_ref_const_31f08(ret, this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>, obj);
    }

    #[inline]
    pub unsafe fn fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
        ret: *mut IRObject,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedSerializeCorpus_CopyableAny_ref_const_a5e2d(ret, this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_478c7(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_0b6ef(ret, this_1 as *const DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_UpdateMemoryDictionary_CopyableAny_ref_TablesOfRecentCompares_ptr_e9de1(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>::internal_UntypedUpdateMemoryDictionary_CopyableAny_ref_TablesOfRecentCompares_ptr_ab124(this_1 as *mut DomainModel<ReversibleMapImpl_Lambda_Lambda_6b8c, Simd128>, corpus_value, cmp_tables);
    }
}

impl Domain<FuzzBinopOp> {
    #[inline]
    pub unsafe fn new_bcce(inner: *mut DomainBase_8d27) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_FuzzBinopOp::__Cr_new_T_192_5224d::<
                    DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
                >(&mut rt::scoped(make_unique_adf7(inner as *mut MapImpl_Lambda_8872)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_FuzzBinopOp_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_FuzzBinopOp::new_157();
        Self::op_assign_Domain_FuzzBinopOp_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_FuzzBinopOp_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<FuzzBinopOp>;
        unique_ptr_TypedDomainConcept_FuzzBinopOp::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut TypedDomainConcept<FuzzBinopOp>, BitGenRef) -> FuzzBinopOp,
            unsafe fn(*const TypedDomainConcept<FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp,
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_TypedClone_const_49be1(
                this_1 as *const DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            ))
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn fuzztest_Init_BitGenRef_2f384(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedInit_BitGenRef_83df1(
            ret,
            this_1 as *mut DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            prng,
        );
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_Domain_FuzzBinopOp(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<FuzzBinopOp>>,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext<UntypedDomainConcept>);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedInitWithTraversalCtx_BitGenRef_InitTraversalContext_UntypedDomainCon_25f5b(ret, this_1 as *mut DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>, prng, {
                InitTraversalContext::<UntypedDomainConcept>::Passthrough::<Domain<FuzzBinopOp>>(t_2.p(), ctx);
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__68c0c(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedMutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__eab15(this_1 as *mut DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn fuzztest_GetValue_CopyableAny_ref_const_dd044(
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) -> FuzzBinopOp {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<FuzzBinopOp>;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_TypedGetValue_CopyableAny_ref_const_dde21(
            this_1 as *const DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            corpus_value,
        )
    }

    #[inline]
    pub unsafe fn FromValue_FuzzBinopOp_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const FuzzBinopOp,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<FuzzBinopOp>;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::TypedFromValue_FuzzBinopOp_ref(
            ret,
            this_1 as *const DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ParseCorpus_IRObject_ref_const_c05fd(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedParseCorpus_IRObject_ref_const_65345(
            ret,
            this_1 as *const DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            obj,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_SerializeCorpus_CopyableAny_ref_const_3fdee(
        ret: *mut IRObject,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedSerializeCorpus_CopyableAny_ref_const_1d2ba(
            ret,
            this_1 as *const DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_b8c6f(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_6f7b1(ret, this_1 as *const DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_CountNumberOfFields_CopyableAny_ref_324b5(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedCountNumberOfFields_CopyableAny_ref_a3c6a(
            this_1 as *mut DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>,
            corpus_value,
        )
    }

    #[inline]
    pub unsafe fn fuzztest_MutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__56e14(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<MapImpl_Lambda_8872, FuzzBinopOp>::internal_UntypedMutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__e21f3(this_1 as *mut DomainModel<MapImpl_Lambda_8872, FuzzBinopOp>, corpus_value, prng, metadata, only_shrink, selected_field_index)
    }
}

impl Domain<FuzzExtMulPairwiseTree> {
    #[inline]
    pub unsafe fn new_1d47(inner: *mut DomainBase_37e8) -> Self {
        Self {
            inner_: {
                unique_ptr_180b::__Cr_new_T_192_5224d::<DomainModel<OneOfImpl_9f26, FuzzExtMulPairwiseTree>>(
                    &mut rt::scoped(make_unique_91dd(inner as *mut OneOfImpl_9f26)).0,
                )
            },
            _of: std::marker::PhantomData,
        }
    }
}

impl Domain<Module> {
    #[inline]
    pub unsafe fn new_9012(inner: *mut DomainBase_e3a6) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Module::__Cr_new_T_192_5224d::<
                    DomainModel<AggregateOfImpl_Module_1_7774, Module>,
                >(&mut rt::scoped(make_unique_efa1(inner as *mut AggregateOfImpl_Module_1_7774)).0)
            },
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_Domain_Module_ref(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Module::new_157();
        Self::op_assign_Domain_Module_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_Domain_Module_ref(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept<Module>;
        unique_ptr_TypedDomainConcept_Module::__Cr_op_assign_T_b37cf::<
            unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef),
            unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny),
        >(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_TypedClone_const_0afa7(
                this_1 as *const DomainModel<AggregateOfImpl_Module_1_7774, Module>,
            ))
            .0,
        );
        this
    }

    #[inline]
    pub unsafe fn fuzztest_Init_BitGenRef_1c730(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedInit_BitGenRef_c5ec8(
            ret,
            this_1 as *mut DomainModel<AggregateOfImpl_Module_1_7774, Module>,
            prng,
        );
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_Domain_Module(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Domain<Module>>,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext<UntypedDomainConcept>);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedInitWithTraversalCtx_BitGenRef_InitTraversalContext_UntypedDomainCon_723c6(ret, this_1 as *mut DomainModel<AggregateOfImpl_Module_1_7774, Module>, prng, {
                InitTraversalContext::<UntypedDomainConcept>::Passthrough::<Domain<Module>>(t_2.p(), ctx);
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__80a2d(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedMutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__ba44f(this_1 as *mut DomainModel<AggregateOfImpl_Module_1_7774, Module>, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn fuzztest_GetValue_CopyableAny_ref_const_9ef85(
        ret: *mut Module,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<Module>;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_TypedGetValue_CopyableAny_ref_const_d32a2(
            ret,
            this_1 as *const DomainModel<AggregateOfImpl_Module_1_7774, Module>,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn FromValue_Module_ref(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        user_value: *const Module,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept<Module>;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::TypedFromValue_Module_ref(
            ret,
            this_1 as *const DomainModel<AggregateOfImpl_Module_1_7774, Module>,
            user_value,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_ParseCorpus_IRObject_ref_const_3ec71(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedParseCorpus_IRObject_ref_const_78daa(
            ret,
            this_1 as *const DomainModel<AggregateOfImpl_Module_1_7774, Module>,
            obj,
        );
    }

    #[inline]
    pub unsafe fn fuzztest_SerializeCorpus_CopyableAny_ref_const_8ebeb(
        ret: *mut IRObject,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedSerializeCorpus_CopyableAny_ref_const_692c9(ret, this_1 as *const DomainModel<AggregateOfImpl_Module_1_7774, Module>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e5f79(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedValidateCorpusValue_CopyableAny_ref_const_625d2(ret, this_1 as *const DomainModel<AggregateOfImpl_Module_1_7774, Module>, corpus_value);
    }

    #[inline]
    pub unsafe fn fuzztest_CountNumberOfFields_CopyableAny_ref_617ca(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedCountNumberOfFields_CopyableAny_ref_5ab10(
            this_1 as *mut DomainModel<AggregateOfImpl_Module_1_7774, Module>,
            corpus_value,
        )
    }

    #[inline]
    pub unsafe fn fuzztest_MutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__76281(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel::<AggregateOfImpl_Module_1_7774, Module>::internal_UntypedMutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__43e80(this_1 as *mut DomainModel<AggregateOfImpl_Module_1_7774, Module>, corpus_value, prng, metadata, only_shrink, selected_field_index)
    }
}

/// `UntypedDomain` is the version of the domain interface where the user value
/// type is also type-erased. For now, this only has the minimal interface needed
/// by the FuzzTest runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedDomain {
    /// The wrapped inner domain.
    pub inner_: unique_ptr_UntypedDomainConcept,
}

impl UntypedDomain {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_UntypedDomainConcept::__Cr_dtor_13d31(&raw mut (*this).inner_); }

    // No default constructor or move operations to avoid a null state.

    /// Allows implicit conversion from `Domain<ValueType>` to `UntypedDomain`.
    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_bool(domain: *const Domain<tuple_i32_i32_vector_u8_bool>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_i32_i32_vector_u8_bool>::internal_UntypedClone_const_de7a4(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8(domain: *const Domain<tuple_i32_i32_vector_u8>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_i32_i32_vector_u8>::internal_UntypedClone_const_5323c(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_i32(domain: *const Domain<__Cr_tuple_39ed7<i32>>) -> Self {
        Self {
            inner_: TypedDomainConcept::<__Cr_tuple_39ed7<i32>>::internal_UntypedClone_const_14891(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_6dae(domain: *const Domain<tuple_array_Simd128_4_a123>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_array_Simd128_4_a123>::internal_UntypedClone_const_f8f3d(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_set_i32_set_i32(domain: *const Domain<tuple_set_i32_set_i32>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_set_i32_set_i32>::internal_UntypedClone_const_0a045(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_string_string(domain: *const Domain<tuple_string_string>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_string_string>::internal_UntypedClone_const_27748(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_string_Flags_vector_u8(domain: *const Domain<tuple_string_Flags_vector_u8>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_string_Flags_vector_u8>::internal_UntypedClone_const_d03ff(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_string_Flags_vector_u16(domain: *const Domain<tuple_string_Flags_vector_u16>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_string_Flags_vector_u16>::internal_UntypedClone_const_24fea(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_string(domain: *const Domain<__Cr_tuple_39ed7<string>>) -> Self {
        Self {
            inner_: TypedDomainConcept::<__Cr_tuple_39ed7<string>>::internal_UntypedClone_const_b8fd5(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_i32_i32(domain: *const Domain<tuple_vector_i32_i32>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_vector_i32_i32>::internal_UntypedClone_const_673b1(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_Module(domain: *const Domain<__Cr_tuple_39ed7<vector_Module>>) -> Self {
        Self {
            inner_: TypedDomainConcept::<__Cr_tuple_39ed7<vector_Module>>::internal_UntypedClone_const_78774(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_ModuleGraphSpec(domain: *const Domain<__Cr_tuple_39ed7<ModuleGraphSpec>>) -> Self {
        Self {
            inner_: TypedDomainConcept::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_UntypedClone_const_f184c(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_cd6f(domain: *const Domain<tuple_WasmOpcode_7741>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_WasmOpcode_7741>::internal_UntypedClone_const_b777b(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_WasmOpcode_Float32_Float32(
        domain: *const Domain<tuple_WasmOpcode_Float32_Float32>,
    ) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_WasmOpcode_Float32_Float32>::internal_UntypedClone_const_22162(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_tuple_WasmOpcode_Float32(domain: *const Domain<tuple_WasmOpcode_Float32>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_WasmOpcode_Float32>::internal_UntypedClone_const_2621b(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_8a59(domain: *const Domain<tuple_WasmOpcode_ca5a>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_WasmOpcode_ca5a>::internal_UntypedClone_const_b104d(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_e405(domain: *const Domain<tuple_WasmOpcode_913c>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_WasmOpcode_913c>::internal_UntypedClone_const_1049f(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_8815(domain: *const Domain<tuple_WasmOpcode_25df>) -> Self {
        Self {
            inner_: TypedDomainConcept::<tuple_WasmOpcode_25df>::internal_UntypedClone_const_96143(
                (*domain).inner_.op_arrow(),
            ),
        }
    }

    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            corpus_value,
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut MoveOnlyAny, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedGetValue)(ret, this_1, corpus_value);
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref() }
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}
