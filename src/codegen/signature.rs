// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/signature.h

use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::vector::{Vector_const_CanonicalValueType, Vector_const_ValueKind, Vector_const_ValueType};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::copies::lib::__algorithm::copy::{copy_66c2, copy_be2f, copy_f6dd};
use crate::src::copies::lib::__algorithm::equal::equal_abf0;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::copies::lib::initializer_list::{
    initializer_list_MachineType, initializer_list_ValueKind, initializer_list_ValueType,
};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, IndependentValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_module::WasmModuleSignatureStorage;
use crate::src::zone::zone::{Zone, ZoneObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder_8166 {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub rcursor_: usize,
    pub pcursor_: usize,
    pub sig_: *mut LocationSignature,
    pub buffer_: *mut LinkageLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder_d60a {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub rcursor_: usize,
    pub pcursor_: usize,
    pub sig_: *mut Signature_MachineRepresentation,
    pub buffer_: *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder_MachineSignature_MachineType {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub rcursor_: usize,
    pub pcursor_: usize,
    pub sig_: *mut MachineSignature,
    pub buffer_: *mut MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder_FunctionSig_ValueType {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub rcursor_: usize,
    pub pcursor_: usize,
    pub sig_: *mut FunctionSig,
    pub buffer_: *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureBuilder_CanonicalSig_CanonicalValueType {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub rcursor_: usize,
    pub pcursor_: usize,
    pub sig_: *mut CanonicalSig,
    pub buffer_: *mut CanonicalValueType,
}

impl SignatureBuilder_8166 {
    #[inline]
    pub unsafe fn new_Zone(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<LocationSignature>(),
            buffer_: std::ptr::null_mut::<LinkageLocation>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<LocationSignature>() % align_of::<LinkageLocation>();
        let allocated_bytes: usize = size_of::<LocationSignature>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<LinkageLocation>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void = Zone::Allocate_f1c8(storage, allocated_bytes);
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<LocationSignature>()).add(padding);
        this.buffer_ = rep_buffer as *mut LinkageLocation;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<LocationSignature>(), memory) as *mut LocationSignature,
            LocationSignature::new(return_count, parameter_count, this.buffer_),
        );
        this
    }
}

impl SignatureBuilder_d60a {
    #[inline]
    pub unsafe fn new_Zone(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<Signature_MachineRepresentation>(),
            buffer_: std::ptr::null_mut::<MachineRepresentation>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<Signature_MachineRepresentation>() % align_of::<MachineRepresentation>();
        let allocated_bytes: usize = size_of::<Signature_MachineRepresentation>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<MachineRepresentation>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void = Zone::Allocate_3c03(storage, allocated_bytes);
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<Signature_MachineRepresentation>()).add(padding);
        this.buffer_ = rep_buffer as *mut MachineRepresentation;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<Signature_MachineRepresentation>(), memory)
                as *mut Signature_MachineRepresentation,
            Signature_MachineRepresentation::new(return_count, parameter_count, this.buffer_),
        );
        this
    }
}

impl SignatureBuilder_MachineSignature_MachineType {
    #[inline]
    pub unsafe fn new_Zone(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<MachineSignature>(),
            buffer_: std::ptr::null_mut::<MachineType>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<MachineSignature>() % align_of::<MachineType>();
        let allocated_bytes: usize = size_of::<MachineSignature>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<MachineType>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void = Zone::Allocate_0eb7(storage, allocated_bytes);
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<MachineSignature>()).add(padding);
        this.buffer_ = rep_buffer as *mut MachineType;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<MachineSignature>(), memory) as *mut MachineSignature,
            MachineSignature::new(return_count, parameter_count, this.buffer_),
        );
        this
    }

    #[inline]
    pub unsafe fn new_WasmModuleSignatureStorage(
        storage: *mut WasmModuleSignatureStorage,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<MachineSignature>(),
            buffer_: std::ptr::null_mut::<MachineType>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<MachineSignature>() % align_of::<MachineType>();
        let allocated_bytes: usize = size_of::<MachineSignature>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<MachineType>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void =
            WasmModuleSignatureStorage::Allocate(storage, allocated_bytes, align_of::<MachineSignature>())
                as *mut rt::c_void;
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<MachineSignature>()).add(padding);
        this.buffer_ = rep_buffer as *mut MachineType;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<MachineSignature>(), memory) as *mut MachineSignature,
            MachineSignature::new(return_count, parameter_count, this.buffer_),
        );
        this
    }
}

impl SignatureBuilder_FunctionSig_ValueType {
    #[inline]
    pub unsafe fn new_Zone(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<FunctionSig>(),
            buffer_: std::ptr::null_mut::<ValueType>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<FunctionSig>() % align_of::<ValueType>();
        let allocated_bytes: usize = size_of::<FunctionSig>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<ValueType>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void = Zone::Allocate_19ba(storage, allocated_bytes);
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<FunctionSig>()).add(padding);
        this.buffer_ = rep_buffer as *mut ValueType;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<FunctionSig>(), memory) as *mut FunctionSig,
            FunctionSig::new(return_count, parameter_count, this.buffer_),
        );
        this
    }

    #[inline]
    pub unsafe fn new_WasmModuleSignatureStorage(
        storage: *mut WasmModuleSignatureStorage,
        return_count: usize,
        parameter_count: usize,
    ) -> Self {
        let mut this = Self {
            return_count_: return_count,
            parameter_count_: parameter_count,
            rcursor_: 0,
            pcursor_: 0,
            sig_: std::ptr::null_mut::<FunctionSig>(),
            buffer_: std::ptr::null_mut::<ValueType>(),
        };
        // Allocate memory for the signature plus the array backing the
        // signature.
        let padding: usize = size_of::<FunctionSig>() % align_of::<ValueType>();
        let allocated_bytes: usize = size_of::<FunctionSig>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<ValueType>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void =
            WasmModuleSignatureStorage::Allocate(storage, allocated_bytes, align_of::<FunctionSig>())
                as *mut rt::c_void;
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<FunctionSig>()).add(padding);
        this.buffer_ = rep_buffer as *mut ValueType;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<FunctionSig>(), memory) as *mut FunctionSig,
            FunctionSig::new(return_count, parameter_count, this.buffer_),
        );
        this
    }
}

impl SignatureBuilder_CanonicalSig_CanonicalValueType {
    #[inline]
    pub unsafe fn new_Zone(storage: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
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
        let allocated_bytes: usize = size_of::<CanonicalSig>()
            .wrapping_add(padding)
            .wrapping_add(size_of::<CanonicalValueType>().wrapping_mul(return_count.wrapping_add(parameter_count)));
        let memory: *mut rt::c_void = Zone::Allocate_2f70(storage, allocated_bytes);
        let rep_buffer: *mut u8 = (memory as *mut u8).add(size_of::<CanonicalSig>()).add(padding);
        this.buffer_ = rep_buffer as *mut CanonicalValueType;
        this.sig_ = rt::new_at(
            ZoneObject::op_new(size_of::<CanonicalSig>(), memory) as *mut CanonicalSig,
            CanonicalSig::new(return_count, parameter_count, this.buffer_),
        );
        this
    }
}

impl SignatureBuilder_8166 {
    #[inline]
    pub unsafe fn AddReturn(this: *mut Self, val: LinkageLocation) {
        LinkageLocation::op_assign(
            (*this).buffer_.add({
                let v_1 = (*this).rcursor_;
                (*this).rcursor_ = v_1.wrapping_add(1);
                v_1
            }),
            &raw const val,
        );
    }
}

impl SignatureBuilder_d60a {
    #[inline]
    pub unsafe fn AddReturn(this: *mut Self, val: MachineRepresentation) {
        *(*this).buffer_.add({
            let v_1 = (*this).rcursor_;
            (*this).rcursor_ = v_1.wrapping_add(1);
            v_1
        }) = val;
    }
}

impl SignatureBuilder_MachineSignature_MachineType {
    #[inline]
    pub unsafe fn AddReturn(this: *mut Self, val: MachineType) {
        *(*this).buffer_.add({
            let v_1 = (*this).rcursor_;
            (*this).rcursor_ = v_1.wrapping_add(1);
            v_1
        }) = val;
    }
}

impl SignatureBuilder_FunctionSig_ValueType {
    #[inline]
    pub unsafe fn AddReturn(this: *mut Self, val: ValueType) {
        *(*this).buffer_.add({
            let v_1 = (*this).rcursor_;
            (*this).rcursor_ = v_1.wrapping_add(1);
            v_1
        }) = val;
    }
}

impl SignatureBuilder_CanonicalSig_CanonicalValueType {
    #[inline]
    pub unsafe fn AddReturn(this: *mut Self, val: CanonicalValueType) {
        *(*this).buffer_.add({
            let v_1 = (*this).rcursor_;
            (*this).rcursor_ = v_1.wrapping_add(1);
            v_1
        }) = val;
    }
}

impl SignatureBuilder_8166 {
    #[inline]
    pub unsafe fn AddReturnAt(this: *mut Self, index: usize, val: LinkageLocation) {
        LinkageLocation::op_assign((*this).buffer_.add(index), &raw const val);
        (*this).rcursor_ = (*this).rcursor_.max(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn AddParam(this: *mut Self, val: LinkageLocation) {
        LinkageLocation::op_assign(
            (*this).buffer_.add((*this).return_count_.wrapping_add({
                let v_1 = (*this).pcursor_;
                (*this).pcursor_ = v_1.wrapping_add(1);
                v_1
            })),
            &raw const val,
        );
    }
}

impl SignatureBuilder_d60a {
    #[inline]
    pub unsafe fn AddParam(this: *mut Self, val: MachineRepresentation) {
        *(*this).buffer_.add((*this).return_count_.wrapping_add({
            let v_1 = (*this).pcursor_;
            (*this).pcursor_ = v_1.wrapping_add(1);
            v_1
        })) = val;
    }
}

impl SignatureBuilder_MachineSignature_MachineType {
    #[inline]
    pub unsafe fn AddParam(this: *mut Self, val: MachineType) {
        *(*this).buffer_.add((*this).return_count_.wrapping_add({
            let v_1 = (*this).pcursor_;
            (*this).pcursor_ = v_1.wrapping_add(1);
            v_1
        })) = val;
    }
}

impl SignatureBuilder_FunctionSig_ValueType {
    #[inline]
    pub unsafe fn AddParam(this: *mut Self, val: ValueType) {
        *(*this).buffer_.add((*this).return_count_.wrapping_add({
            let v_1 = (*this).pcursor_;
            (*this).pcursor_ = v_1.wrapping_add(1);
            v_1
        })) = val;
    }
}

impl SignatureBuilder_CanonicalSig_CanonicalValueType {
    #[inline]
    pub unsafe fn AddParam(this: *mut Self, val: CanonicalValueType) {
        *(*this).buffer_.add((*this).return_count_.wrapping_add({
            let v_1 = (*this).pcursor_;
            (*this).pcursor_ = v_1.wrapping_add(1);
            v_1
        })) = val;
    }
}

impl SignatureBuilder_8166 {
    #[inline]
    pub unsafe fn AddParamAt(this: *mut Self, index: usize, val: LinkageLocation) {
        LinkageLocation::op_assign((*this).buffer_.add((*this).return_count_.wrapping_add(index)), &raw const val);
        (*this).pcursor_ = (*this).pcursor_.max(index.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut LocationSignature { (*this).sig_ }
}

impl SignatureBuilder_d60a {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Signature_MachineRepresentation { (*this).sig_ }
}

impl SignatureBuilder_MachineSignature_MachineType {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut MachineSignature { (*this).sig_ }
}

impl SignatureBuilder_FunctionSig_ValueType {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut FunctionSig { (*this).sig_ }
}

impl SignatureBuilder_CanonicalSig_CanonicalValueType {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut CanonicalSig { (*this).sig_ }
}

// Describes the inputs and outputs of a function or call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationSignature {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const LinkageLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature_MachineRepresentation {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineSignature {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature_CanonicalValueType {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const CanonicalValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature_ValueKind {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const ValueKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionSig {
    pub return_count_: usize,
    pub parameter_count_: usize,
    pub reps_: *const ValueType,
}

impl LocationSignature {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const LinkageLocation) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }
}

impl Signature_MachineRepresentation {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const MachineRepresentation) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }
}

impl MachineSignature {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const MachineType) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const CanonicalValueType) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }
}

impl Signature_ValueKind {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const ValueKind) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const ValueType) -> Self {
        Self { return_count_: return_count, parameter_count_: parameter_count, reps_: reps }
    }
}

impl LocationSignature {
    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { (*this).return_count_ }
}

impl MachineSignature {
    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { (*this).return_count_ }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { (*this).return_count_ }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn return_count(this: *const Self) -> usize { (*this).return_count_ }
}

impl LocationSignature {
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count_ }
}

impl MachineSignature {
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count_ }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count_ }
}

impl Signature_ValueKind {
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count_ }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize { (*this).parameter_count_ }
}

impl LocationSignature {
    #[inline]
    pub unsafe fn GetParam(this: *const Self, index: usize) -> LinkageLocation {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).parameter_count_);
        rt::check!(_cmp, V8_Fatal, c"index < parameter_count_");
        *(*this).reps_.add((*this).return_count_.wrapping_add(index))
    }
}

impl MachineSignature {
    #[inline]
    pub unsafe fn GetParam(this: *const Self, index: usize) -> MachineType {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).parameter_count_);
        rt::check!(_cmp, V8_Fatal, c"index < parameter_count_");
        *(*this).reps_.add((*this).return_count_.wrapping_add(index))
    }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn GetParam(this: *const Self, index: usize) -> CanonicalValueType {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).parameter_count_);
        rt::check!(_cmp, V8_Fatal, c"index < parameter_count_");
        *(*this).reps_.add((*this).return_count_.wrapping_add(index))
    }
}

impl Signature_ValueKind {
    #[inline]
    pub unsafe fn GetParam(this: *const Self, index: usize) -> ValueKind {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).parameter_count_);
        rt::check!(_cmp, V8_Fatal, c"index < parameter_count_");
        *(*this).reps_.add((*this).return_count_.wrapping_add(index))
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn GetParam(this: *const Self, index: usize) -> ValueType {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).parameter_count_);
        rt::check!(_cmp, V8_Fatal, c"index < parameter_count_");
        *(*this).reps_.add((*this).return_count_.wrapping_add(index))
    }
}

impl LocationSignature {
    #[inline]
    pub unsafe fn GetReturn(this: *const Self, index: usize) -> LinkageLocation {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).return_count_);
        rt::check!(_cmp, V8_Fatal, c"index < return_count_");
        *(*this).reps_.add(index)
    }
}

impl MachineSignature {
    #[inline]
    pub unsafe fn GetReturn(this: *const Self, index: usize) -> MachineType {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).return_count_);
        rt::check!(_cmp, V8_Fatal, c"index < return_count_");
        *(*this).reps_.add(index)
    }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn GetReturn(this: *const Self, index: usize) -> CanonicalValueType {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).return_count_);
        rt::check!(_cmp, V8_Fatal, c"index < return_count_");
        *(*this).reps_.add(index)
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn GetReturn(this: *const Self, index: usize) -> ValueType {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_usize(index, (*this).return_count_);
        rt::check!(_cmp, V8_Fatal, c"index < return_count_");
        *(*this).reps_.add(index)
    }
}

impl Signature_CanonicalValueType {
    // Iteration support.
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> Vector_const_CanonicalValueType {
        Vector_const_CanonicalValueType::new_CanonicalValueType_ptr(
            (*this).reps_.add((*this).return_count_),
            (*this).parameter_count_,
        )
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> Vector_const_ValueType {
        Vector_const_ValueType::new_ValueType_ptr((*this).reps_.add((*this).return_count_), (*this).parameter_count_)
    }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn returns(this: *const Self) -> Vector_const_CanonicalValueType {
        Vector_const_CanonicalValueType::new_CanonicalValueType_ptr((*this).reps_, (*this).return_count_)
    }
}

impl Signature_ValueKind {
    #[inline]
    pub unsafe fn returns(this: *const Self) -> Vector_const_ValueKind {
        Vector_const_ValueKind::new((*this).reps_, (*this).return_count_)
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn returns(this: *const Self) -> Vector_const_ValueType {
        Vector_const_ValueType::new_ValueType_ptr((*this).reps_, (*this).return_count_)
    }
}

impl Signature_CanonicalValueType {
    #[inline]
    pub unsafe fn all(this: *const Self) -> Vector_const_CanonicalValueType {
        Vector_const_CanonicalValueType::new_CanonicalValueType_ptr(
            (*this).reps_,
            (*this).return_count_.wrapping_add((*this).parameter_count_),
        )
    }
}

impl FunctionSig {
    #[inline]
    pub unsafe fn all(this: *const Self) -> Vector_const_ValueType {
        Vector_const_ValueType::new_ValueType_ptr(
            (*this).reps_,
            (*this).return_count_.wrapping_add((*this).parameter_count_),
        )
    }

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

pub unsafe fn hash_value_ValueType(sig: *const FunctionSig) -> usize {
    // Hash over all contained representations, plus the parameter count to
    // differentiate signatures with the same representation array but different
    // parameter/return count.
    (*Hasher::AddRange_Vector_const_ValueType(
        Hasher::Add_usize(&mut Hasher::new(), FunctionSig::parameter_count(sig)),
        FunctionSig::all(sig),
    ))
    .hash()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_0_2 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_0_4 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_1 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_1_1 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_1_2 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_1_3 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType_1_6 {
    pub base: MachineSignature,
    pub reps_: [MachineType; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_0_1 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_0_2 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_0_3 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_0_4 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_0_5 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_0_6 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_1 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_1_1 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_1_2 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_1_3 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_1_4 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_1_5 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_2 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_2_3 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_2_4 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind_2_6 {
    pub base: Signature_ValueKind,
    pub reps_: [ValueKind; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_1 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType_1_3 {
    pub base: FunctionSig,
    pub reps_: [ValueType; 4],
}

impl FixedSizeSignature_ValueKind_0_5 {
    // Add return types to this signature (only allowed if there are none yet).
    #[inline]
    pub unsafe fn Returns_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_1_5,
        this: *const Self,
        return_types: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_5::ctor(
            ret,
            initializer_list_ValueKind {
                __begin_: &[return_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
            &raw const (*this).reps_ as *const ValueKind,
        );
    }
}

impl FixedSizeSignature_MachineType_1 {
    // Add parameters to this signature (only allowed if there are none yet).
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
        FixedSizeSignature_MachineType_1_6::ctor(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list_MachineType {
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
        FixedSizeSignature_MachineType_1_3::ctor(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list_MachineType {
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
        FixedSizeSignature_MachineType_1_2::ctor(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list_MachineType {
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
        FixedSizeSignature_MachineType_1_1::ctor(
            ret,
            &raw const (*this).reps_ as *const MachineType,
            initializer_list_MachineType {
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
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5]
                    as *const [ValueKind; 5] as *const ValueKind,
                __size_: 5,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_c98c(
        ret: *mut FixedSizeSignature_ValueKind_1_4,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_4::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4] as *const [ValueKind; 4]
                    as *const ValueKind,
                __size_: 4,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_1_3,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_3::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2, param_types_3] as *const [ValueKind; 3] as *const ValueKind,
                __size_: 3,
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
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2] as *const [ValueKind; 2] as *const ValueKind,
                __size_: 2,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_1_1,
        this: *const Self,
        param_types: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_1_1::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list_ValueKind {
                __begin_: &[param_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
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
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4, param_types_5, param_types_6]
                    as *const [ValueKind; 6] as *const ValueKind,
                __size_: 6,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_f183(
        ret: *mut FixedSizeSignature_ValueKind_2_4,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
        param_types_4: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_2_4::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2, param_types_3, param_types_4] as *const [ValueKind; 4]
                    as *const ValueKind,
                __size_: 4,
            }
            .begin(),
        );
    }

    #[inline]
    pub unsafe fn Params_ValueKind_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_2_3,
        this: *const Self,
        param_types: ValueKind,
        param_types_2: ValueKind,
        param_types_3: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_2_3::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueKind,
            initializer_list_ValueKind {
                __begin_: &[param_types, param_types_2, param_types_3] as *const [ValueKind; 3] as *const ValueKind,
                __size_: 3,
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
        FixedSizeSignature_ValueType_1_3::ctor(
            ret,
            &raw const (*this).reps_ as *const ValueType,
            initializer_list_ValueType {
                __begin_: &[param_types.to_ValueType(), param_types_2.to_ValueType(), param_types_3.to_ValueType()]
                    as *const [ValueType; 3] as *const ValueType,
                __size_: 3,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature_MachineType_0_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(0, 2, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 2usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(0), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(2), (&raw mut (*this).reps_ as *mut MachineType).add(0));
    }
}

impl FixedSizeSignature_MachineType_0_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(0, 4, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 4usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(0), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(4), (&raw mut (*this).reps_ as *mut MachineType).add(0));
    }
}

impl FixedSizeSignature_MachineType_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(1, 0, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 1usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(1), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(0), (&raw mut (*this).reps_ as *mut MachineType).add(1));
    }
}

impl FixedSizeSignature_MachineType_1_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(1, 1, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 2usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(1), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(1), (&raw mut (*this).reps_ as *mut MachineType).add(1));
    }
}

impl FixedSizeSignature_MachineType_1_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(1, 2, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 3usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(1), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(2), (&raw mut (*this).reps_ as *mut MachineType).add(1));
    }
}

impl FixedSizeSignature_MachineType_1_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(1, 3, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 4usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(1), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(3), (&raw mut (*this).reps_ as *mut MachineType).add(1));
    }
}

impl FixedSizeSignature_MachineType_1_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const MachineType, params: *const MachineType) {
        *(this as *mut MachineSignature) = MachineSignature::new(1, 6, &raw mut (*this).reps_ as *const MachineType);
        rt::construct_array(&raw mut (*this).reps_ as *mut MachineType, 7usize, |e_1| *e_1 = MachineType::new());
        copy_f6dd(returns, returns.add(1), &raw mut (*this).reps_ as *mut MachineType);
        copy_f6dd(params, params.add(6), (&raw mut (*this).reps_ as *mut MachineType).add(1));
    }
}

impl FixedSizeSignature_ValueKind_0_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(0, 1, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(1), (&raw mut (*this).reps_ as *mut ValueKind).add(0));
    }
}

impl FixedSizeSignature_ValueKind_0_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(0, 2, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(2), (&raw mut (*this).reps_ as *mut ValueKind).add(0));
    }
}

impl FixedSizeSignature_ValueKind_0_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(0, 3, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(3), (&raw mut (*this).reps_ as *mut ValueKind).add(0));
    }
}

impl FixedSizeSignature_ValueKind_0_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(0, 4, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(4), (&raw mut (*this).reps_ as *mut ValueKind).add(0));
    }
}

impl FixedSizeSignature_ValueKind_0_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(0, 5, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(5), (&raw mut (*this).reps_ as *mut ValueKind).add(0));
    }
}

impl FixedSizeSignature_ValueKind_0_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(0, 6, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(0), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(6), (&raw mut (*this).reps_ as *mut ValueKind).add(0));
    }
}

impl FixedSizeSignature_ValueKind_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(1, 0, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(0), (&raw mut (*this).reps_ as *mut ValueKind).add(1));
    }
}

impl FixedSizeSignature_ValueKind_1_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(1, 1, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(1), (&raw mut (*this).reps_ as *mut ValueKind).add(1));
    }
}

impl FixedSizeSignature_ValueKind_1_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(1, 2, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(2), (&raw mut (*this).reps_ as *mut ValueKind).add(1));
    }
}

impl FixedSizeSignature_ValueKind_1_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(1, 3, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(3), (&raw mut (*this).reps_ as *mut ValueKind).add(1));
    }
}

impl FixedSizeSignature_ValueKind_1_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(1, 4, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(4), (&raw mut (*this).reps_ as *mut ValueKind).add(1));
    }
}

impl FixedSizeSignature_ValueKind_1_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(1, 5, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(5), (&raw mut (*this).reps_ as *mut ValueKind).add(1));
    }
}

impl FixedSizeSignature_ValueKind_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(2, 0, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(2), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(0), (&raw mut (*this).reps_ as *mut ValueKind).add(2));
    }
}

impl FixedSizeSignature_ValueKind_2_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(2, 3, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(2), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(3), (&raw mut (*this).reps_ as *mut ValueKind).add(2));
    }
}

impl FixedSizeSignature_ValueKind_2_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(2, 4, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(2), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(4), (&raw mut (*this).reps_ as *mut ValueKind).add(2));
    }
}

impl FixedSizeSignature_ValueKind_2_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueKind, params: *const ValueKind) {
        *(this as *mut Signature_ValueKind) =
            Signature_ValueKind::new(2, 6, &raw mut (*this).reps_ as *const ValueKind);
        copy_be2f(returns, returns.add(2), &raw mut (*this).reps_ as *mut ValueKind);
        copy_be2f(params, params.add(6), (&raw mut (*this).reps_ as *mut ValueKind).add(2));
    }
}

impl FixedSizeSignature_ValueType_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(1, 0, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 1usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(0), (&raw mut (*this).reps_ as *mut ValueType).add(1));
    }
}

impl FixedSizeSignature_ValueType_1_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, returns: *const ValueType, params: *const ValueType) {
        *(this as *mut FunctionSig) = FunctionSig::new(1, 3, &raw mut (*this).reps_ as *const ValueType);
        rt::construct_array(&raw mut (*this).reps_ as *mut ValueType, 4usize, |e_1| *e_1 = ValueType::new());
        copy_66c2(returns, returns.add(1), &raw mut (*this).reps_ as *mut ValueType);
        copy_66c2(params, params.add(3), (&raw mut (*this).reps_ as *mut ValueType).add(1));
    }
}

// Specialization for zero-sized signatures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_MachineType {
    pub base: MachineSignature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueKind {
    pub base: Signature_ValueKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedSizeSignature_ValueType {
    pub base: FunctionSig,
}

impl FixedSizeSignature_ValueKind {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Signature_ValueKind::new(0, 0, std::ptr::null::<ValueKind>()) } }
}

impl FixedSizeSignature_MachineType {
    // Add return types.
    #[inline]
    pub unsafe fn Returns_MachineType(ret: *mut FixedSizeSignature_MachineType_1, return_types: MachineType) {
        FixedSizeSignature_MachineType_1::ctor(
            ret,
            initializer_list_MachineType {
                __begin_: &[return_types] as *const [MachineType; 1] as *const MachineType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<MachineType>(),
        );
    }
}

impl FixedSizeSignature_ValueKind {
    #[inline]
    pub unsafe fn Returns_ValueKind_ValueKind(
        ret: *mut FixedSizeSignature_ValueKind_2,
        return_types: ValueKind,
        return_types_2: ValueKind,
    ) {
        FixedSizeSignature_ValueKind_2::ctor(
            ret,
            initializer_list_ValueKind {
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
            initializer_list_ValueKind {
                __begin_: &[return_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueKind>(),
        );
    }
}

impl FixedSizeSignature_ValueType {
    #[inline]
    pub unsafe fn Returns_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_1,
        return_types: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType_1::ctor(
            ret,
            initializer_list_ValueType {
                __begin_: &[return_types.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }

    #[inline]
    pub unsafe fn Returns_ValueType(ret: *mut FixedSizeSignature_ValueType_1, return_types: ValueType) {
        FixedSizeSignature_ValueType_1::ctor(
            ret,
            initializer_list_ValueType {
                __begin_: &[return_types] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            }
            .begin(),
            std::ptr::null::<ValueType>(),
        );
    }
}

impl FixedSizeSignature_MachineType {
    // Add parameters.
    #[inline]
    pub unsafe fn Params_MachineType_91b1(
        ret: *mut FixedSizeSignature_MachineType_0_4,
        param_types: MachineType,
        param_types_2: MachineType,
        param_types_3: MachineType,
        param_types_4: MachineType,
    ) {
        FixedSizeSignature_MachineType_0_4::ctor(
            ret,
            std::ptr::null::<MachineType>(),
            initializer_list_MachineType {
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
        FixedSizeSignature_MachineType_0_2::ctor(
            ret,
            std::ptr::null::<MachineType>(),
            initializer_list_MachineType {
                __begin_: &[param_types, param_types_2] as *const [MachineType; 2] as *const MachineType,
                __size_: 2,
            }
            .begin(),
        );
    }
}

impl FixedSizeSignature_ValueKind {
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
            initializer_list_ValueKind {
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
            initializer_list_ValueKind {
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
            initializer_list_ValueKind {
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
            initializer_list_ValueKind {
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
            initializer_list_ValueKind {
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
            initializer_list_ValueKind {
                __begin_: &[param_types] as *const [ValueKind; 1] as *const ValueKind,
                __size_: 1,
            }
            .begin(),
        );
    }
}
