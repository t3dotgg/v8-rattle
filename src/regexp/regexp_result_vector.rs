// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-result-vector.cc, src/regexp/regexp-result-vector.h

use crate::lib::unordered_set::unordered_set_i32_ptr;
use crate::src::execution::isolate::Isolate;

impl ResultVectorScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).is_dynamic_ = false;
        (*this).value_ = std::ptr::null_mut::<i32>();
    }

    pub unsafe fn ctor_i32(this: *mut Self, isolate: *mut Isolate, size: i32) {
        (*this).isolate_ = isolate;
        (*this).is_dynamic_ = false;
        (*this).value_ = std::ptr::null_mut::<i32>();
        Self::Initialize(this, size);
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).is_dynamic_ {
            ResultVector::Free((*this).isolate_, (*this).value_);
        } else if !(*this).value_.is_null() {
            // Return ownership of the static vector.
            Isolate::set_regexp_static_result_offsets_vector((*this).isolate_, (*this).value_);
        } else {
            // The scope was created but Initialize never called. Nothing to do.
        }
    }

    pub unsafe fn Initialize(this: *mut Self, size: i32) -> *mut i32 {
        let static_vector_or_null = Isolate::regexp_static_result_offsets_vector((*this).isolate_);
        if size > Isolate::kJSRegexpStaticOffsetsVectorSize || static_vector_or_null.is_null() {
            (*this).is_dynamic_ = true;
            (*this).value_ = ResultVector::Allocate((*this).isolate_, size as u32);
        } else {
            (*this).value_ = static_vector_or_null;
            // Take ownership of the static vector. See also:
            // RegExpBuiltinsAssembler::TryLoadStaticRegExpResultVector.
            Isolate::set_regexp_static_result_offsets_vector((*this).isolate_, std::ptr::null_mut::<i32>());
        }
        (*this).value_
    }
}

impl ResultVector {
    /// Note this may be called through CallCFunction.
    /// static
    pub unsafe fn Allocate(isolate: *mut Isolate, size: u32) -> *mut i32 {
        let vector = rt::operator_new(rt::array_size::<i32>(size as usize, 0)) as *mut i32;
        unordered_set_i32_ptr::__Cr_insert_T_f4005(
            Isolate::active_dynamic_regexp_result_vectors(isolate),
            &raw const vector,
        );
        vector
    }

    /// Note this may be called through CallCFunction.
    /// static
    pub unsafe fn Free(isolate: *mut Isolate, vector: *mut i32) {
        unordered_set_i32_ptr::__Cr_erase_T_df66b(
            Isolate::active_dynamic_regexp_result_vectors(isolate),
            &raw const vector,
        );
        if !vector.is_null() {
            rt::operator_delete(vector as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultVectorScope {
    pub isolate_: *mut Isolate,
    pub is_dynamic_: bool,
    pub value_: *mut i32,
}

impl rt::Destroy for ResultVectorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultVectorScope) { ResultVectorScope::dtor(this) }
}

impl ResultVectorScope {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut i32 { (*this).value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultVector {
    pub _empty: u8,
}
