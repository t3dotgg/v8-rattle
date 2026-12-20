// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-result-vector.cc, src/regexp/regexp-result-vector.h

use crate::lib::unordered_set::UnorderedSetI32PtrEqualTo;
use crate::src::execution::isolate::Isolate;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultVectorScope {
    pub isolate: *mut Isolate,
    pub is_dynamic: bool,
    pub value: *mut i32,
}

impl ResultVectorScope {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut i32 { (*this).value }
}

impl rt::Destroy for ResultVectorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultVectorScope) { ResultVectorScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultVector {
    pub _empty: u8,
}

impl ResultVectorScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).is_dynamic = false;
        (*this).value = std::ptr::null_mut::<i32>();
    }

    pub unsafe fn construct_with_size(this: *mut Self, isolate: *mut Isolate, size: i32) {
        (*this).isolate = isolate;
        (*this).is_dynamic = false;
        (*this).value = std::ptr::null_mut::<i32>();
        Self::initialize(this, size);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).is_dynamic {
            ResultVector::free((*this).isolate, (*this).value);
        } else if !(*this).value.is_null() {
            // Return ownership of the static vector.
            Isolate::set_regexp_static_result_offsets_vector((*this).isolate, (*this).value);
        } else {
            // The scope was created but Initialize never called. Nothing to do.
        }
    }

    pub unsafe fn initialize(this: *mut Self, size: i32) -> *mut i32 {
        let static_vector_or_null = Isolate::regexp_static_result_offsets_vector((*this).isolate);
        if size > Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE || static_vector_or_null.is_null() {
            (*this).is_dynamic = true;
            (*this).value = ResultVector::allocate((*this).isolate, size as u32);
        } else {
            (*this).value = static_vector_or_null;
            // Take ownership of the static vector. See also:
            // RegExpBuiltinsAssembler::TryLoadStaticRegExpResultVector.
            Isolate::set_regexp_static_result_offsets_vector((*this).isolate, std::ptr::null_mut::<i32>());
        }
        (*this).value
    }
}

impl ResultVector {
    /// Note this may be called through call_c_function.
    /// static
    pub unsafe fn allocate(isolate: *mut Isolate, size: u32) -> *mut i32 {
        let vector = rt::operator_new(rt::array_size::<i32>(size as usize, 0)) as *mut i32;
        UnorderedSetI32PtrEqualTo::insert_x(Isolate::active_dynamic_regexp_result_vectors(isolate), &raw const vector);
        vector
    }

    /// Note this may be called through call_c_function.
    /// static
    pub unsafe fn free(isolate: *mut Isolate, vector: *mut i32) {
        UnorderedSetI32PtrEqualTo::erase_k(Isolate::active_dynamic_regexp_result_vectors(isolate), &raw const vector);
        if !vector.is_null() {
            rt::operator_delete(vector as *mut rt::c_void);
        }
    }
}
