// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/streaming-helper.h

use std::ptr;
use crate::include::v8_script::ExternalSourceStream;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSourceStream {
    pub base: ExternalSourceStream,
    pub chunks: Ptr<Ptr<i8>>,
    pub index: u32,
}

rt::derives!(TestSourceStream, base: ExternalSourceStream);

impl TestSourceStream {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestSourceStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalSourceStream::destroy(self); }

    #[inline]
    pub unsafe fn new(chunks: Ptr<Ptr<i8>>) -> Self {
        let mut this = Self { base: ExternalSourceStream::new(), chunks, index: 0 };
        this.vptr = Ptr::new(rt::table!(TEST_SOURCE_STREAM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_more_data(&self, src: Ptr<Ptr<u8>>) -> usize {
        // Unlike in real use cases, this function will never block.
        if (*self.chunks.offset(self.index as isize)).is_null() {
            return 0;
        }
        // Copy the data, since the caller takes ownership of it.
        let len: usize = rt::strlen(*self.chunks.offset(self.index as isize));
        // We don't need to zero-terminate since we return the length.
        let copy = rt::operator_new_array(rt::array_size::<u8>(len, 0)).cast::<u8>();
        rt::memcpy(copy.cast::<rt::c_void>(), (*self.chunks.offset(self.index as isize)).cast::<rt::c_void>(), len);
        *src.m() = copy;
        self.m().index = self.index.wrapping_add(1);
        len
    }

    /// Helper for constructing a string from chunks (the compilation needs it
    /// too).
    #[inline]
    pub unsafe fn full_source_string(chunks: Ptr<Ptr<i8>>) -> Ptr<i8> {
        let mut total_len: usize = 0;
        let mut i: usize = 0;
        while !(*chunks.add(i)).is_null() {
            total_len = total_len.wrapping_add(rt::strlen(*chunks.add(i)));
            i = i.wrapping_add(1);
        }
        let full_string = rt::operator_new_array(rt::array_size::<i8>(total_len.wrapping_add(1), 0)).cast::<i8>();
        let mut offset: usize = 0;
        let mut i: usize = 0;
        while !(*chunks.add(i)).is_null() {
            let len: usize = rt::strlen(*chunks.add(i));
            rt::memcpy(full_string.add(offset).cast::<rt::c_void>(), (*chunks.add(i)).cast::<rt::c_void>(), len);
            offset = offset.wrapping_add(len);
            i = i.wrapping_add(1);
        }
        *full_string.add(total_len).m() = 0;
        full_string
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSourceStreamVtable {
    pub destroy: unsafe fn(*mut TestSourceStream),
    pub delete: unsafe fn(*mut TestSourceStream),
    pub get_more_data: unsafe fn(*mut TestSourceStream, *mut Ptr<u8>) -> usize,
}

pub static TEST_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<TestSourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestSourceStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
    },
},));
