//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/align.h

#[inline]
pub unsafe fn align(__align: usize, __sz: usize, __ptr: *mut *mut rt::c_void, __space: *mut usize) -> *mut rt::c_void {
    let mut r: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    if __sz <= *__space {
        let p1 = *__ptr as *mut i8;
        let p2 = (p1.add(__align.wrapping_sub(1)) as usize & __align.wrapping_neg()) as *mut i8;
        let d = rt::ptr_diff(p2, p1) as usize;
        if d <= (*__space).wrapping_sub(__sz) {
            r = p2 as *mut rt::c_void;
            *__ptr = r;
            *__space = (*__space).wrapping_sub(d);
        }
    }
    r
}
