// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::experimental::redline::fast::scope;
use crate::lib::algorithm::{copy, copy_ptr};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::{cmp_lt_impl_usize, v8_fatal};
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::codegen::linkage_location::LinkageLocation;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueKind, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;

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

#[cfg(feature = "v8")]
pub type SignatureBuilderLocationSignature = SignatureBuilder<Signature<LinkageLocation>, LinkageLocation>;

#[cfg(feature = "v8")]
pub type SignatureBuilderMachineRepresentation =
    SignatureBuilder<Signature<MachineRepresentation>, MachineRepresentation>;

#[cfg(feature = "v8")]
pub type SignatureBuilderMachineSignature = SignatureBuilder<Signature<MachineType>, MachineType>;

#[cfg(feature = "v8")]
pub type SignatureBuilderFunctionSig = SignatureBuilder<Signature<ValueType>, ValueType>;

impl<SigT: Copy, T: Copy> SignatureBuilder<SigT, T> {
    #[cfg(feature = "v8")]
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
            sig: std::ptr::null_mut::<SigT>(),
            buffer: std::ptr::null_mut::<T>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<SigT>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<SigT>() + size_of::<SigT>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = Zone::allocate(storage, allocated_bytes);
        let rep_buffer = (memory as *mut u8).add(size_of::<SigT>()).add(padding);
        this.buffer = rep_buffer as *mut T;
        this.sig = rt::new_at(memory as *mut SigT, <SigT as New<T>>::new(return_count, parameter_count, this.buffer));
        this
    }

    #[inline]
    pub unsafe fn add_return(this: *mut Self, val: T) {
        *(*this).buffer.add({
            let v = (*this).rcursor;
            (*this).rcursor = v.wrapping_add(1);
            v
        }) = val;
    }

    #[inline]
    pub unsafe fn add_param(this: *mut Self, val: T) {
        *(*this).buffer.add((*this).return_count.wrapping_add({
            let v = (*this).pcursor;
            (*this).pcursor = v.wrapping_add(1);
            v
        })) = val;
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut SigT { (*this).sig }
}

impl<T: Copy> SignatureBuilder<Signature<T>, T> {
    #[cfg(feature = "v8")]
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
            sig: std::ptr::null_mut::<Signature<T>>(),
            buffer: std::ptr::null_mut::<T>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<T>>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<Signature<T>>() + size_of::<Signature<T>>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = WasmModuleSignatureStorage::allocate(storage, allocated_bytes, align_of::<Signature<T>>())
            as *mut rt::c_void;
        let rep_buffer = (memory as *mut u8).add(size_of::<Signature<T>>()).add(padding);
        this.buffer = rep_buffer as *mut T;
        this.sig =
            rt::new_at(memory as *mut Signature<T>, Signature::<T>::new(return_count, parameter_count, this.buffer));
        this
    }
}

pub trait New_2<SignatureStorageOrZone>: Sized {
    unsafe fn new(storage: *mut SignatureStorageOrZone, return_count: usize, parameter_count: usize) -> Self;
}

#[cfg(feature = "v8")]
impl<SigT: Copy, T: Copy> New_2<Zone> for SignatureBuilder<SigT, T>
where
    SigT: New<T>,
{
    #[inline(always)]
    unsafe fn new(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        SignatureBuilder::<SigT, T>::new(storage, return_count, parameter_count)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> New_2<WasmModuleSignatureStorage> for SignatureBuilder<Signature<T>, T> {
    #[inline(always)]
    unsafe fn new(storage: *mut WasmModuleSignatureStorage, return_count: usize, parameter_count: usize) -> Self {
        SignatureBuilder::<Signature<T>, T>::new_wasm_module_signature_storage(storage, return_count, parameter_count)
    }
}

#[cfg(feature = "v8")]
pub trait AddReturnAt: Sized {
    unsafe fn add_return_at(this: *mut Self, index: usize, val: LinkageLocation);
}

#[cfg(feature = "v8")]
impl AddReturnAt for SignatureBuilderLocationSignature {
    #[inline(always)]
    unsafe fn add_return_at(this: *mut Self, index: usize, val: LinkageLocation) {
        SignatureBuilderLocationSignature::add_return_at(this, index, val)
    }
}

#[cfg(feature = "v8")]
pub trait AddParamAt: Sized {
    unsafe fn add_param_at(this: *mut Self, index: usize, val: LinkageLocation);
}

#[cfg(feature = "v8")]
impl AddParamAt for SignatureBuilderLocationSignature {
    #[inline(always)]
    unsafe fn add_param_at(this: *mut Self, index: usize, val: LinkageLocation) {
        SignatureBuilderLocationSignature::add_param_at(this, index, val)
    }
}

/// Describes the inputs and outputs of a function or call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature<T> {
    pub return_count: usize,
    pub parameter_count: usize,
    pub reps: *const T,
}

impl<T: Copy> Signature<T> {
    #[inline]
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> ConstVector<T> {
        ConstVector::<T>::with_data((*this).reps.add((*this).return_count), (*this).parameter_count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn returns(this: *const Self) -> ConstVector<T> {
        ConstVector::<T>::with_data((*this).reps, (*this).return_count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn all(this: *const Self) -> ConstVector<T> {
        ConstVector::<T>::with_data((*this).reps, (*this).return_count.wrapping_add((*this).parameter_count))
    }
}

#[cfg(feature = "v8")]
impl Signature<ValueType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn build<SignatureStorageOrZone: Copy>(
        storage: *mut SignatureStorageOrZone,
        returns: initializer_list<ValueType>,
        params: initializer_list<ValueType>,
    ) -> *mut Self
    where
        SignatureBuilderFunctionSig: New_2<SignatureStorageOrZone>,
    {
        let mut builder =
            <SignatureBuilderFunctionSig as New_2<SignatureStorageOrZone>>::new(storage, returns.size(), params.size());
        for ret_ in rt::values(returns.begin(), returns.end()) {
            SignatureBuilderFunctionSig::add_return(&raw mut builder, ret_);
        }
        for param in rt::values(params.begin(), params.end()) {
            SignatureBuilderFunctionSig::add_param(&raw mut builder, param);
        }
        SignatureBuilderFunctionSig::get(&raw const builder)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(return_count: usize, parameter_count: usize, reps: *const T) -> Self;
}

impl<T: Copy> New<T> for Signature<T> {
    #[inline(always)]
    unsafe fn new(return_count: usize, parameter_count: usize, reps: *const T) -> Self {
        Signature::<T>::new(return_count, parameter_count, reps)
    }
}

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

#[cfg(feature = "v8")]
impl Eq for Signature<ValueType> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { Signature::<ValueType>::eq(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature<T, const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize> {
    pub base: Signature<T>,
    pub reps: [T; N],
}

#[cfg(feature = "v8")]
pub type FixedSizeSignature2MachineType0 = FixedSizeSignature<MachineType, 0, 2, 2>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature4_0MachineType = FixedSizeSignature<MachineType, 0, 4, 4>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature0MachineType = FixedSizeSignature<MachineType, 1, 0, 1>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature1MachineType = FixedSizeSignature<MachineType, 1, 1, 2>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature2MachineType1 = FixedSizeSignature<MachineType, 1, 2, 3>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature3MachineType = FixedSizeSignature<MachineType, 1, 3, 4>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature6_1 = FixedSizeSignature<MachineType, 1, 6, 7>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature1ValueKind0 = FixedSizeSignature<ValueKind, 0, 1, 1>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature2ValueKind0 = FixedSizeSignature<ValueKind, 0, 2, 2>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature3ValueKind0 = FixedSizeSignature<ValueKind, 0, 3, 3>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature4_0ValueKind = FixedSizeSignature<ValueKind, 0, 4, 4>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature5_0 = FixedSizeSignature<ValueKind, 0, 5, 5>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature6_0 = FixedSizeSignature<ValueKind, 0, 6, 6>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature0ValueKind1 = FixedSizeSignature<ValueKind, 1, 0, 1>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature1ValueKind1 = FixedSizeSignature<ValueKind, 1, 1, 2>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature2ValueKind1 = FixedSizeSignature<ValueKind, 1, 2, 3>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature3ValueKind1 = FixedSizeSignature<ValueKind, 1, 3, 4>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature4_1 = FixedSizeSignature<ValueKind, 1, 4, 5>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature5_1 = FixedSizeSignature<ValueKind, 1, 5, 6>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature0ValueKind2 = FixedSizeSignature<ValueKind, 2, 0, 2>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature3ValueKind2 = FixedSizeSignature<ValueKind, 2, 3, 5>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature4_2 = FixedSizeSignature<ValueKind, 2, 4, 6>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature6_2 = FixedSizeSignature<ValueKind, 2, 6, 8>;

#[cfg(feature = "tests")]
pub type FixedSizeSignature1ValueType0 = FixedSizeSignature<ValueType, 0, 1, 1>;

#[cfg(feature = "tests")]
pub type FixedSizeSignature2ValueType0 = FixedSizeSignature<ValueType, 0, 2, 2>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature0ValueType1 = FixedSizeSignature<ValueType, 1, 0, 1>;

#[cfg(feature = "tests")]
pub type FixedSizeSignature1ValueType1 = FixedSizeSignature<ValueType, 1, 1, 2>;

#[cfg(feature = "tests")]
pub type FixedSizeSignature2ValueType1 = FixedSizeSignature<ValueType, 1, 2, 3>;

#[cfg(feature = "v8")]
pub type FixedSizeSignature3ValueType = FixedSizeSignature<ValueType, 1, 3, 4>;

#[cfg(feature = "unittests")]
pub type FixedSizeSignature0ValueType2 = FixedSizeSignature<ValueType, 2, 0, 2>;

#[cfg(feature = "unittests")]
pub type FixedSizeSignature0ValueType3 = FixedSizeSignature<ValueType, 3, 0, 3>;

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
            initializer_list::<T> { __begin: &[return_types] as *const [T; 1] as *const T, __size: 1 }.begin(),
            &raw const (*this).reps as *const T,
        );
    }
}

impl<T: Copy, const NUM_RETURNS: usize> FixedSizeSignature<T, NUM_RETURNS, 0, NUM_RETURNS> {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params_2<const N: usize>(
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
            initializer_list::<T> {
                __begin: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5, param_types_6]
                    as *const [T; 6] as *const T,
                __size: 6,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_3<const N: usize>(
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
            initializer_list::<T> {
                __begin: &[param_types, param_types_2, param_types_3] as *const [T; 3] as *const T,
                __size: 3,
            }
            .begin(),
        );
    }
}

impl<T: Copy> FixedSizeSignature<T, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_4(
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
            initializer_list::<T> { __begin: &[param_types, param_types_2] as *const [T; 2] as *const T, __size: 2 }
                .begin(),
        );
    }

    #[inline]
    pub unsafe fn params(ret: *mut FixedSizeSignature<T, 1, 1, 2>, this: *const Self, param_types: T)
    where
        FixedSizeSignature<T, 1, 1, 2>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 1, 2> as Construct<T>>::construct(
            ret,
            &raw const (*this).reps as *const T,
            initializer_list::<T> { __begin: &[param_types] as *const [T; 1] as *const T, __size: 1 }.begin(),
        );
    }
}

#[cfg(feature = "v8")]
impl<const NUM_RETURNS: usize> FixedSizeSignature<ValueKind, NUM_RETURNS, 0, NUM_RETURNS> {
    #[inline]
    pub unsafe fn params_value_kind_value_kind<const N: usize>(
        ret: *mut FixedSizeSignature<ValueKind, NUM_RETURNS, 4, N>,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        FixedSizeSignature::<ValueKind, NUM_RETURNS, 4, N>::construct_value_kind(
            ret,
            &raw const (*this).reps as *const ValueKind,
            initializer_list::<ValueKind> {
                __begin: &[param_types, param_types_2, param_types_3, param_types_4] as *const [ValueKind; 4]
                    as *const ValueKind,
                __size: 4,
            }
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
        T: scope::New,
    {
        *(this as *mut Signature<T>) = Signature::<T>::new(NUM_RETURNS, NUM_PARAMS, &raw mut (*this).reps as *const T);
        rt::construct_array(&raw mut (*this).reps as *mut T, rt::len(&raw const (*this).reps), |e_1| {
            *e_1 = <T as scope::New>::new()
        });
        copy::<*const T, *mut T, *const T>(returns, returns.add(NUM_RETURNS), &raw mut (*this).reps as *mut T);
        copy::<*const T, *mut T, *const T>(
            params,
            params.add(NUM_PARAMS),
            (&raw mut (*this).reps as *mut T).add(NUM_RETURNS),
        );
    }
}

#[cfg(feature = "v8")]
impl<const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize>
    FixedSizeSignature<ValueKind, NUM_RETURNS, NUM_PARAMS, N>
{
    #[inline]
    pub unsafe fn construct_value_kind(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature<ValueKind>) =
            Signature::<ValueKind>::new(NUM_RETURNS, NUM_PARAMS, &raw mut (*this).reps as *const ValueKind);
        copy_ptr::<*const ValueKind, ValueKind>(
            returns,
            returns.add(NUM_RETURNS),
            &raw mut (*this).reps as *mut ValueKind,
        );
        copy_ptr::<*const ValueKind, ValueKind>(
            params,
            params.add(NUM_PARAMS),
            (&raw mut (*this).reps as *mut ValueKind).add(NUM_RETURNS),
        );
    }
}

#[cfg(feature = "tests")]
pub trait Params<ParamTypes0>: Sized {
    unsafe fn params(
        ret: *mut FixedSizeSignature1ValueType1,
        this: *const FixedSizeSignature0ValueType1,
        param_types: ParamTypes0,
    );
}

#[cfg(feature = "tests")]
impl Params<IndependentHeapType> for FixedSizeSignature0ValueType1 {
    #[inline(always)]
    unsafe fn params(ret: *mut FixedSizeSignature1ValueType1, this: *const Self, param_types: IndependentHeapType) {
        FixedSizeSignature0ValueType1::params_1_independent_heap_type(ret, this, param_types)
    }
}

#[cfg(feature = "tests")]
impl Params<IndependentValueType> for FixedSizeSignature0ValueType1 {
    #[inline(always)]
    unsafe fn params(ret: *mut FixedSizeSignature1ValueType1, this: *const Self, param_types: IndependentValueType) {
        FixedSizeSignature0ValueType1::params_1_independent_value_type(ret, this, param_types)
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, returns: *const T, params: *const T);
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize, const K: usize> Construct<MachineType>
    for FixedSizeSignature<MachineType, N, M, K>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        FixedSizeSignature::<MachineType, N, M, K>::construct(this, returns, params)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize, const K: usize> Construct<ValueType> for FixedSizeSignature<ValueType, N, M, K> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        FixedSizeSignature::<ValueType, N, M, K>::construct(this, returns, params)
    }
}

#[cfg(feature = "v8")]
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

impl<T: Copy> FixedSizeSignature0<T> {
    /// Add return types.
    #[inline]
    pub unsafe fn returns(ret: *mut FixedSizeSignature<T, 1, 0, 1>, return_types: T)
    where
        FixedSizeSignature<T, 1, 0, 1>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 0, 1> as Construct<T>>::construct(
            ret,
            initializer_list::<T> { __begin: &[return_types] as *const [T; 1] as *const T, __size: 1 }.begin(),
            std::ptr::null::<T>(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_2(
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
            std::ptr::null::<T>(),
            initializer_list::<T> {
                __begin: &[param_types, param_types_2, param_types_3, param_types_4] as *const [T; 4] as *const T,
                __size: 4,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn params_3(ret: *mut FixedSizeSignature<T, 0, 2, 2>, param_types: T, param_types_2: T)
    where
        FixedSizeSignature<T, 0, 2, 2>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 2, 2> as Construct<T>>::construct(
            ret,
            std::ptr::null::<T>(),
            initializer_list::<T> { __begin: &[param_types, param_types_2] as *const [T; 2] as *const T, __size: 2 }
                .begin(),
        );
    }

    #[inline]
    pub unsafe fn params(ret: *mut FixedSizeSignature<T, 0, 1, 1>, param_types: T)
    where
        FixedSizeSignature<T, 0, 1, 1>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 1, 1> as Construct<T>>::construct(
            ret,
            std::ptr::null::<T>(),
            initializer_list::<T> { __begin: &[param_types] as *const [T; 1] as *const T, __size: 1 }.begin(),
        );
    }
}

#[cfg(feature = "tests")]
pub trait Params_2<ParamTypes0>: Sized {
    unsafe fn params(ret: *mut FixedSizeSignature1ValueType0, param_types: ParamTypes0);
}

#[cfg(feature = "unittests")]
impl Params_2<IndependentHeapType> for FixedSizeSignature0<ValueType> {
    #[inline(always)]
    unsafe fn params(ret: *mut FixedSizeSignature1ValueType0, param_types: IndependentHeapType) {
        FixedSizeSignature0::<ValueType>::params_0_independent_heap_type(ret, param_types)
    }
}

#[cfg(feature = "tests")]
impl Params_2<IndependentValueType> for FixedSizeSignature0<ValueType> {
    #[inline(always)]
    unsafe fn params(ret: *mut FixedSizeSignature1ValueType0, param_types: IndependentValueType) {
        FixedSizeSignature0::<ValueType>::params_0_independent_value_type(ret, param_types)
    }
}
