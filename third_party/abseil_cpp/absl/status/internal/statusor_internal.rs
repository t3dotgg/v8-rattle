// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/status/internal/statusor_internal.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::in_place_t;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::__Cr_list_f801f;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::{StatusOr, ThrowBadStatusOrAccess};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "v8")]
use crate::lib::variant::{__Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Helper {
    pub _empty: u8,
}

/// Construct an instance of T in `p` through placement new, passing Args... to
/// the constructor.
/// This abstraction is here mostly for the gcc performance fix.
pub unsafe fn PlacementNew<T: Copy>(p: *mut rt::c_void, value: T) { rt::new_at(p as *mut T, value); }

/// Helper base class to hold the data and all operations.
/// We move all this to a base class to allow mixing with the appropriate
/// TraitsBase specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_statusor_StatusOrData_c3f43<T> {
    pub status_: Status,
    pub data_: T,
}

impl<T: Copy> internal_statusor_StatusOrData_c3f43<T> {
    /// When T is const, we need some non-const object we can cast to void* for
    /// the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_Dummy<T> {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_Dummy<T>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_statusor_StatusOrData_af54d<T> {
    pub status_: Status,
    /// When T is const, we need some non-const object we can cast to void* for
    /// the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_Dummy<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> internal_statusor_StatusOrData_af54d<T> {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut T { (&raw const *self as *mut u8).add(8) as *mut T }
}

pub type StatusOrData_array_i32_4 = internal_statusor_StatusOrData_c3f43<__Cr_array_b7f31<i32, 4>>;

pub type StatusOrData_array_u8_16 = internal_statusor_StatusOrData_c3f43<__Cr_array_b7f31<u8, 16>>;

pub type StatusOrData_optional_string =
    internal_statusor_StatusOrData_c3f43<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

pub type StatusOrData_string_view = internal_statusor_StatusOrData_c3f43<basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_tuple_CopyableAny_CopyableAny =
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_tuple_tuple_CopyableAny =
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type StatusOrData_4cde = internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_tuple_u8_ElementOfImplCorpusType =
    internal_statusor_StatusOrData_c3f43<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_4951 = internal_statusor_StatusOrData_c3f43<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

impl<T: Copy> internal_statusor_StatusOrData_c3f43<T> {
    #[inline]
    pub unsafe fn MaybeMoveData(this: *mut Self) -> *mut T { &raw mut (*this).data_ }

    #[inline]
    pub unsafe fn internal_statusor_ctor_in_place_t_T_330_4587f(this: *mut Self, p1: in_place_t, args: T) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_ctor_in_place_t_T_330_3a1eb(this: *mut Self, p1: in_place_t, args: *mut T) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_ctor_Status_ref_338_47697(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_ctor_Status_ref_338_c1c07(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_de2c7(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }

    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }

    /// Construct the status (ie. status_) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) {
        PlacementNew::<Status>(&raw mut (*this).status_ as *mut rt::c_void, Status::new());
    }

    #[inline]
    pub unsafe fn MakeStatus_Status_ref(this: *mut Self, args: *mut Status) {
        PlacementNew::<Status>(&raw mut (*this).status_ as *mut rt::c_void, Status::absl_new_Status_ref_58f20(args));
    }
}

impl<T: Copy> internal_statusor_StatusOrData_af54d<T> {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, args: T) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }

    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) {
        PlacementNew::<Status>(&raw mut (*this).status_ as *mut rt::c_void, Status::new());
    }
}

impl<T: Copy> internal_statusor_StatusOrData_c3f43<__Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn internal_statusor_ctor_in_place_t_T_330_0a6c7(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_4486f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_40bcb(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_list_f801f::<T, allocator<T>>::__Cr_dtor_abdb5(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl<T: Copy> internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn internal_statusor_ctor_in_place_t_T_330_30851(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr_tuple_39ed7::<__Cr_list_f801f<T, allocator<T>>>::ctor(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl<T: Copy> internal_statusor_StatusOrData_c3f43<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn internal_statusor_ctor_in_place_t_T_330_959e5(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        (*this).data_ = __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_6459b(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

/// data_ is active iff status_.ok()==true
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Dummy<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type StatusOrData_array_i32_4_Dummy = StatusOrData_Dummy<__Cr_array_b7f31<i32, 4>>;

pub type StatusOrData_array_u8_16_Dummy = StatusOrData_Dummy<__Cr_array_b7f31<u8, 16>>;

pub type StatusOrData_optional_string_Dummy =
    StatusOrData_Dummy<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

pub type StatusOrData_string_view_Dummy = StatusOrData_Dummy<basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_tuple_CopyableAny_CopyableAny_Dummy =
    StatusOrData_Dummy<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_tuple_tuple_CopyableAny_Dummy =
    StatusOrData_Dummy<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type StatusOrData_4cde_Dummy = StatusOrData_Dummy<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_tuple_u8_ElementOfImplCorpusType_Dummy =
    StatusOrData_Dummy<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type StatusOrData_4951_Dummy =
    StatusOrData_Dummy<__Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type OperatorBase_array_i32_4 = OperatorBase<__Cr_array_b7f31<i32, 4>>;

pub type OperatorBase_array_u8_16 = OperatorBase<__Cr_array_b7f31<u8, 16>>;

pub type OperatorBase_optional_string = OperatorBase<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

#[cfg(feature = "unittests")]
pub type OperatorBase_tuple_CopyableAny_CopyableAny =
    OperatorBase<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type OperatorBase_tuple_tuple_CopyableAny = OperatorBase<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type OperatorBase_f7c8 = OperatorBase<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type OperatorBase_tuple_u8_ElementOfImplCorpusType =
    OperatorBase<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type OperatorBase_4498 =
    OperatorBase<__Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>>;

impl<T: Copy> OperatorBase<T> {
    #[inline]
    pub unsafe fn self_<U: Copy>(this: *mut Self) -> *mut U { this as *mut U }

    #[inline]
    pub unsafe fn internal_statusor_op_deref_a93c3(this: *mut Self) -> *mut T {
        internal_statusor_StatusOrData_c3f43::<T>::EnsureOk(Self::self_::<
            StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>,
        >(this)
            as *const internal_statusor_StatusOrData_c3f43<T>);
        &raw mut (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>>(this)).base.data_
    }

    #[inline]
    pub unsafe fn internal_statusor_op_deref_c126d(this: *mut Self) -> *mut T {
        internal_statusor_StatusOrData_af54d::<T>::EnsureOk(Self::self_::<
            StatusOr<T, internal_statusor_StatusOrData_af54d<T>>,
        >(this)
            as *const internal_statusor_StatusOrData_af54d<T>);
        (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_af54d<T>>>(this)).base.data_()
    }

    #[inline]
    pub unsafe fn internal_statusor_op_deref_8e5cd(this: *mut Self) -> *mut T {
        internal_statusor_StatusOrData_c3f43::<T>::EnsureOk(Self::self_::<
            StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>,
        >(this)
            as *const internal_statusor_StatusOrData_c3f43<T>);
        &raw mut (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>>(this)).base.data_
    }

    #[inline]
    pub unsafe fn internal_statusor_value_a9903(this: *mut Self) -> *mut T {
        if !StatusOr::<T, internal_statusor_StatusOrData_af54d<T>>::absl_ok_const_85209(Self::self_::<
            StatusOr<T, internal_statusor_StatusOrData_af54d<T>>,
        >(this))
        {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(
                    &raw mut (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_af54d<T>>>(this)).base.status_,
                ))
                .0,
            );
        }
        (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_af54d<T>>>(this)).base.data_()
    }

    #[inline]
    pub unsafe fn internal_statusor_value_171c7(this: *mut Self) -> *mut T {
        if !StatusOr::<T, internal_statusor_StatusOrData_c3f43<T>>::absl_ok_const_2a577(Self::self_::<
            StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>,
        >(this))
        {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(
                    &raw mut (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>>(this)).base.status_,
                ))
                .0,
            );
        }
        &raw mut (*Self::self_::<StatusOr<T, internal_statusor_StatusOrData_c3f43<T>>>(this)).base.data_
    }
}
