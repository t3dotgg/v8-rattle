// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/gmock-function-mocker.h

use crate::test_::unittests::heap::cppgc::gc_invoker_unittest::MockGarbageCollector;
use crate::test_::unittests::libplatform::default_platform_unittest::MockTask;
use crate::test_::unittests::objects::value_serializer_unittest::ValueSerializerTestWithHostObject_SerializerDelegate;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisRefAdjuster_const_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisRefAdjuster_i32 {
    pub _empty: u8,
}

impl ThisRefAdjuster_const_i32 {
    #[inline]
    pub unsafe fn Adjust_MockGarbageCollector(mock: *const MockGarbageCollector) -> *const MockGarbageCollector { mock }
}

impl ThisRefAdjuster_i32 {
    #[inline]
    pub unsafe fn Adjust_MockGarbageCollector(mock: *const MockGarbageCollector) -> *mut MockGarbageCollector {
        mock as *mut MockGarbageCollector
    }

    #[inline]
    pub unsafe fn Adjust_SerializerDelegate(
        mock: *const ValueSerializerTestWithHostObject_SerializerDelegate,
    ) -> *mut ValueSerializerTestWithHostObject_SerializerDelegate {
        mock as *mut ValueSerializerTestWithHostObject_SerializerDelegate
    }

    #[inline]
    pub unsafe fn Adjust_MockTask(mock: *const MockTask) -> *mut MockTask { mock as *mut MockTask }
}
