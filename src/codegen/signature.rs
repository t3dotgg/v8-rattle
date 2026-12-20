// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::include::v8_maybe;
use crate::lib::algorithm::{Eq, copy};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{cmp_lt_impl_usize, v8_fatal};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::lib::algorithm::equal_value_type;
use crate::src::wasm::signature_hashing::{AddParamAt, AddReturnAt};
use crate::src::wasm::value_type::{IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::Zone;
use std::ptr;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::test_signatures::{Params, Params_2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::IndependentHeapType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder<SigT, T> {
    pub return_count: usize,
    pub parameter_count: usize,
    pub rcursor: usize,
    pub pcursor: usize,
    pub sig: *mut SigT,
    pub buffer: *mut T,
}

impl<SigT: Copy, T: Copy> SignatureBuilder<SigT, T> {
    #[inline]
    pub unsafe fn new(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self
    where
        SigT: New<T>,
    {
        let mut this = Self {
            return_count,
            parameter_count,
            rcursor: 0,
            pcursor: 0,
            sig: ptr::null_mut(),
            buffer: ptr::null_mut(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<SigT>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<SigT>() + size_of::<SigT>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = Zone::allocate(storage, allocated_bytes);
        let rep_buffer = (memory as *mut u8).add(size_of::<SigT>()).add(padding);
        // DCHECK(is_aligned(reinterpret_cast<uintptr_t>(rep_buffer), alignof(T)));
        this.buffer = rep_buffer as *mut T;
        this.sig = rt::new_at(memory as *mut SigT, <SigT as New<T>>::new(return_count, parameter_count, this.buffer));
        this
    }

    #[inline]
    pub unsafe fn add_return(this: *mut Self, val: T) {
        // DCHECK_LT(rcursor, return_count);
        *(*this).buffer.add({
            let v = (*this).rcursor;
            (*this).rcursor = v.wrapping_add(1);
            v
        }) = val;
    }

    #[inline]
    pub unsafe fn add_param(this: *mut Self, val: T) {
        // DCHECK_LT(pcursor, parameter_count);
        *(*this).buffer.add((*this).return_count.wrapping_add({
            let v = (*this).pcursor;
            (*this).pcursor = v.wrapping_add(1);
            v
        })) = val;
    }

    #[inline]
    // DCHECK_EQ(rcursor, return_count);
    // DCHECK_EQ(pcursor, parameter_count);
    // DCHECK_NOT_NULL(sig);
    pub unsafe fn get(this: *const Self) -> *mut SigT { (*this).sig }
}

impl<T: Copy> SignatureBuilder<Signature<T>, T> {
    #[inline]
    pub unsafe fn new_wasm_module_signature_storage(
        storage: *mut WasmModuleSignatureStorage,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this = Self {
            return_count,
            parameter_count,
            rcursor: 0,
            pcursor: 0,
            sig: ptr::null_mut(),
            buffer: ptr::null_mut(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<T>>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<Signature<T>>() + size_of::<Signature<T>>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = WasmModuleSignatureStorage::allocate(storage, allocated_bytes, align_of::<Signature<T>>())
            as *mut rt::c_void;
        let rep_buffer = (memory as *mut u8).add(size_of::<Signature<T>>()).add(padding);
        // DCHECK(is_aligned(reinterpret_cast<uintptr_t>(rep_buffer), alignof(T)));
        this.buffer = rep_buffer as *mut T;
        this.sig = rt::new_at(memory as *mut Signature<T>, Signature::new(return_count, parameter_count, this.buffer));
        this
    }
}

impl SignatureBuilder<LocationSignature, LinkageLocation> {
    #[inline]
    pub unsafe fn add_return_location_signature(this: *mut Self, val: LinkageLocation) {
        // DCHECK_LT(rcursor, return_count);
        LinkageLocation::assign(
            (*this).buffer.add({
                let v = (*this).rcursor;
                (*this).rcursor = v.wrapping_add(1);
                v
            }),
            &raw const val,
        );
    }

    #[inline]
    pub unsafe fn add_return_at(this: *mut Self, index: usize, val: LinkageLocation) {
        // DCHECK_LT(index, return_count);
        LinkageLocation::assign((*this).buffer.add(index), &raw const val);
        (*this).rcursor = (*this).rcursor.max(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn add_param_location_signature(this: *mut Self, val: LinkageLocation) {
        // DCHECK_LT(pcursor, parameter_count);
        LinkageLocation::assign(
            (*this).buffer.add((*this).return_count.wrapping_add({
                let v = (*this).pcursor;
                (*this).pcursor = v.wrapping_add(1);
                v
            })),
            &raw const val,
        );
    }

    #[inline]
    pub unsafe fn add_param_at(this: *mut Self, index: usize, val: LinkageLocation) {
        // DCHECK_LT(index, parameter_count);
        LinkageLocation::assign((*this).buffer.add((*this).return_count.wrapping_add(index)), &raw const val);
        (*this).pcursor = (*this).pcursor.max(index.wrapping_add(1));
    }
}

pub trait New<T>: Sized {
    unsafe fn new(return_count: usize, parameter_count: usize, reps: *const T) -> Self;
}

impl<SigT: Copy, T: Copy> NewWithStorage<Zone> for SignatureBuilder<SigT, T>
where
    SigT: New<T>,
{
    #[inline(always)]
    unsafe fn new(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        SignatureBuilder::<SigT, T>::new(storage, return_count, parameter_count)
    }
}

impl<T: Copy> NewWithStorage<WasmModuleSignatureStorage> for SignatureBuilder<Signature<T>, T> {
    #[inline(always)]
    unsafe fn new(storage: *mut WasmModuleSignatureStorage, return_count: usize, parameter_count: usize) -> Self {
        SignatureBuilder::<Signature<T>, T>::new_wasm_module_signature_storage(storage, return_count, parameter_count)
    }
}

rt::forward!(SignatureBuilder<LocationSignature, LinkageLocation> as AddReturnAt: add_return_at(this: *mut Self, index: usize, val: LinkageLocation) = Self::add_return_at);
rt::forward!(SignatureBuilder<LocationSignature, LinkageLocation> as AddParamAt: add_param_at(this: *mut Self, index: usize, val: LinkageLocation) = Self::add_param_at);

/// Describes the inputs and outputs of a function or call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature<T> {
    pub return_count: usize,
    pub parameter_count: usize,
    pub reps: *const T,
}

pub type LocationSignature = Signature<LinkageLocation>;

pub type MachineSignature = Signature<MachineType>;

pub type FunctionSig = Signature<ValueType>;

impl<T: Copy> Signature<T> {
    #[inline]
    // DCHECK_EQ(RETURN_COUNT_OFFSET, offsetof(Signature, return_count));
    // DCHECK_EQ(PARAMETER_COUNT_OFFSET, offsetof(Signature, parameter_count));
    // DCHECK_EQ(REPS_OFFSET, offsetof(Signature, reps));
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const T) -> Self {
        Self { return_count, parameter_count, reps }
    }

    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { (*this).return_count }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count }

    #[inline]
    pub unsafe fn get_param(this: *const Self, index: usize) -> T {
        // If heap memory is corrupted, we may get confused about the number of
        // parameters during compilation. These SBXCHECKs defend against that.
        let _cmp = cmp_lt_impl_usize(index, (*this).parameter_count);
        rt::check!(_cmp, v8_fatal, c"index < parameter_count_");
        *(*this).reps.add((*this).return_count.wrapping_add(index))
    }

    #[inline]
    pub unsafe fn get_return(this: *const Self, index: usize) -> T {
        let _cmp = cmp_lt_impl_usize(index, (*this).return_count);
        rt::check!(_cmp, v8_fatal, c"index < return_count_");
        *(*this).reps.add(index)
    }

    /// Iteration support.
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> ConstVector<T> {
        ConstVector::with_data((*this).reps.add((*this).return_count), (*this).parameter_count)
    }

    #[inline]
    pub unsafe fn returns(this: *const Self) -> ConstVector<T> {
        ConstVector::with_data((*this).reps, (*this).return_count)
    }

    #[inline]
    pub unsafe fn all(this: *const Self) -> ConstVector<T> {
        ConstVector::with_data((*this).reps, (*this).return_count.wrapping_add((*this).parameter_count))
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn parameter_count_value_type(this: *const Self) -> usize { (*this).parameter_count }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if this == other {
            return true;
        }
        if Self::parameter_count_value_type(this) != Self::parameter_count_value_type(other) {
            return false;
        }
        if Self::return_count(this) != Self::return_count(other) {
            return false;
        }
        equal_value_type(Self::all(this).begin(), Self::all(this).end(), Self::all(other).begin())
    }

    #[inline]
    pub unsafe fn build<SignatureStorageOrZone: Copy>(
        storage: *mut SignatureStorageOrZone,
        returns: initializer_list<ValueType>,
        params: initializer_list<ValueType>,
    ) -> *mut Self
    where
        SignatureBuilder<Self, ValueType>: NewWithStorage<SignatureStorageOrZone>,
    {
        let mut builder = <SignatureBuilder<Self, ValueType> as NewWithStorage<SignatureStorageOrZone>>::new(
            storage,
            returns.size(),
            params.size(),
        );
        for ret_ in rt::values(returns.begin(), returns.end()) {
            SignatureBuilder::add_return(&raw mut builder, ret_);
        }
        for param in rt::values(params.begin(), params.end()) {
            SignatureBuilder::add_param(&raw mut builder, param);
        }
        SignatureBuilder::get(&raw const builder)
    }
}

impl<T: Copy> New<T> for Signature<T> {
    #[inline(always)]
    unsafe fn new(return_count: usize, parameter_count: usize, reps: *const T) -> Self {
        Signature::<T>::new(return_count, parameter_count, reps)
    }
}

rt::forward!(FunctionSig as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);

pub trait NewWithStorage<SignatureStorageOrZone>: Sized {
    unsafe fn new(storage: *mut SignatureStorageOrZone, return_count: usize, parameter_count: usize) -> Self;
}

pub unsafe fn hash_value(sig: *const FunctionSig) -> usize {
    // Hash over all contained representations, plus the parameter count to
    // differentiate signatures with the same representation array but different
    // parameter/return count.
    (*Hasher::add_range(
        Hasher::add::<usize, usize, ()>(&mut Hasher::new(), FunctionSig::parameter_count_value_type(sig)),
        FunctionSig::all(sig),
    ))
    .hash()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature<T, const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize> {
    pub base: Signature<T>,
    pub reps: [T; N],
}

impl<T: Copy, const NUM_PARAMS: usize> FixedSizeSignature<T, 0, NUM_PARAMS, NUM_PARAMS> {
    /// Add return types to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn returns<const N: usize>(
        ret: *mut FixedSizeSignature<T, 1, NUM_PARAMS, N>,
        this: *const Self,
        return_types: T,
    ) where
        FixedSizeSignature<T, 1, NUM_PARAMS, N>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, NUM_PARAMS, N> as Construct<T>>::construct(
            ret,
            initializer_list::of(&[return_types]).begin(),
            &raw const (*this).reps as *const T,
        );
    }
}

impl<T: Copy, const NUM_RETURNS: usize> FixedSizeSignature<T, NUM_RETURNS, 0, NUM_RETURNS> {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params_with_6_param_types<const N: usize>(
        ret: *mut FixedSizeSignature<T, NUM_RETURNS, 6, N>,
        this: *const Self,
        param_types: T,
        param_types_2: T,
        param_types_3: T,
        param_types_4: T,
        param_types_5: T,
        param_types_6: T,
    ) where
        FixedSizeSignature<T, NUM_RETURNS, 6, N>: Construct<T>,
    {
        <FixedSizeSignature<T, NUM_RETURNS, 6, N> as Construct<T>>::construct(
            ret,
            &raw const (*this).reps as *const T,
            initializer_list::of(&[
                param_types,
                param_types_2,
                param_types_3,
                param_types_4,
                param_types_5,
                param_types_6,
            ])
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_3_param_types_2<const N: usize>(
        ret: *mut FixedSizeSignature<T, NUM_RETURNS, 3, N>,
        this: *const Self,
        param_types: T,
        param_types_2: T,
        param_types_3: T,
    ) where
        FixedSizeSignature<T, NUM_RETURNS, 3, N>: Construct<T>,
    {
        <FixedSizeSignature<T, NUM_RETURNS, 3, N> as Construct<T>>::construct(
            ret,
            &raw const (*this).reps as *const T,
            initializer_list::of(&[param_types, param_types_2, param_types_3]).begin(),
        );
    }
}

impl<T: Copy> FixedSizeSignature<T, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_with_2_param_types_2(
        ret: *mut FixedSizeSignature<T, 1, 2, 3>,
        this: *const Self,
        param_types: T,
        param_types_2: T,
    ) where
        FixedSizeSignature<T, 1, 2, 3>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 2, 3> as Construct<T>>::construct(
            ret,
            &raw const (*this).reps as *const T,
            initializer_list::of(&[param_types, param_types_2]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_param_type_2(ret: *mut FixedSizeSignature<T, 1, 1, 2>, this: *const Self, param_types: T)
    where
        FixedSizeSignature<T, 1, 1, 2>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 1, 2> as Construct<T>>::construct(
            ret,
            &raw const (*this).reps as *const T,
            initializer_list::of(&[param_types]).begin(),
        );
    }
}

impl FixedSizeSignature<ValueKind, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_1(
        ret: *mut FixedSizeSignature<ValueKind, 1, 5, 6>,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        FixedSizeSignature::construct_value_kind(
            ret,
            &raw const (*this).reps as *const ValueKind,
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4, param_types_5]).begin(),
        );
    }
}

impl<const NUM_RETURNS: usize> FixedSizeSignature<ValueKind, NUM_RETURNS, 0, NUM_RETURNS> {
    #[inline]
    pub unsafe fn params<const N: usize>(
        ret: *mut FixedSizeSignature<ValueKind, NUM_RETURNS, 4, N>,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        FixedSizeSignature::construct_value_kind(
            ret,
            &raw const (*this).reps as *const ValueKind,
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4]).begin(),
        );
    }
}

impl FixedSizeSignature<ValueType, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_with_3_param_types(
        ret: *mut FixedSizeSignature<ValueType, 1, 3, 4>,
        this: *const Self,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        FixedSizeSignature::construct(
            ret,
            &raw const (*this).reps as *const ValueType,
            initializer_list::of(&[
                param_types.to_value_type(),
                param_types_2.to_value_type(),
                param_types_3.to_value_type(),
            ])
            .begin(),
        );
    }
}

impl<T: Copy, const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize>
    FixedSizeSignature<T, NUM_RETURNS, NUM_PARAMS, N>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, returns: *const T, params: *const T)
    where
        T: v8_maybe::New,
    {
        *(this as *mut Signature<T>) = Signature::new(NUM_RETURNS, NUM_PARAMS, &raw mut (*this).reps as *const T);
        rt::construct_array(&raw mut (*this).reps as *mut T, rt::len(&raw const (*this).reps), |e_1| {
            *e_1 = <T as v8_maybe::New>::new()
        });
        copy::<_, _, *const T>(returns, returns.add(NUM_RETURNS), &raw mut (*this).reps as *mut T);
        copy::<_, _, *const T>(params, params.add(NUM_PARAMS), (&raw mut (*this).reps as *mut T).add(NUM_RETURNS));
    }
}

impl<const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize>
    FixedSizeSignature<ValueKind, NUM_RETURNS, NUM_PARAMS, N>
{
    #[inline]
    pub unsafe fn construct_value_kind(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature<ValueKind>) =
            Signature::new(NUM_RETURNS, NUM_PARAMS, &raw mut (*this).reps as *const ValueKind);
        copy::<_, _, *const ValueKind>(returns, returns.add(NUM_RETURNS), &raw mut (*this).reps as *mut ValueKind);
        copy::<_, _, *const ValueKind>(
            params,
            params.add(NUM_PARAMS),
            (&raw mut (*this).reps as *mut ValueKind).add(NUM_RETURNS),
        );
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, returns: *const T, params: *const T);
}

#[cfg(feature = "tests")]
rt::forward!(FixedSizeSignature<ValueType, 1, 0, 1> as Params_2<IndependentHeapType>: params(ret: *mut FixedSizeSignature<ValueType, 1, 1, 2>, this: *const Self, param_types: IndependentHeapType) = Self::params_2);
#[cfg(feature = "tests")]
rt::forward!(FixedSizeSignature<ValueType, 1, 0, 1> as Params_2<IndependentValueType>: params(ret: *mut FixedSizeSignature<ValueType, 1, 1, 2>, this: *const Self, param_types: IndependentValueType) = Self::params_with_param_type);

impl<const N: usize, const M: usize, const K: usize> Construct<MachineType>
    for FixedSizeSignature<MachineType, N, M, K>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        FixedSizeSignature::<MachineType, N, M, K>::construct(this, returns, params)
    }
}

impl<const N: usize, const M: usize, const K: usize> Construct<ValueType> for FixedSizeSignature<ValueType, N, M, K> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        FixedSizeSignature::<ValueType, N, M, K>::construct(this, returns, params)
    }
}

impl<const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize> Construct<ValueKind>
    for FixedSizeSignature<ValueKind, NUM_RETURNS, NUM_PARAMS, N>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        FixedSizeSignature::<ValueKind, NUM_RETURNS, NUM_PARAMS, N>::construct_value_kind(this, returns, params)
    }
}

/// Specialization for zero-sized signatures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature0<T> {
    pub base: Signature<T>,
}

impl FixedSizeSignature0<ValueKind> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Signature::new(0, 0, ptr::null()) } }

    /// Add return types.
    #[inline]
    pub unsafe fn returns_value_kind(
        ret: *mut FixedSizeSignature<ValueKind, 2, 0, 2>,
        return_types: ValueKind,
        return_types_2: ValueKind,
    ) {
        FixedSizeSignature::construct_value_kind(
            ret,
            initializer_list::of(&[return_types, return_types_2]).begin(),
            ptr::null(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_with_6_param_types(
        ret: *mut FixedSizeSignature<ValueKind, 0, 6, 6>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
        param_types_6: ValueKind,
    ) {
        FixedSizeSignature::construct_value_kind(
            ret,
            ptr::null(),
            initializer_list::of(&[
                param_types,
                param_types_2,
                param_types_3,
                param_types_4,
                param_types_5,
                param_types_6,
            ])
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_5_param_types(
        ret: *mut FixedSizeSignature<ValueKind, 0, 5, 5>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        FixedSizeSignature::construct_value_kind(
            ret,
            ptr::null(),
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4, param_types_5]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_3_param_types(
        ret: *mut FixedSizeSignature<ValueKind, 0, 3, 3>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        FixedSizeSignature::construct_value_kind(
            ret,
            ptr::null(),
            initializer_list::of(&[param_types, param_types_2, param_types_3]).begin(),
        );
    }
}

impl<T: Copy> FixedSizeSignature0<T> {
    #[inline]
    pub unsafe fn returns(ret: *mut FixedSizeSignature<T, 1, 0, 1>, return_types: T)
    where
        FixedSizeSignature<T, 1, 0, 1>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 0, 1> as Construct<T>>::construct(
            ret,
            initializer_list::of(&[return_types]).begin(),
            ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn params_with_4_param_types(
        ret: *mut FixedSizeSignature<T, 0, 4, 4>,
        param_types: T,
        param_types_2: T,
        param_types_3: T,
        param_types_4: T,
    ) where
        FixedSizeSignature<T, 0, 4, 4>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 4, 4> as Construct<T>>::construct(
            ret,
            ptr::null(),
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_2_param_types(ret: *mut FixedSizeSignature<T, 0, 2, 2>, param_types: T, param_types_2: T)
    where
        FixedSizeSignature<T, 0, 2, 2>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 2, 2> as Construct<T>>::construct(
            ret,
            ptr::null(),
            initializer_list::of(&[param_types, param_types_2]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_param_type(ret: *mut FixedSizeSignature<T, 0, 1, 1>, param_types: T)
    where
        FixedSizeSignature<T, 0, 1, 1>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 1, 1> as Construct<T>>::construct(
            ret,
            ptr::null(),
            initializer_list::of(&[param_types]).begin(),
        );
    }
}

impl FixedSizeSignature0<ValueType> {
    #[inline]
    pub unsafe fn returns_with_return_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 0, 1>,
        return_types: IndependentValueType,
    ) {
        FixedSizeSignature::construct(ret, initializer_list::of(&[return_types.to_value_type()]).begin(), ptr::null());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FixedSizeSignature0<ValueType> as Params<IndependentHeapType>: params(ret: *mut FixedSizeSignature<ValueType, 0, 1, 1>, param_types: IndependentHeapType) = Self::params_independent_heap_type);
#[cfg(feature = "tests")]
rt::forward!(FixedSizeSignature0<ValueType> as Params<IndependentValueType>: params(ret: *mut FixedSizeSignature<ValueType, 0, 1, 1>, param_types: IndependentValueType) = Self::params_independent_value_type);
