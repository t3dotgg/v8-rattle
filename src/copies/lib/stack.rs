// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use crate::lib::deque::{DequeRecyclingZoneAllocator, deque};
use crate::lib::stack::{StackString, stack};
use crate::src::builtins::builtins_console::FormatterState;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::zone::zone_containers::ZoneDeque;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

impl stack<RpoNumber, ZoneDeque<RpoNumber>> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        DequeRecyclingZoneAllocator::size(&raw const (*this).c as *const DequeRecyclingZoneAllocator<RpoNumber>)
    }
}

impl stack<State, deque<State>> {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut Container) -> *mut State {
        deque::<State>::emplace_back_container(&raw mut (*this).c, __args)
    }
}

impl rt::Destroy for stack<FormatterState, deque<FormatterState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<FormatterState, deque<FormatterState>>) { stack::destroy::<32, 32>(this) }
}

impl rt::Destroy for stack<i32, deque<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<i32, deque<i32>>) { stack::destroy::<128, 128>(this) }
}

impl rt::Destroy for stack<isize, deque<isize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<isize, deque<isize>>) { stack::destroy::<64, 64>(this) }
}

impl rt::Destroy for StackString {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackString) { StackString::destroy::<32, 32>(this) }
}
