// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/streaming-helper.h

use crate::include::v8_script::ScriptCompiler_ExternalSourceStream;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSourceStream {
    pub base: ScriptCompiler_ExternalSourceStream,
    pub chunks_: *mut *const i8,
    pub index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSourceStream_vtable {
    pub destroy: unsafe fn(*mut TestSourceStream),
    pub delete: unsafe fn(*mut TestSourceStream),
    pub GetMoreData: unsafe fn(*mut TestSourceStream, *mut *const u8) -> usize,
}

pub static TestSourceStream_VTABLE: rt::Const<(rt::VTable<TestSourceStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestSourceStream_vtable {
        destroy: TestSourceStream::dtor,
        delete: |p0| unsafe {
            TestSourceStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetMoreData: TestSourceStream::GetMoreData,
    },
},));

impl TestSourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScriptCompiler_ExternalSourceStream::dtor(this as *mut ScriptCompiler_ExternalSourceStream);
    }

    #[inline]
    pub unsafe fn new(chunks: *mut *const i8) -> Self {
        let mut this = Self { base: ScriptCompiler_ExternalSourceStream::new(), chunks_: chunks, index_: 0 };
        this.base.base.vptr = &raw const TestSourceStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetMoreData(this: *mut Self, src: *mut *const u8) -> usize {
        // Unlike in real use cases, this function will never block.
        if (*(*this).chunks_.offset((*this).index_ as isize)).is_null() {
            return 0;
        }
        // Copy the data, since the caller takes ownership of it.
        let len: usize = rt::strlen(*(*this).chunks_.offset((*this).index_ as isize));
        // We don't need to zero-terminate since we return the length.
        let copy = rt::operator_new(rt::array_size::<u8>(len, 0)) as *mut u8;
        rt::memcpy(copy as *mut rt::c_void, *(*this).chunks_.offset((*this).index_ as isize) as *const rt::c_void, len);
        *src = copy;
        (*this).index_ = (*this).index_.wrapping_add(1);
        len
    }

    // Helper for constructing a string from chunks (the compilation needs it
    // too).
    #[inline]
    pub unsafe fn FullSourceString(chunks: *mut *const i8) -> *mut i8 {
        let mut total_len: usize = 0;
        let mut i: usize = 0;
        while !(*chunks.add(i)).is_null() {
            total_len = total_len.wrapping_add(rt::strlen(*chunks.add(i)));
            i = i.wrapping_add(1);
        }
        let n_1 = total_len.wrapping_add(1);
        let full_string: *mut i8 = rt::operator_new(rt::array_size::<i8>(n_1, 0)) as *mut i8;
        let mut offset: usize = 0;
        let mut i: usize = 0;
        while !(*chunks.add(i)).is_null() {
            let len: usize = rt::strlen(*chunks.add(i));
            rt::memcpy(full_string.add(offset) as *mut rt::c_void, *chunks.add(i) as *const rt::c_void, len);
            offset = offset.wrapping_add(len);
            i = i.wrapping_add(1);
        }
        *full_string.add(total_len) = 0;
        full_string
    }
}
