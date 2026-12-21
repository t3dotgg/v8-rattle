// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-result-vector.cc, src/regexp/regexp-result-vector.h

use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultVectorScope {
    pub isolate: Ptr<Isolate>,
    pub is_dynamic: bool,
    pub value: Ptr<i32>,
}

impl ResultVectorScope {
    #[inline]
    // DCHECK_NOT_NULL(value);
    pub unsafe fn value(&self) -> Ptr<i32> { self.value }
}

impl rt::Destroy for ResultVectorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResultVectorScope) { ResultVectorScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultVector {
    pub _empty: u8,
}

impl ResultVector {
    pub unsafe fn allocate_plain(p0: *mut Isolate, p1: u32) -> *mut i32 { Self::allocate(Ptr::new(p0), p1).raw() }

    pub unsafe fn free_plain(p0: *mut Isolate, p1: *mut i32) { Self::free(Ptr::new(p0), Ptr::new(p1)) }
}

impl ResultVectorScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().is_dynamic = false;
        self.m().value = Ptr::null();
    }

    pub unsafe fn construct_with_size(&self, isolate: Ptr<Isolate>, size: i32) {
        self.m().isolate = isolate;
        self.m().is_dynamic = false;
        self.m().value = Ptr::null();
        self.initialize(size);
    }

    pub unsafe fn destroy(&self) {
        if self.is_dynamic {
            ResultVector::free(self.isolate, self.value);
        } else if !self.value.is_null() {
            // Return ownership of the static vector.
            self.isolate.set_regexp_static_result_offsets_vector(self.value);
        } else {
            // The scope was created but Initialize never called. Nothing to do.
        }
    }

    pub unsafe fn initialize(&self, size: i32) -> Ptr<i32> {
        rt::dcheck!(self.value.is_null());
        let static_vector_or_null = self.isolate.regexp_static_result_offsets_vector();
        if size > Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE || static_vector_or_null.is_null() {
            self.m().is_dynamic = true;
            self.m().value = ResultVector::allocate(self.isolate, size as u32);
        } else {
            self.m().value = static_vector_or_null;
            // Take ownership of the static vector. See also:
            // RegExpBuiltinsAssembler::TryLoadStaticRegExpResultVector.
            self.isolate.set_regexp_static_result_offsets_vector(Ptr::null());
        }
        rt::dcheck!(!self.value.is_null());
        self.value
    }
}

impl ResultVector {
    /// Note this may be called through call_c_function.
    pub unsafe fn allocate(isolate: Ptr<Isolate>, size: u32) -> Ptr<i32> {
        let vector = rt::operator_new_array(rt::array_size::<i32>(size as usize, 0)).cast::<i32>();
        isolate.active_dynamic_regexp_result_vectors().insert_copy(vector.p());
        vector
    }

    /// Note this may be called through call_c_function.
    pub unsafe fn free(isolate: Ptr<Isolate>, vector: Ptr<i32>) {
        rt::dcheck!(!vector.is_null());
        isolate.active_dynamic_regexp_result_vectors().erase_value(vector.p());
        if !vector.is_null() {
            rt::operator_delete_array(vector.cast::<rt::c_void>());
        }
    }
}
