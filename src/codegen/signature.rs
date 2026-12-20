// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::lib::__algorithm::copy::{__Cr_copy_T_T_T_128_ab743, __Cr_copy_T_T_T_128_abaf9};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::copies::lib::__algorithm::equal::equal_abf0;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder<SigT, T> {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub rcursor_: usize,
    pub pcursor_: usize,
    pub sig_: *mut SigT,
    pub buffer_: *mut T,
}

pub type SignatureBuilder_8166 = SignatureBuilder<Signature<LinkageLocation>, LinkageLocation>;

pub type SignatureBuilder_d60a = SignatureBuilder<Signature<u8>, MachineRepresentation>;

pub type SignatureBuilder_MachineSignature_MachineType = SignatureBuilder<Signature<MachineType>, MachineType>;

pub type SignatureBuilder_FunctionSig_ValueType = SignatureBuilder<Signature<ValueType>, ValueType>;

impl<T: Copy> SignatureBuilder<Signature<T>, T> {
    #[inline]
    pub unsafe fn new(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<Signature<T>>(),
            buffer_: std::ptr::null_mut::<T>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<T>>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<Signature<T>>() + size_of::<Signature<T>>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = Zone::Allocate(storage, allocated_bytes);
        let rep_buffer = (memory as *mut u8).add(size_of::<Signature<T>>()).add(padding);
        this.buffer_ = rep_buffer as *mut T;
        this.sig_ =
            rt::new_at(memory as *mut Signature<T>, Signature::<T>::new(return_count, parameter_count, this.buffer_));
        this
    }

    #[inline]
    pub unsafe fn new_WasmModuleSignatureStorage_ptr(
        storage: *mut WasmModuleSignatureStorage,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<Signature<T>>(),
            buffer_: std::ptr::null_mut::<T>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<T>>() % align_of::<T>();
        let allocated_bytes: usize = (size_of::<Signature<T>>() + size_of::<Signature<T>>() % align_of::<T>())
            .wrapping_add(size_of::<T>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = WasmModuleSignatureStorage::Allocate(storage, allocated_bytes, align_of::<Signature<T>>())
            as *mut rt::c_void;
        let rep_buffer = (memory as *mut u8).add(size_of::<Signature<T>>()).add(padding);
        this.buffer_ = rep_buffer as *mut T;
        this.sig_ =
            rt::new_at(memory as *mut Signature<T>, Signature::<T>::new(return_count, parameter_count, this.buffer_));
        this
    }
}

impl SignatureBuilder_d60a {
    #[inline]
    pub unsafe fn internal_new_Zone_Zone_ptr_usize_usize_24_466b9(
        storage: *mut Zone,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<Signature<u8>>(),
            buffer_: std::ptr::null_mut::<MachineRepresentation>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature<u8>>() % align_of::<MachineRepresentation>();
        let allocated_bytes: usize = (size_of::<Signature<u8>>()
            + size_of::<Signature<u8>>() % align_of::<MachineRepresentation>())
        .wrapping_add(size_of::<MachineRepresentation>() * return_count.wrapping_add(parameter_count));
        let memory = Zone::Allocate(storage, allocated_bytes);
        let rep_buffer = (memory as *mut u8).add(size_of::<Signature<u8>>()).add(padding);
        this.buffer_ = rep_buffer as *mut MachineRepresentation;
        this.sig_ =
            rt::new_at(memory as *mut Signature<u8>, Signature::<u8>::new(return_count, parameter_count, this.buffer_));
        this
    }
}

impl SignatureBuilder<CanonicalSig, CanonicalValueType> {
    #[inline]
    pub unsafe fn internal_new_Zone_Zone_ptr_usize_usize_24_022aa(
        storage: *mut Zone,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<CanonicalSig>(),
            buffer_: std::ptr::null_mut::<CanonicalValueType>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<CanonicalSig>() % align_of::<CanonicalValueType>();
        let allocated_bytes: usize = (size_of::<CanonicalSig>()
            + size_of::<CanonicalSig>() % align_of::<CanonicalValueType>())
        .wrapping_add(size_of::<CanonicalValueType>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory = Zone::Allocate(storage, allocated_bytes);
        let rep_buffer = (memory as *mut u8).add(size_of::<CanonicalSig>()).add(padding);
        this.buffer_ = rep_buffer as *mut CanonicalValueType;
        this.sig_ =
            rt::new_at(memory as *mut CanonicalSig, CanonicalSig::new(return_count, parameter_count, this.buffer_));
        this
    }
}

impl SignatureBuilder_8166 {
    #[inline]
    pub unsafe fn AddReturn_LinkageLocation(this: *mut Self, val: LinkageLocation) {
        LinkageLocation::op_assign(
            (*this).buffer_.add({
                let v_1 = (*this).rcursor_;
                (*this).rcursor_ = v_1.wrapping_add(1);
                v_1
            }),
            &raw const val,
        );
    }

    #[inline]
    pub unsafe fn AddReturnAt(this: *mut Self, index: usize, val: LinkageLocation) {
        LinkageLocation::op_assign((*this).buffer_.add(index), &raw const val);
        (*this).rcursor_ = (*this).rcursor_.max(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn AddParam_LinkageLocation(this: *mut Self, val: LinkageLocation) {
        LinkageLocation::op_assign(
            (*this).buffer_.add((*this).return_count_.wrapping_add({
                let v_1 = (*this).pcursor_;
                (*this).pcursor_ = v_1.wrapping_add(1);
                v_1
            })),
            &raw const val,
        );
    }

    #[inline]
    pub unsafe fn AddParamAt(this: *mut Self, index: usize, val: LinkageLocation) {
        LinkageLocation::op_assign((*this).buffer_.add((*this).return_count_.wrapping_add(index)), &raw const val);
        (*this).pcursor_ = (*this).pcursor_.max(index.wrapping_add(1));
    }
}

impl<SigT: Copy, T: Copy> SignatureBuilder<SigT, T> {
    #[inline]
    pub unsafe fn AddReturn(this: *mut Self, val: T) {
        *(*this).buffer_.add({
            let v_1 = (*this).rcursor_;
            (*this).rcursor_ = v_1.wrapping_add(1);
            v_1
        }) = val;
    }

    #[inline]
    pub unsafe fn AddParam(this: *mut Self, val: T) {
        *(*this).buffer_.add((*this).return_count_.wrapping_add({
            let v_1 = (*this).pcursor_;
            (*this).pcursor_ = v_1.wrapping_add(1);
            v_1
        })) = val;
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut SigT { (*this).sig_ }
}

/// Describes the inputs and outputs of a function or call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature<T> {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const T,
}

impl<T: Copy> Signature<T> {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const T) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }

    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { (*this).return_count_ }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn GetParam(this: *const Self, index: usize) -> T {
        // If heap memory is corrupted, we may get confused about the number of
        // parameters during compilation. These SBXCHECKs defend against that.
        let _cmp = CmpLTImpl_usize_usize(index, (*this).parameter_count_);
        rt::check!(_cmp, V8_Fatal, c"index < parameter_count_");
        *(*this).reps_.add((*this).return_count_.wrapping_add(index))
    }

    #[inline]
    pub unsafe fn GetReturn(this: *const Self, index: usize) -> T {
        let _cmp = CmpLTImpl_usize_usize(index, (*this).return_count_);
        rt::check!(_cmp, V8_Fatal, c"index < return_count_");
        *(*this).reps_.add(index)
    }

    /// Iteration support.
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> base_Vector_d161b<T> {
        base_Vector_d161b::<T>::new_T_usize((*this).reps_.add((*this).return_count_), (*this).parameter_count_)
    }

    #[inline]
    pub unsafe fn returns(this: *const Self) -> base_Vector_d161b<T> {
        base_Vector_d161b::<T>::new_T_usize((*this).reps_, (*this).return_count_)
    }

    #[inline]
    pub unsafe fn all(this: *const Self) -> base_Vector_d161b<T> {
        base_Vector_d161b::<T>::new_T_usize((*this).reps_, (*this).return_count_.wrapping_add((*this).parameter_count_))
    }
}

impl Signature<ValueType> {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if this == other {
            return true;
        }
        if Self::parameter_count(this) != Self::parameter_count(other) {
            return false;
        }
        if Self::return_count(this) != Self::return_count(other) {
            return false;
        }
        equal_abf0(Self::all(this).begin(), Self::all(this).end(), Self::all(other).begin())
    }
}

pub unsafe fn hash_value_ValueType(sig: *const Signature<ValueType>) -> usize {
    // Hash over all contained representations, plus the parameter count to
    // differentiate signatures with the same representation array but different
    // parameter/return count.
    (*Hasher::AddRange_Vector_const_ValueType(
        Hasher::Add_usize(&mut Hasher::new(), Signature::<ValueType>::parameter_count(sig)),
        Signature::<ValueType>::all(sig),
    ))
    .hash()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixedSizeSignature_4f20b<T, const kNumReturns: usize, const kNumParams: usize, const N: usize> {
    pub base: Signature<T>,
    pub reps_: [T; N],
}

pub type FixedSizeSignature_MachineType_0_2 = internal_FixedSizeSignature_4f20b<MachineType, 0, 2, 2>;

pub type FixedSizeSignature_MachineType_0_4 = internal_FixedSizeSignature_4f20b<MachineType, 0, 4, 4>;

pub type FixedSizeSignature_MachineType_1 = internal_FixedSizeSignature_4f20b<MachineType, 1, 0, 1>;

pub type FixedSizeSignature_MachineType_1_1 = internal_FixedSizeSignature_4f20b<MachineType, 1, 1, 2>;

pub type FixedSizeSignature_MachineType_1_2 = internal_FixedSizeSignature_4f20b<MachineType, 1, 2, 3>;

pub type FixedSizeSignature_MachineType_1_3 = internal_FixedSizeSignature_4f20b<MachineType, 1, 3, 4>;

pub type FixedSizeSignature_MachineType_1_6 = internal_FixedSizeSignature_4f20b<MachineType, 1, 6, 7>;

pub type FixedSizeSignature_ValueKind_0_1 = internal_FixedSizeSignature_4f20b<ValueKind, 0, 1, 1>;

pub type FixedSizeSignature_ValueKind_0_2 = internal_FixedSizeSignature_4f20b<ValueKind, 0, 2, 2>;

pub type FixedSizeSignature_ValueKind_0_3 = internal_FixedSizeSignature_4f20b<ValueKind, 0, 3, 3>;

pub type FixedSizeSignature_ValueKind_0_4 = internal_FixedSizeSignature_4f20b<ValueKind, 0, 4, 4>;

pub type FixedSizeSignature_ValueKind_0_5 = internal_FixedSizeSignature_4f20b<ValueKind, 0, 5, 5>;

pub type FixedSizeSignature_ValueKind_0_6 = internal_FixedSizeSignature_4f20b<ValueKind, 0, 6, 6>;

pub type FixedSizeSignature_ValueKind_1 = internal_FixedSizeSignature_4f20b<ValueKind, 1, 0, 1>;

pub type FixedSizeSignature_ValueKind_1_1 = internal_FixedSizeSignature_4f20b<ValueKind, 1, 1, 2>;

pub type FixedSizeSignature_ValueKind_1_2 = internal_FixedSizeSignature_4f20b<ValueKind, 1, 2, 3>;

pub type FixedSizeSignature_ValueKind_1_3 = internal_FixedSizeSignature_4f20b<ValueKind, 1, 3, 4>;

pub type FixedSizeSignature_ValueKind_1_4 = internal_FixedSizeSignature_4f20b<ValueKind, 1, 4, 5>;

pub type FixedSizeSignature_ValueKind_1_5 = internal_FixedSizeSignature_4f20b<ValueKind, 1, 5, 6>;

pub type FixedSizeSignature_ValueKind_2 = internal_FixedSizeSignature_4f20b<ValueKind, 2, 0, 2>;

pub type FixedSizeSignature_ValueKind_2_3 = internal_FixedSizeSignature_4f20b<ValueKind, 2, 3, 5>;

pub type FixedSizeSignature_ValueKind_2_4 = internal_FixedSizeSignature_4f20b<ValueKind, 2, 4, 6>;

pub type FixedSizeSignature_ValueKind_2_6 = internal_FixedSizeSignature_4f20b<ValueKind, 2, 6, 8>;

pub type FixedSizeSignature_ValueType_0_1 = internal_FixedSizeSignature_4f20b<ValueType, 0, 1, 1>;

pub type FixedSizeSignature_ValueType_0_2 = internal_FixedSizeSignature_4f20b<ValueType, 0, 2, 2>;

pub type FixedSizeSignature_ValueType_1 = internal_FixedSizeSignature_4f20b<ValueType, 1, 0, 1>;

pub type FixedSizeSignature_ValueType_1_1 = internal_FixedSizeSignature_4f20b<ValueType, 1, 1, 2>;

pub type FixedSizeSignature_ValueType_1_2 = internal_FixedSizeSignature_4f20b<ValueType, 1, 2, 3>;

pub type FixedSizeSignature_ValueType_1_3 = internal_FixedSizeSignature_4f20b<ValueType, 1, 3, 4>;

pub type FixedSizeSignature_ValueType_2 = internal_FixedSizeSignature_4f20b<ValueType, 2, 0, 2>;

pub type FixedSizeSignature_ValueType_3 = internal_FixedSizeSignature_4f20b<ValueType, 3, 0, 3>;

impl FixedSizeSignature_ValueKind_0_5 {
    /// Add return types to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn Returns_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_1_5,
        this: *const Self,
        return_types: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_5::ctor(
            ret,
            initializer_list::<u8> {
                __begin_: &[return_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
            &raw const (*this).reps_ as *const ValueKind,
        );
    }
}

impl FixedSizeSignature_MachineType_1 {
    /// Add parameters to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn Params_MachineType_70d7(
        ret: *mut FixedSizeSignature_MachineType_1_6,
        this: *const Self,
        param_types: MachineType,
        param_types_2: MachineType,
        param_types_3: MachineType,
        param_types_4: MachineType,
        param_types_5: MachineType,
        param_types_6: MachineType,
    ) {
        FixedSizeSignature_MachineType_1_6::ctor_MachineType_ptr(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list::<MachineType> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5, param_types_6]
                    as *const [MachineType; 6] as *const MachineType,
                __size_: 6,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_MachineType_472a(
        ret: *mut FixedSizeSignature_MachineType_1_3,
        this: *const Self,
        param_types: MachineType,
        param_types_2: MachineType,
        param_types_3: MachineType,
    ) {
        FixedSizeSignature_MachineType_1_3::ctor_MachineType_ptr(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list::<MachineType> {
                __begin_: &[param_types, param_types_2, param_types_3] as *const [MachineType; 3] as *const MachineType,
                __size_: 3,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_MachineType_MachineType(
        ret: *mut FixedSizeSignature_MachineType_1_2,
        this: *const Self,
        param_types: MachineType,
        param_types_2: MachineType,
    ) {
        FixedSizeSignature_MachineType_1_2::ctor_MachineType_ptr(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list::<MachineType> {
                __begin_: &[param_types, param_types_2] as *const [MachineType; 2] as *const MachineType,
                __size_: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_MachineType(
        ret: *mut FixedSizeSignature_MachineType_1_1,
        this: *const Self,
        param_types: MachineType,
    ) {
        FixedSizeSignature_MachineType_1_1::ctor_MachineType_ptr(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list::<MachineType> {
                __begin_: &[param_types] as *const [MachineType; 1] as *const MachineType,
                __size_: 1,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature_ValueKind_1 {
    #[inline]
    pub unsafe fn Params_ValueKind_8832(
        ret: *mut FixedSizeSignature_ValueKind_1_5,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_5::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5]
                    as *const [ValueKind; 5] as *const ValueKind,
                __size_: 5,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_1_2,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_2::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2] as *const [ValueKind; 2] as *const ValueKind,
                __size_: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind_const_188(
        ret: *mut FixedSizeSignature_ValueKind_1_1,
        this: *const Self,
        param_types: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_1::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list::<u8> {
                __begin_: &[param_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
        );
    }
}

impl<const kNumReturns: usize> internal_FixedSizeSignature_4f20b<ValueKind, kNumReturns, 0, kNumReturns> {
    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind_ValueKind_ValueKind_const_1<const N: usize>(
        ret: *mut internal_FixedSizeSignature_4f20b<ValueKind, kNumReturns, 4, N>,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        internal_FixedSizeSignature_4f20b::<ValueKind, kNumReturns, 4, N>::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4] as *const [ValueKind; 4]
                    as *const ValueKind,
                __size_: 4,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind_ValueKind_const_188<const N: usize>(
        ret: *mut internal_FixedSizeSignature_4f20b<ValueKind, kNumReturns, 3, N>,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        internal_FixedSizeSignature_4f20b::<ValueKind, kNumReturns, 3, N>::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3] as *const [ValueKind; 3] as *const ValueKind,
                __size_: 3,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature_ValueKind_2 {
    #[inline]
    pub unsafe fn Params_ValueKind_5813(
        ret: *mut FixedSizeSignature_ValueKind_2_6,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
        param_types_6: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_2_6::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5, param_types_6]
                    as *const [ValueKind; 6] as *const ValueKind,
                __size_: 6,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature_ValueType_1 {
    #[inline]
    pub unsafe fn Params_3008(
        ret: *mut FixedSizeSignature_ValueType_1_3,
        this: *const Self,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_1_3::ctor_ValueType_ptr(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list::<ValueType> {
                __begin_: &[param_types.to_ValueType(), param_types_2.to_ValueType(), param_types_3.to_ValueType()]
                    as *const [ValueType; 3] as *const ValueType,
                __size_: 3,
            }
            .begin(),
        );
    }
}

impl<const kNumReturns: usize, const kNumParams: usize, const N: usize>
    internal_FixedSizeSignature_4f20b<MachineType, kNumReturns, kNumParams, N>
{
    #[inline]
    pub unsafe fn ctor_MachineType_ptr(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut Signature<MachineType>) =
            Signature::<MachineType>::new(kNumReturns, kNumParams, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, rt::len(&raw const (*this).reps_), |e_1| {
            *e_1 = MachineType::new()
        });
        __Cr_copy_T_T_T_128_abaf9::<MachineType>(
            returns,
            returns.add(kNumReturns),
            &raw mut (*this).reps_ as *mut MachineType,
        );
        __Cr_copy_T_T_T_128_abaf9::<MachineType>(
            params,
            params.add(kNumParams),
            (&raw mut (*this).reps_ as *mut MachineType).add(kNumReturns),
        );
    }
}

impl<const kNumReturns: usize, const kNumParams: usize, const N: usize>
    internal_FixedSizeSignature_4f20b<ValueKind, kNumReturns, kNumParams, N>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature<u8>) =
            Signature::<u8>::new(kNumReturns, kNumParams, &raw mut (*this).reps_ as *const ValueKind);
        __Cr_copy_T_T_T_128_ab743::<ValueKind>(
            returns,
            returns.add(kNumReturns),
            &raw mut (*this).reps_ as *mut ValueKind,
        );
        __Cr_copy_T_T_T_128_ab743::<ValueKind>(
            params,
            params.add(kNumParams),
            (&raw mut (*this).reps_ as *mut ValueKind).add(kNumReturns),
        );
    }
}

impl<const kNumReturns: usize, const kNumParams: usize, const N: usize>
    internal_FixedSizeSignature_4f20b<ValueType, kNumReturns, kNumParams, N>
{
    #[inline]
    pub unsafe fn ctor_ValueType_ptr(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut Signature<ValueType>) =
            Signature::<ValueType>::new(kNumReturns, kNumParams, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, rt::len(&raw const (*this).reps_), |e_1| {
            *e_1 = ValueType::new()
        });
        __Cr_copy_T_T_T_128_abaf9::<ValueType>(
            returns,
            returns.add(kNumReturns),
            &raw mut (*this).reps_ as *mut ValueType,
        );
        __Cr_copy_T_T_T_128_abaf9::<ValueType>(
            params,
            params.add(kNumParams),
            (&raw mut (*this).reps_ as *mut ValueType).add(kNumReturns),
        );
    }
}

/// Specialization for zero-sized signatures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixedSizeSignature_bf14f<T> {
    pub base: Signature<T>,
}

impl internal_FixedSizeSignature_bf14f<ValueKind> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Signature::<u8>::new(0, 0, std::ptr::null::<ValueKind>()) } }

    /// Add return types.
    #[inline]
    pub unsafe fn Returns_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_2,
        return_types: ValueKind,
        return_types_2: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_2::ctor(
            ret,
            initializer_list::<u8> {
                __begin_: &[return_types, return_types_2] as *const [ValueKind; 2] as *const ValueKind,
                __size_: 2,
            }
            .begin(),
            std::ptr::null::<ValueKind>(),
        );
    }

    #[inline]
    pub unsafe fn Returns_ValueKind(ret: *mut FixedSizeSignature_ValueKind_1, return_types: ValueKind) {
        FixedSizeSignature_ValueKind_1::ctor(
            ret,
            initializer_list::<u8> {
                __begin_: &[return_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueKind>(),
        );
    }

    /// Add parameters.
    #[inline]
    pub unsafe fn Params_ValueKind_4cfd(
        ret: *mut FixedSizeSignature_ValueKind_0_6,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
        param_types_6: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_0_6::ctor(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5, param_types_6]
                    as *const [ValueKind; 6] as *const ValueKind,
                __size_: 6,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_2bf9(
        ret: *mut FixedSizeSignature_ValueKind_0_5,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
        param_types_5: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_0_5::ctor(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5]
                    as *const [ValueKind; 5] as *const ValueKind,
                __size_: 5,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_5cb7(
        ret: *mut FixedSizeSignature_ValueKind_0_4,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_0_4::ctor(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4] as *const [ValueKind; 4]
                    as *const ValueKind,
                __size_: 4,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_0_3,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_0_3::ctor(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2, param_types_3] as *const [ValueKind; 3] as *const ValueKind,
                __size_: 3,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_0_2,
        param_types: ValueKind,
        param_types_2: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_0_2::ctor(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<u8> {
                __begin_: &[param_types, param_types_2] as *const [ValueKind; 2] as *const ValueKind,
                __size_: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind(ret: *mut FixedSizeSignature_ValueKind_0_1, param_types: ValueKind) {
        FixedSizeSignature_ValueKind_0_1::ctor(
            ret,
            std::ptr::null::<ValueKind>(),
            initializer_list::<u8> {
                __begin_: &[param_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
        );
    }
}

impl internal_FixedSizeSignature_bf14f<MachineType> {
    #[inline]
    pub unsafe fn Returns_MachineType(ret: *mut FixedSizeSignature_MachineType_1, return_types: MachineType) {
        FixedSizeSignature_MachineType_1::ctor_MachineType_ptr(
            ret,
            initializer_list::<MachineType> {
                __begin_: &[return_types] as *const [MachineType; 1] as *const MachineType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<MachineType>(),
        );
    }

    #[inline]
    pub unsafe fn Params_MachineType_91b1(
        ret: *mut FixedSizeSignature_MachineType_0_4,
        param_types: MachineType,
        param_types_2: MachineType,
        param_types_3: MachineType,
        param_types_4: MachineType,
    ) {
        FixedSizeSignature_MachineType_0_4::ctor_MachineType_ptr(
            ret,
            std::ptr::null::<MachineType>(),
            initializer_list::<MachineType> {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4] as *const [MachineType; 4]
                    as *const MachineType,
                __size_: 4,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_MachineType_MachineType(
        ret: *mut FixedSizeSignature_MachineType_0_2,
        param_types: MachineType,
        param_types_2: MachineType,
    ) {
        FixedSizeSignature_MachineType_0_2::ctor_MachineType_ptr(
            ret,
            std::ptr::null::<MachineType>(),
            initializer_list::<MachineType> {
                __begin_: &[param_types, param_types_2] as *const [MachineType; 2] as *const MachineType,
                __size_: 2,
            }
            .begin(),
        );
    }
}

impl internal_FixedSizeSignature_bf14f<ValueType> {
    #[inline]
    pub unsafe fn Returns_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_1,
        return_types: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_1::ctor_ValueType_ptr(
            ret,
            initializer_list::<ValueType> {
                __begin_: &[return_types.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    #[inline]
    pub unsafe fn Returns_ValueType(ret: *mut FixedSizeSignature_ValueType_1, return_types: ValueType) {
        FixedSizeSignature_ValueType_1::ctor_ValueType_ptr(
            ret,
            initializer_list::<ValueType> {
                __begin_: &[return_types] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }
}
