// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h
// What libv8.so has in another form than src/compiler/graph_assembler.rs, or alone.

use super::*;
use crate::lib::functional::Destroy_3_2;

impl<T: Copy, Cond: Copy> IfBuilder1<T, Cond> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3_2,
    {
        self.else_body.destroy();
        self.then_body.destroy();
    }
}

impl<T: Copy, Cond: Copy> rt::Destroy for IfBuilder1<T, Cond>
where
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut IfBuilder1<T, Cond>) { IfBuilder1::<T, Cond>::destroy(&*this) }
}
