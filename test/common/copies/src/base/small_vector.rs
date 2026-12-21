// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::src::base::small_vector::SmallVector;
use crate::test_::inspector::task_runner::TaskRunner;
use rt::{Place as _, Ptr, Text as _};

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
impl rt::Destroy for SmallVector<Ptr<TaskRunner>, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TaskRunner>, 2>) { <SmallVector<Ptr<TaskRunner>, 2>>::destroy(&*this) }
}
