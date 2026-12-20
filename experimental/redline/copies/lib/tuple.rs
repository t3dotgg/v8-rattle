// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::engine::fuzzer::LaunchClosure;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::__thread_struct;
use crate::lib::tuple::{TupleImplLaunchClosure, TupleImplRunClosure, TupleLeafThreadStruct, __forward_args, __tuple_leaf};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructRunClosure {
    pub __base: TupleImplRunClosure,
}

impl TupleThreadStructRunClosure {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplRunClosure::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut HarnessRunClosure,
    ) -> Self {
        Self {
            __base: TupleImplRunClosure::with___forward_args_thread_struct(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructLaunchClosure {
    pub __base: TupleImplLaunchClosure,
}

impl TupleThreadStructLaunchClosure {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplLaunchClosure::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut LaunchClosure,
    ) -> Self {
        Self {
            __base: TupleImplLaunchClosure::with___forward_args_thread_struct(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

// get

#[inline]
pub unsafe fn get_0_run_closure(
    __t: *mut TupleThreadStructRunClosure,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_0_launch_closure(
    __t: *mut TupleThreadStructLaunchClosure,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_1_run_closure(__t: *mut TupleThreadStructRunClosure) -> *mut HarnessRunClosure {
    __tuple_leaf::<1, HarnessRunClosure>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_1_launch_closure(__t: *mut TupleThreadStructLaunchClosure) -> *mut LaunchClosure {
    __tuple_leaf::<1, LaunchClosure>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}
