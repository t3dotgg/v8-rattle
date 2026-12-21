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

use crate::lib::deque::deque;
use crate::lib::stack::{StackString, stack};
use crate::src::builtins::builtins_console::FormatterState;
use crate::src::compiler::bytecode_graph_builder::IteratorsStates;
use crate::src::compiler::control_equivalence::DFSStackEntry;
use crate::src::zone::zone_containers::ZoneDeque;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};
use rt::{Place as _, Ptr, Text as _};

impl stack<i32, deque<i32>> {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.c.size() }
}

impl stack<IteratorsStates, ZoneDeque<IteratorsStates>> {
    #[inline]
    pub unsafe fn top_mut_iterators_states(&self) -> Ptr<IteratorsStates> { self.c.back::<12>() }
}

impl stack<DFSStackEntry, ZoneDeque<DFSStackEntry>> {
    #[inline]
    pub unsafe fn top_mut_dfs_stack_entry(&self) -> Ptr<DFSStackEntry> { self.c.back::<9>() }
}

impl stack<i32, ZoneDeque<i32>> {
    #[inline]
    pub unsafe fn push_i32(&self, __v: Ptr<i32>) { self.c.push_back::<128>(__v); }
}

impl stack<State, deque<State>> {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Container>) -> Ptr<State> {
        self.c.emplace_back_2::<Container, _, 64>(__args)
    }
}

impl rt::Destroy for stack<FormatterState, deque<FormatterState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<FormatterState, deque<FormatterState>>) {
        stack::<FormatterState, deque<FormatterState>>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for stack<i32, deque<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<i32, deque<i32>>) { stack::<i32, deque<i32>>::destroy::<128, 128>(&*this) }
}

impl rt::Destroy for stack<isize, deque<isize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<isize, deque<isize>>) { stack::<isize, deque<isize>>::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for StackString {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackString) { StackString::destroy::<32, 32>(&*this) }
}
