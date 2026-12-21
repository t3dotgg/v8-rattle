// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::include::v8_maybe;
use crate::lib::algorithm::copy;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::hashing::{HashValue, Hasher};
use crate::src::base::vector::Vector;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::lib::algorithm::equal_value_type;
use crate::src::sandbox::check::sbxcheck_lt;
use crate::src::wasm::value_type::{IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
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
    pub sig: Ptr<SigT>,
    pub buffer: Ptr<T>,
}

impl<SigT: Copy, T: Copy> SignatureBuilder<SigT, T> {
    #[inline]
    pub unsafe fn new(storage: Ptr<Zone>, return_count: usize, parameter_count: usize) -> Self
    where
        SigT: New<T>,
    {
        let mut this =
            Self { return_count, parameter_count, rcursor: 0, pcursor: 0, sig: Ptr::null(), buffer: Ptr::null() };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<SigT>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<SigT>() + size_of::<SigT>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = storage.allocate(allocated_bytes);
        let rep_buffer = memory.cast::<u8>().add(size_of::<SigT>()).add(padding);
        // DCHECK(is_aligned(reinterpret_cast<uintptr_t>(rep_buffer), alignof(T)));
        this.buffer = rep_buffer.cast();
        this.sig = rt::new_at(memory.cast::<SigT>(), <SigT as New<T>>::new(return_count, parameter_count, this.buffer));
        this
    }

    #[inline]
    pub unsafe fn add_return(&self, val: T) {
        // DCHECK_LT(rcursor, return_count);
        *self
            .buffer
            .add({
                let v = self.rcursor;
                self.m().rcursor = v.wrapping_add(1);
                v
            })
            .m() = val;
    }

    #[inline]
    pub unsafe fn add_param(&self, val: T) {
        // DCHECK_LT(pcursor, parameter_count);
        *self
            .buffer
            .add(self.return_count.wrapping_add({
                let v = self.pcursor;
                self.m().pcursor = v.wrapping_add(1);
                v
            }))
            .m() = val;
    }

    #[inline]
    // DCHECK_EQ(rcursor, return_count);
    // DCHECK_EQ(pcursor, parameter_count);
    // DCHECK_NOT_NULL(sig);
    pub unsafe fn get(&self) -> Ptr<SigT> { self.sig }
}

impl<T: Copy> SignatureBuilder<Signature<T>, T> {
    #[inline]
    pub unsafe fn new_wasm_module_signature_storage(
        storage: Ptr<WasmModuleSignatureStorage>,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this =
            Self { return_count, parameter_count, rcursor: 0, pcursor: 0, sig: Ptr::null(), buffer: Ptr::null() };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<T>>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<Signature<T>>() + size_of::<Signature<T>>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = storage.allocate(allocated_bytes, align_of::<Signature<T>>()).cast::<rt::c_void>();
        let rep_buffer = memory.cast::<u8>().add(size_of::<Signature<T>>()).add(padding);
        // DCHECK(is_aligned(reinterpret_cast<uintptr_t>(rep_buffer), alignof(T)));
        this.buffer = rep_buffer.cast();
        this.sig =
            rt::new_at(memory.cast::<Signature<T>>(), Signature::new(return_count, parameter_count, this.buffer));
        this
    }
}

impl SignatureBuilder<LocationSignature, LinkageLocation> {
    #[inline]
    pub unsafe fn add_return_location_signature(&self, val: LinkageLocation) {
        // DCHECK_LT(rcursor, return_count);
        self.buffer
            .add({
                let v = self.rcursor;
                self.m().rcursor = v.wrapping_add(1);
                v
            })
            .assign(val.p());
    }

    #[inline]
    pub unsafe fn add_return_at(&self, index: usize, val: LinkageLocation) {
        // DCHECK_LT(index, return_count);
        self.buffer.add(index).assign(val.p());
        self.m().rcursor = self.rcursor.max(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn add_param_location_signature(&self, val: LinkageLocation) {
        // DCHECK_LT(pcursor, parameter_count);
        self.buffer
            .add(self.return_count.wrapping_add({
                let v = self.pcursor;
                self.m().pcursor = v.wrapping_add(1);
                v
            }))
            .assign(val.p());
    }

    #[inline]
    pub unsafe fn add_param_at(&self, index: usize, val: LinkageLocation) {
        // DCHECK_LT(index, parameter_count);
        self.buffer.add(self.return_count.wrapping_add(index)).assign(val.p());
        self.m().pcursor = self.pcursor.max(index.wrapping_add(1));
    }
}

pub trait New<T>: Sized {
    unsafe fn new(return_count: usize, parameter_count: usize, reps: Ptr<T>) -> Self;
}

impl<SigT: Copy, T: Copy> NewWithStorage<Zone> for SignatureBuilder<SigT, T>
where
    SigT: New<T>,
{
    #[inline(always)]
    unsafe fn new(storage: Ptr<Zone>, return_count: usize, parameter_count: usize) -> Self {
        SignatureBuilder::<SigT, T>::new(storage, return_count, parameter_count)
    }
}

impl<T: Copy> NewWithStorage<WasmModuleSignatureStorage> for SignatureBuilder<Signature<T>, T> {
    #[inline(always)]
    unsafe fn new(storage: Ptr<WasmModuleSignatureStorage>, return_count: usize, parameter_count: usize) -> Self {
        SignatureBuilder::<Signature<T>, T>::new_wasm_module_signature_storage(storage, return_count, parameter_count)
    }
}

/// Describes the inputs and outputs of a function or call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature<T> {
    pub return_count: usize,
    pub parameter_count: usize,
    pub reps: Ptr<T>,
}

pub type LocationSignature = Signature<LinkageLocation>;

pub type MachineSignature = Signature<MachineType>;

pub type FunctionSig = Signature<ValueType>;

impl<T: Copy> Signature<T> {
    #[inline]
    // DCHECK_EQ(RETURN_COUNT_OFFSET, offsetof(Signature, return_count));
    // DCHECK_EQ(PARAMETER_COUNT_OFFSET, offsetof(Signature, parameter_count));
    // DCHECK_EQ(REPS_OFFSET, offsetof(Signature, reps));
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: Ptr<T>) -> Self {
        Self { return_count, parameter_count, reps }
    }

    #[inline]
    pub unsafe fn return_count(&self) -> usize { self.return_count }

    #[inline]
    pub unsafe fn parameter_count(&self) -> usize { self.parameter_count }

    #[inline]
    pub unsafe fn get_param(&self, index: usize) -> T {
        // If heap memory is corrupted, we may get confused about the number of
        // parameters during compilation. These SBXCHECKs defend against that.
        sbxcheck_lt!(index, self.parameter_count, c"index < parameter_count_");
        *self.reps.add(self.return_count.wrapping_add(index))
    }

    #[inline]
    pub unsafe fn get_return(&self, index: usize) -> T {
        sbxcheck_lt!(index, self.return_count, c"index < return_count_");
        *self.reps.add(index)
    }

    /// Iteration support.
    #[inline]
    pub unsafe fn parameters(&self) -> Vector<T> {
        Vector::with_data(self.reps.add(self.return_count), self.parameter_count)
    }

    #[inline]
    pub unsafe fn returns(&self) -> Vector<T> { Vector::with_data(self.reps, self.return_count) }

    #[inline]
    pub unsafe fn all(&self) -> Vector<T> {
        Vector::with_data(self.reps, self.return_count.wrapping_add(self.parameter_count))
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.p() == other {
            return true;
        }
        if self.parameter_count() != other.parameter_count() {
            return false;
        }
        if self.return_count() != other.return_count() {
            return false;
        }
        equal_value_type(self.all().begin(), self.all().end(), other.all().begin())
    }

    #[inline]
    pub unsafe fn build<SignatureStorageOrZone: Copy>(
        storage: Ptr<SignatureStorageOrZone>,
        returns: initializer_list<ValueType>,
        params: initializer_list<ValueType>,
    ) -> Ptr<Self>
    where
        SignatureBuilder<Self, ValueType>: NewWithStorage<SignatureStorageOrZone>,
    {
        let builder = <SignatureBuilder<Self, ValueType> as NewWithStorage<SignatureStorageOrZone>>::new(
            storage,
            returns.size(),
            params.size(),
        );
        for ret_ in rt::values(returns.begin(), returns.end()) {
            builder.add_return(ret_);
        }
        for param in rt::values(params.begin(), params.end()) {
            builder.add_param(param);
        }
        builder.get()
    }
}

impl<T: Copy> New<T> for Signature<T> {
    #[inline(always)]
    unsafe fn new(return_count: usize, parameter_count: usize, reps: Ptr<T>) -> Self {
        Signature::<T>::new(return_count, parameter_count, reps)
    }
}

pub trait NewWithStorage<SignatureStorageOrZone>: Sized {
    unsafe fn new(storage: Ptr<SignatureStorageOrZone>, return_count: usize, parameter_count: usize) -> Self;
}

pub unsafe fn hash_value(sig: Ptr<FunctionSig>) -> usize {
    // Hash over all contained representations, plus the parameter count to
    // differentiate signatures with the same representation array but different
    // parameter/return count.
    (*Ptr::to(&mut Hasher::new())).add(sig.parameter_count()).add_range(sig.all()).hash()
}

rt::forward!(Ptr<FunctionSig> as HashValue<ValueType>: hash_value(sig: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature<T, const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize> {
    pub base: Signature<T>,
    pub reps: [T; N],
}

rt::derives!([T: Copy, const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize] FixedSizeSignature<T, NUM_RETURNS, NUM_PARAMS, N>, base: Signature<T>);

impl<T: Copy, const NUM_PARAMS: usize> FixedSizeSignature<T, 0, NUM_PARAMS, NUM_PARAMS> {
    /// Add return types to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn returns<const N: usize>(&self, ret: Ptr<FixedSizeSignature<T, 1, NUM_PARAMS, N>>, return_types: T)
    where
        FixedSizeSignature<T, 1, NUM_PARAMS, N>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, NUM_PARAMS, N> as Construct<T>>::construct(
            &ret,
            initializer_list::of(&[return_types]).begin(),
            self.reps.p().cast(),
        );
    }
}

impl<T: Copy, const NUM_RETURNS: usize> FixedSizeSignature<T, NUM_RETURNS, 0, NUM_RETURNS> {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn params_with_6_param_types<const N: usize>(
        &self,
        ret: Ptr<FixedSizeSignature<T, NUM_RETURNS, 6, N>>,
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
            &ret,
            self.reps.p().cast(),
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
        &self,
        ret: Ptr<FixedSizeSignature<T, NUM_RETURNS, 3, N>>,
        param_types: T,
        param_types_2: T,
        param_types_3: T,
    ) where
        FixedSizeSignature<T, NUM_RETURNS, 3, N>: Construct<T>,
    {
        <FixedSizeSignature<T, NUM_RETURNS, 3, N> as Construct<T>>::construct(
            &ret,
            self.reps.p().cast(),
            initializer_list::of(&[param_types, param_types_2, param_types_3]).begin(),
        );
    }
}

impl<T: Copy> FixedSizeSignature<T, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_with_2_param_types_2(
        &self,
        ret: Ptr<FixedSizeSignature<T, 1, 2, 3>>,
        param_types: T,
        param_types_2: T,
    ) where
        FixedSizeSignature<T, 1, 2, 3>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 2, 3> as Construct<T>>::construct(
            &ret,
            self.reps.p().cast(),
            initializer_list::of(&[param_types, param_types_2]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_param_type_2(&self, ret: Ptr<FixedSizeSignature<T, 1, 1, 2>>, param_types: T)
    where
        FixedSizeSignature<T, 1, 1, 2>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 1, 2> as Construct<T>>::construct(
            &ret,
            self.reps.p().cast(),
            initializer_list::of(&[param_types]).begin(),
        );
    }
}

impl FixedSizeSignature<ValueKind, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_1(
        &self,
        ret: Ptr<FixedSizeSignature<ValueKind, 1, 5, 6>>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        ret.construct_value_kind(
            self.reps.p().cast(),
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4, param_types_5]).begin(),
        );
    }
}

impl<const NUM_RETURNS: usize> FixedSizeSignature<ValueKind, NUM_RETURNS, 0, NUM_RETURNS> {
    #[inline]
    pub unsafe fn params<const N: usize>(
        &self,
        ret: Ptr<FixedSizeSignature<ValueKind, NUM_RETURNS, 4, N>>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        ret.construct_value_kind(
            self.reps.p().cast(),
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4]).begin(),
        );
    }
}

impl FixedSizeSignature<ValueType, 1, 0, 1> {
    #[inline]
    pub unsafe fn params_with_3_param_types(
        &self,
        ret: Ptr<FixedSizeSignature<ValueType, 1, 3, 4>>,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        ret.construct(
            self.reps.p().cast(),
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
    pub unsafe fn construct(&self, returns: Ptr<T>, params: Ptr<T>)
    where
        T: v8_maybe::New,
    {
        *self.p().cast::<Signature<T>>().m() = Signature::new(NUM_RETURNS, NUM_PARAMS, self.reps.p().cast());
        rt::construct_array(self.reps.p().cast::<T>(), rt::len(self.reps.p()), |e_1| {
            *e_1.m() = <T as v8_maybe::New>::new()
        });
        copy::<_, Ptr<T>, T>(returns, returns.add(NUM_RETURNS), self.reps.p().cast());
        copy::<_, _, T>(params, params.add(NUM_PARAMS), self.reps.p().cast::<T>().add(NUM_RETURNS));
    }
}

impl<const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize>
    FixedSizeSignature<ValueKind, NUM_RETURNS, NUM_PARAMS, N>
{
    #[inline]
    pub unsafe fn construct_value_kind(&self, returns: Ptr<ValueKind>, params: Ptr<ValueKind>) {
        *self.p().cast::<Signature<ValueKind>>().m() = Signature::new(NUM_RETURNS, NUM_PARAMS, self.reps.p().cast());
        copy::<_, Ptr<ValueKind>, ValueKind>(returns, returns.add(NUM_RETURNS), self.reps.p().cast());
        copy::<_, _, ValueKind>(params, params.add(NUM_PARAMS), self.reps.p().cast::<ValueKind>().add(NUM_RETURNS));
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(&self, returns: Ptr<T>, params: Ptr<T>);
}

#[cfg(feature = "tests")]
rt::forward!(FixedSizeSignature<ValueType, 1, 0, 1> as Params_2<IndependentHeapType>: params(&self, ret: Ptr<FixedSizeSignature<ValueType, 1, 1, 2>>, param_types: IndependentHeapType) = Self::params_2);
#[cfg(feature = "tests")]
rt::forward!(FixedSizeSignature<ValueType, 1, 0, 1> as Params_2<IndependentValueType>: params(&self, ret: Ptr<FixedSizeSignature<ValueType, 1, 1, 2>>, param_types: IndependentValueType) = Self::params_with_param_type);

impl<const N: usize, const M: usize, const K: usize> Construct<MachineType>
    for FixedSizeSignature<MachineType, N, M, K>
{
    #[inline(always)]
    unsafe fn construct(&self, returns: Ptr<MachineType>, params: Ptr<MachineType>) {
        FixedSizeSignature::<MachineType, N, M, K>::construct(self, returns, params)
    }
}

impl<const N: usize, const M: usize, const K: usize> Construct<ValueType> for FixedSizeSignature<ValueType, N, M, K> {
    #[inline(always)]
    unsafe fn construct(&self, returns: Ptr<ValueType>, params: Ptr<ValueType>) {
        FixedSizeSignature::<ValueType, N, M, K>::construct(self, returns, params)
    }
}

impl<const NUM_RETURNS: usize, const NUM_PARAMS: usize, const N: usize> Construct<ValueKind>
    for FixedSizeSignature<ValueKind, NUM_RETURNS, NUM_PARAMS, N>
{
    #[inline(always)]
    unsafe fn construct(&self, returns: Ptr<ValueKind>, params: Ptr<ValueKind>) {
        FixedSizeSignature::<ValueKind, NUM_RETURNS, NUM_PARAMS, N>::construct_value_kind(self, returns, params)
    }
}

/// Specialization for zero-sized signatures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature0<T> {
    pub base: Signature<T>,
}

rt::derives!([T: Copy] FixedSizeSignature0<T>, base: Signature<T>);

impl FixedSizeSignature0<ValueKind> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Signature::new(0, 0, Ptr::null()) } }

    /// Add return types.
    #[inline]
    pub unsafe fn returns_value_kind(
        ret: Ptr<FixedSizeSignature<ValueKind, 2, 0, 2>>,
        return_types: ValueKind,
        return_types_2: ValueKind,
    ) {
        ret.construct_value_kind(initializer_list::of(&[return_types, return_types_2]).begin(), Ptr::null());
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn params_with_6_param_types(
        ret: Ptr<FixedSizeSignature<ValueKind, 0, 6, 6>>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
        param_types_6: ValueKind,
    ) {
        ret.construct_value_kind(
            Ptr::null(),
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
        ret: Ptr<FixedSizeSignature<ValueKind, 0, 5, 5>>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        ret.construct_value_kind(
            Ptr::null(),
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4, param_types_5]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_3_param_types(
        ret: Ptr<FixedSizeSignature<ValueKind, 0, 3, 3>>,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        ret.construct_value_kind(
            Ptr::null(),
            initializer_list::of(&[param_types, param_types_2, param_types_3]).begin(),
        );
    }
}

impl<T: Copy> FixedSizeSignature0<T> {
    #[inline]
    pub unsafe fn returns(ret: Ptr<FixedSizeSignature<T, 1, 0, 1>>, return_types: T)
    where
        FixedSizeSignature<T, 1, 0, 1>: Construct<T>,
    {
        <FixedSizeSignature<T, 1, 0, 1> as Construct<T>>::construct(
            &ret,
            initializer_list::of(&[return_types]).begin(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn params_with_4_param_types(
        ret: Ptr<FixedSizeSignature<T, 0, 4, 4>>,
        param_types: T,
        param_types_2: T,
        param_types_3: T,
        param_types_4: T,
    ) where
        FixedSizeSignature<T, 0, 4, 4>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 4, 4> as Construct<T>>::construct(
            &ret,
            Ptr::null(),
            initializer_list::of(&[param_types, param_types_2, param_types_3, param_types_4]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_2_param_types(ret: Ptr<FixedSizeSignature<T, 0, 2, 2>>, param_types: T, param_types_2: T)
    where
        FixedSizeSignature<T, 0, 2, 2>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 2, 2> as Construct<T>>::construct(
            &ret,
            Ptr::null(),
            initializer_list::of(&[param_types, param_types_2]).begin(),
        );
    }

    #[inline]
    pub unsafe fn params_with_param_type(ret: Ptr<FixedSizeSignature<T, 0, 1, 1>>, param_types: T)
    where
        FixedSizeSignature<T, 0, 1, 1>: Construct<T>,
    {
        <FixedSizeSignature<T, 0, 1, 1> as Construct<T>>::construct(
            &ret,
            Ptr::null(),
            initializer_list::of(&[param_types]).begin(),
        );
    }
}

impl FixedSizeSignature0<ValueType> {
    #[inline]
    pub unsafe fn returns_with_return_type(
        ret: Ptr<FixedSizeSignature<ValueType, 1, 0, 1>>,
        return_types: IndependentValueType,
    ) {
        ret.construct(initializer_list::of(&[return_types.to_value_type()]).begin(), Ptr::null());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FixedSizeSignature0<ValueType> as Params<IndependentHeapType>: params(ret: Ptr<FixedSizeSignature<ValueType, 0, 1, 1>>, param_types: IndependentHeapType) = Self::params_independent_heap_type);
#[cfg(feature = "tests")]
rt::forward!(FixedSizeSignature0<ValueType> as Params<IndependentValueType>: params(ret: Ptr<FixedSizeSignature<ValueType, 0, 1, 1>>, param_types: IndependentValueType) = Self::params_independent_value_type);
