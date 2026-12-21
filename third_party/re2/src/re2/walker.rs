// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/walker-inl.h

use std::ptr;
use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::deque::deque;
use crate::lib::stack::{StackBool, StackFrag, StackI32, StackPrefilterInfo, StackRegexp, stack};
use crate::third_party::re2::src::re2::compile::{Compiler, Frag};
use crate::third_party::re2::src::re2::prefilter::{InfoWalker, PrefilterInfo};
use crate::third_party::re2::src::re2::regexp::Regexp;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpWalker<T> {
    pub vptr: Ptr<rt::Table>,
    /// Walk state for the entire traversal.
    pub stack: stack<WalkState<T>, deque<WalkState<T>>>,
    pub stopped_early: bool,
    pub max_visits: i32,
}

impl<T: Copy> RegexpWalker<T> {
    /// Virtual method called to do a "quick visit" of the re,
    /// but not its children.  Only called once the visit budget
    /// has been used up and we're trying to abort the walk
    /// as quickly as possible.  Should return a value that
    /// makes sense for the parent PostVisits still to be run.
    /// This function is (hopefully) only called by
    /// walk_exponential, but must be implemented by all clients,
    /// just in case.
    #[inline(always)]
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, parent_arg: T) -> T {
        ((*self.p().cast::<Ptr<RegexpWalkerVtable<T>>>()).short_visit)(self.p().raw(), re.raw(), parent_arg)
    }

    /// Returns whether walk was cut off.
    #[inline]
    pub unsafe fn stopped_early(&self) -> bool { self.stopped_early }

    /// Virtual method called before visiting re's children.
    /// pre_visit passes ownership of its return value to its caller.
    /// The Arg* that pre_visit returns will be passed to post_visit as pre_arg
    /// and passed to the child PreVisits and PostVisits as parent_arg.
    /// At the top-most Regexp, parent_arg is arg passed to walk.
    /// If pre_visit sets *stop to true, the walk does not recurse
    /// into the children.  Instead it behaves as though the return
    /// value from pre_visit is the return value from post_visit.
    /// The default pre_visit returns parent_arg.
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, parent_arg: T, stop: Ptr<bool>) -> T { parent_arg }

    #[inline(always)]
    pub unsafe fn dyn_pre_visit(&self, re: Ptr<Regexp>, parent_arg: T, stop: Ptr<bool>) -> T {
        ((*self.p().cast::<Ptr<RegexpWalkerVtable<T>>>()).pre_visit)(self.p().raw(), re.raw(), parent_arg, stop.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: T,
        pre_arg: T,
        child_args: Ptr<T>,
        nchild_args: i32,
    ) -> T {
        ((*self.p().cast::<Ptr<RegexpWalkerVtable<T>>>()).post_visit)(
            self.p().raw(),
            re.raw(),
            parent_arg,
            pre_arg,
            child_args.raw(),
            nchild_args,
        )
    }

    /// Virtual method called after visiting re's children.
    /// The pre_arg is the T that pre_visit returned.
    /// The child_args is a vector of the T that the child PostVisits returned.
    /// post_visit takes ownership of pre_arg.
    /// post_visit takes ownership of the Ts
    /// in *child_args, but not the vector itself.
    /// post_visit passes ownership of its return value
    /// to its caller.
    /// The default post_visit simply returns pre_arg.
    pub unsafe fn post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: T,
        pre_arg: T,
        child_args: Ptr<T>,
        nchild_args: i32,
    ) -> T {
        pre_arg
    }

    /// Virtual method called to copy a T,
    /// when Walk notices that more than one child is the same re.
    pub unsafe fn copy(&self, arg: T) -> T { arg }

    /// Clears the stack.  Should never be necessary, since
    /// Walk always enters and exits with an empty stack.
    /// Logs DFATAL if stack is not already clear.
    pub unsafe fn reset<const N: usize>(&self) {
        if !self.stack.empty() {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    151,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<17>(Ptr::new(rt::literal(b"Stack not empty.\0"))));
            }
            while !self.stack.empty() {
                if self.stack.top_mut::<N>().re.nsub > 1 {
                    let p = self.stack.top_mut::<N>().child_args;
                    if !p.is_null() {
                        rt::operator_delete_array(p.cast::<rt::c_void>());
                    }
                }
                self.stack.pop::<N>();
            }
        }
    }

    /// Walks over a regular expression.
    /// Top_arg is passed as parent_arg to pre_visit and post_visit of re.
    /// Returns the T returned by post_visit on re.
    pub unsafe fn walk(&self, re: Ptr<Regexp>, top_arg: T) -> T
    where
        Self: WalkInternal<T>,
    {
        // Without the exponential walking behavior,
        // this budget should be more than enough for any
        // regexp, and yet not enough to get us in trouble
        // as far as CPU time.
        self.m().max_visits = 1000000;
        <Self as WalkInternal<T>>::walk_internal(self, re, top_arg, true)
    }

    /// Like Walk, but doesn't use Copy.  This can lead to
    /// exponential runtimes on cross-linked Regexps like the
    /// ones generated by Simplify.  To help limit this,
    /// at most max_visits nodes will be visited and then
    /// the walk will be cut off early.
    /// If the walk *is* cut off early, short_visit(re)
    /// will be called on regexps that cannot be fully
    /// visited rather than calling PreVisit/PostVisit.
    pub unsafe fn walk_exponential(&self, re: Ptr<Regexp>, top_arg: T, max_visits: i32) -> T
    where
        Self: WalkInternal<T>,
    {
        self.m().max_visits = max_visits;
        <Self as WalkInternal<T>>::walk_internal(self, re, top_arg, false)
    }
}

impl RegexpWalker<Ptr<Regexp>> {
    #[inline(always)]
    pub unsafe fn short_visit_regexp(&self, re: Ptr<Regexp>, parent_arg: Ptr<Regexp>) -> Ptr<Regexp> {
        Ptr::new(((*self.p().cast::<Ptr<RegexpWalkerVtable<Ptr<Regexp>, *mut Regexp>>>()).short_visit)(
            self.p().raw(),
            re.raw(),
            parent_arg.raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn dyn_pre_visit_regexp(
        &self,
        re: Ptr<Regexp>,
        parent_arg: Ptr<Regexp>,
        stop: Ptr<bool>,
    ) -> Ptr<Regexp> {
        Ptr::new(((*self.p().cast::<Ptr<RegexpWalkerVtable<Ptr<Regexp>, *mut Regexp>>>()).pre_visit)(
            self.p().raw(),
            re.raw(),
            parent_arg.raw(),
            stop.raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn dyn_copy(&self, arg: Ptr<Regexp>) -> Ptr<Regexp> {
        Ptr::new(((*self.p().cast::<Ptr<RegexpWalkerVtable<Ptr<Regexp>, *mut Regexp>>>()).copy)(
            self.p().raw(),
            arg.raw(),
        ))
    }

    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_REGEXP_VTABLE));
        self.m().stack = StackRegexp::new();
        self.m().stopped_early = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_REGEXP_VTABLE));
        self.reset::<10>();
        self.stack.destroy::<10, 10>();
    }

    pub unsafe fn walk_internal(&self, mut re: Ptr<Regexp>, top_arg: Ptr<Regexp>, use_copy: bool) -> Ptr<Regexp> {
        self.reset::<10>();
        if re.is_null() {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<10>(Ptr::new(rt::literal(b"Walk NULL\0"))));
            }
            return top_arg;
        }
        self.stack.push::<10>(Ptr::to(&mut WalkState::<Ptr<Regexp>>::new(re, top_arg)));
        let mut s = Ptr::<WalkState<Ptr<Regexp>>>::null();
        'outer: loop {
            let mut t = Ptr::<Regexp>::null();
            s = self.stack.top_mut::<10>();
            re = s.re;
            let on = s.n;
            'switch: {
                if on == -1 {
                    self.m().max_visits = self.max_visits.wrapping_sub(1);
                    if self.max_visits < 0 {
                        self.m().stopped_early = true;
                        t = self.short_visit_regexp(re, s.parent_arg);
                        break 'switch;
                    }
                    let mut stop = false;
                    s.m().pre_arg = self.dyn_pre_visit_regexp(re, s.parent_arg, stop.p());
                    if stop {
                        t = s.pre_arg;
                        break 'switch;
                    }
                    s.m().n = 0;
                    s.m().child_args = Ptr::null();
                    if re.nsub == 1 {
                        s.m().child_args = s.child_arg.p();
                    } else if re.nsub > 1 {
                        s.m().child_args =
                            rt::operator_new_array(rt::array_size::<Ptr<Regexp>>(re.nsub as usize, 0)).cast();
                    }
                }
                if re.nsub > 0 {
                    let sub = (*re).sub();
                    if s.n < re.nsub as i32 {
                        if use_copy && s.n > 0 && *sub.offset(s.n.wrapping_sub(1) as isize) == *sub.offset(s.n as isize)
                        {
                            *s.child_args.offset(s.n as isize).m() =
                                self.dyn_copy(*s.child_args.offset(s.n.wrapping_sub(1) as isize));
                            s.m().n = s.n.wrapping_add(1);
                        } else {
                            self.stack.push::<10>(Ptr::to(&mut WalkState::<Ptr<Regexp>>::new(
                                *sub.offset(s.n as isize),
                                s.pre_arg,
                            )));
                        }
                        continue 'outer;
                    }
                }
                t = self.dyn_post_visit_ptr(re, s.parent_arg, s.pre_arg, s.child_args, s.n);
                if re.nsub > 1 {
                    if !s.child_args.is_null() {
                        rt::operator_delete_array(s.child_args.cast::<rt::c_void>());
                    }
                }
            }
            // We've finished stack.top().
            // Update next guy down.
            self.stack.pop::<10>();
            if self.stack.empty() {
                return t;
            }
            s = self.stack.top_mut::<10>();
            if !s.child_args.is_null() {
                *s.child_args.offset(s.n as isize).m() = t;
            } else {
                s.m().child_arg = t;
            }
            s.m().n = s.n.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpWalkerVtable<T, U = T> {
    pub destroy: unsafe fn(*mut RegexpWalker<T>),
    pub delete: unsafe fn(*mut RegexpWalker<T>),
    pub pre_visit: unsafe fn(*mut RegexpWalker<T>, *mut Regexp, U, *mut bool) -> U,
    pub post_visit: unsafe fn(*mut RegexpWalker<T>, *mut Regexp, U, U, *mut T, i32) -> U,
    pub copy: unsafe fn(*mut RegexpWalker<T>, U) -> U,
    pub short_visit: unsafe fn(*mut RegexpWalker<T>, *mut Regexp, U) -> U,
}

pub static REGEXP_WALKER_BOOL_VTABLE: rt::Const<(rt::VTable<RegexpWalkerVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegexpWalkerVtable::<bool, bool> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5) },
            copy: |p0, p1| unsafe { (*p0).copy(p1) },
            short_visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static REGEXP_WALKER_I32_VTABLE: rt::Const<(rt::VTable<RegexpWalkerVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegexpWalkerVtable::<i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5) },
        copy: |p0, p1| unsafe { (*p0).copy(p1) },
        short_visit: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static REGEXP_WALKER_FRAG_VTABLE: rt::Const<(rt::VTable<RegexpWalkerVtable<Frag>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegexpWalkerVtable::<Frag, Frag> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5) },
            copy: |p0, p1| unsafe { (*p0).copy(p1) },
            short_visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static REGEXP_WALKER_PREFILTER_INFO_VTABLE: rt::Const<(
    rt::VTable<RegexpWalkerVtable<Ptr<PrefilterInfo>, *mut PrefilterInfo>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegexpWalkerVtable::<Ptr<PrefilterInfo>, *mut PrefilterInfo> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            let p_ = (*p0).pre_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3));
            p_.raw()
        },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).post_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), p5);
            p_.raw()
        },
        copy: |p0, p1| unsafe {
            let p_ = (*p0).copy(Ptr::new(p1));
            p_.raw()
        },
        short_visit: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static REGEXP_WALKER_REGEXP_VTABLE: rt::Const<(rt::VTable<RegexpWalkerVtable<Ptr<Regexp>, *mut Regexp>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegexpWalkerVtable::<Ptr<Regexp>, *mut Regexp> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            pre_visit: |p0, p1, p2, p3| unsafe {
                let p_ = (*p0).pre_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3));
                p_.raw()
            },
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                let p_ = (*p0).post_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), p5);
                p_.raw()
            },
            copy: |p0, p1| unsafe {
                let p_ = (*p0).copy(Ptr::new(p1));
                p_.raw()
            },
            short_visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl<T: Copy> RegexpWalker<Ptr<T>> {
    #[inline(always)]
    pub unsafe fn dyn_post_visit_ptr(
        &self,
        re: Ptr<Regexp>,
        parent_arg: Ptr<T>,
        pre_arg: Ptr<T>,
        child_args: Ptr<Ptr<T>>,
        nchild_args: i32,
    ) -> Ptr<T> {
        Ptr::new(((*self.p().cast::<Ptr<RegexpWalkerVtable<Ptr<T>, *mut T>>>()).post_visit)(
            self.p().raw(),
            re.raw(),
            parent_arg.raw(),
            pre_arg.raw(),
            child_args.raw(),
            nchild_args,
        ))
    }
}

impl RegexpWalker<Frag> {
    #[inline(always)]
    pub unsafe fn dyn_copy(&self, arg: Frag) -> Frag {
        ((*self.p().cast::<Ptr<RegexpWalkerVtable<Frag>>>()).copy)(self.p().raw(), arg)
    }

    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_FRAG_VTABLE));
        self.m().stack = StackFrag::new();
        self.m().stopped_early = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_FRAG_VTABLE));
        self.reset::<7>();
        self.stack.destroy::<7, 7>();
    }

    pub unsafe fn walk_internal(&self, mut re: Ptr<Regexp>, top_arg: Frag, use_copy: bool) -> Frag {
        self.reset::<7>();
        if re.is_null() {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<10>(Ptr::new(rt::literal(b"Walk NULL\0"))));
            }
            return top_arg;
        }
        self.stack.push::<7>(Ptr::to(&mut WalkState::<Frag>::new(re, top_arg)));
        let mut s = Ptr::<WalkState<Frag>>::null();
        'outer: loop {
            let mut t = Frag::new();
            s = self.stack.top_mut::<7>();
            re = s.re;
            let on = s.n;
            'switch: {
                if on == -1 {
                    self.m().max_visits = self.max_visits.wrapping_sub(1);
                    if self.max_visits < 0 {
                        self.m().stopped_early = true;
                        t = self.p().cast::<Compiler>().short_visit(re, s.parent_arg);
                        break 'switch;
                    }
                    let mut stop = false;
                    s.m().pre_arg = self.dyn_pre_visit(re, s.parent_arg, stop.p());
                    if stop {
                        t = s.pre_arg;
                        break 'switch;
                    }
                    s.m().n = 0;
                    s.m().child_args = Ptr::null();
                    if re.nsub == 1 {
                        s.m().child_args = s.child_arg.p();
                    } else if re.nsub > 1 {
                        let p = rt::operator_new_array(rt::array_size::<Frag>(re.nsub as usize, 0)).cast::<Frag>();
                        rt::construct_array(p, re.nsub as usize, |e_3| *e_3.m() = Frag::new());
                        s.m().child_args = p;
                    }
                }
                if re.nsub > 0 {
                    let sub = (*re).sub();
                    if s.n < re.nsub as i32 {
                        if use_copy && s.n > 0 && *sub.offset(s.n.wrapping_sub(1) as isize) == *sub.offset(s.n as isize)
                        {
                            let mut t_2 = self.dyn_copy(*s.child_args.offset(s.n.wrapping_sub(1) as isize));
                            s.child_args.offset(s.n as isize).assign_move(t_2.p());
                            s.m().n = s.n.wrapping_add(1);
                        } else {
                            self.stack
                                .push::<7>(Ptr::to(&mut WalkState::<Frag>::new(*sub.offset(s.n as isize), s.pre_arg)));
                        }
                        continue 'outer;
                    }
                }
                t = self.dyn_post_visit(re, s.parent_arg, s.pre_arg, s.child_args, s.n);
                if re.nsub > 1 {
                    if !s.child_args.is_null() {
                        rt::operator_delete_array(s.child_args.cast::<rt::c_void>());
                    }
                }
            }
            // We've finished stack.top().
            // Update next guy down.
            self.stack.pop::<7>();
            if self.stack.empty() {
                return t;
            }
            s = self.stack.top_mut::<7>();
            if !s.child_args.is_null() {
                s.child_args.offset(s.n as isize).assign(t.p());
            } else {
                s.m().child_arg = t;
            }
            s.m().n = s.n.wrapping_add(1);
        }
    }
}

/// State about a single level in the traversal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkState<T> {
    /// The regexp
    pub re: Ptr<Regexp>,
    /// The index of the next child to process; -1 means need to pre_visit
    pub n: i32,
    /// Accumulated arguments.
    pub parent_arg: T,
    pub pre_arg: T,
    /// One-element buffer for child_args.
    pub child_arg: T,
    pub child_args: Ptr<T>,
}

impl WalkState<bool> {
    #[inline]
    pub unsafe fn new(re: Ptr<Regexp>, parent: bool) -> Self {
        Self { re, n: -1, parent_arg: parent, pre_arg: false, child_arg: false, child_args: Ptr::null() }
    }
}

impl WalkState<i32> {
    #[inline]
    pub unsafe fn new(re: Ptr<Regexp>, parent: i32) -> Self {
        Self { re, n: -1, parent_arg: parent, pre_arg: 0, child_arg: 0, child_args: Ptr::null() }
    }
}

impl WalkState<Frag> {
    #[inline]
    pub unsafe fn new(re: Ptr<Regexp>, parent: Frag) -> Self {
        Self { re, n: -1, parent_arg: parent, pre_arg: Frag::new(), child_arg: Frag::new(), child_args: Ptr::null() }
    }
}

impl<T: Copy> WalkState<Ptr<T>> {
    #[inline]
    pub unsafe fn new(re: Ptr<Regexp>, parent: Ptr<T>) -> Self {
        Self { re, n: -1, parent_arg: parent, pre_arg: Ptr::null(), child_arg: Ptr::null(), child_args: Ptr::null() }
    }
}

impl RegexpWalker<bool> {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_BOOL_VTABLE));
        self.m().stack = StackBool::new();
        self.m().stopped_early = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_BOOL_VTABLE));
        self.reset::<21>();
        self.stack.destroy::<21, 21>();
    }

    pub unsafe fn walk_internal(&self, mut re: Ptr<Regexp>, top_arg: bool, use_copy: bool) -> bool {
        self.reset::<21>();
        if re.is_null() {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<10>(Ptr::new(rt::literal(b"Walk NULL\0"))));
            }
            return top_arg;
        }
        self.stack.push::<21>(Ptr::to(&mut WalkState::<bool>::new(re, top_arg)));
        let mut s = Ptr::<WalkState<bool>>::null();
        'outer: loop {
            let mut t = false;
            s = self.stack.top_mut::<21>();
            re = s.re;
            let on = s.n;
            'switch: {
                if on == -1 {
                    self.m().max_visits = self.max_visits.wrapping_sub(1);
                    if self.max_visits < 0 {
                        self.m().stopped_early = true;
                        t = self.short_visit(re, s.parent_arg);
                        break 'switch;
                    }
                    let mut stop = false;
                    s.m().pre_arg = self.pre_visit(re, s.parent_arg, stop.p());
                    if stop {
                        t = s.pre_arg;
                        break 'switch;
                    }
                    s.m().n = 0;
                    s.m().child_args = Ptr::null();
                    if re.nsub == 1 {
                        s.m().child_args = s.child_arg.p();
                    } else if re.nsub > 1 {
                        s.m().child_args = rt::operator_new_array(rt::array_size::<bool>(re.nsub as usize, 0)).cast();
                    }
                }
                if re.nsub > 0 {
                    let sub = (*re).sub();
                    if s.n < re.nsub as i32 {
                        if use_copy && s.n > 0 && *sub.offset(s.n.wrapping_sub(1) as isize) == *sub.offset(s.n as isize)
                        {
                            *s.child_args.offset(s.n as isize).m() =
                                self.copy(*s.child_args.offset(s.n.wrapping_sub(1) as isize));
                            s.m().n = s.n.wrapping_add(1);
                        } else {
                            self.stack
                                .push::<21>(Ptr::to(&mut WalkState::<bool>::new(*sub.offset(s.n as isize), s.pre_arg)));
                        }
                        continue 'outer;
                    }
                }
                t = self.dyn_post_visit(re, s.parent_arg, s.pre_arg, s.child_args, s.n);
                if re.nsub > 1 {
                    if !s.child_args.is_null() {
                        rt::operator_delete_array(s.child_args.cast::<rt::c_void>());
                    }
                }
            }
            // We've finished stack.top().
            // Update next guy down.
            self.stack.pop::<21>();
            if self.stack.empty() {
                return t;
            }
            s = self.stack.top_mut::<21>();
            if !s.child_args.is_null() {
                *s.child_args.offset(s.n as isize).m() = t;
            } else {
                s.m().child_arg = t;
            }
            s.m().n = s.n.wrapping_add(1);
        }
    }
}

impl RegexpWalker<i32> {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_I32_VTABLE));
        self.m().stack = StackI32::new();
        self.m().stopped_early = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_I32_VTABLE));
        self.reset::<16>();
        self.stack.destroy::<16, 16>();
    }

    pub unsafe fn walk_internal(&self, mut re: Ptr<Regexp>, top_arg: i32, use_copy: bool) -> i32 {
        self.reset::<16>();
        if re.is_null() {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<10>(Ptr::new(rt::literal(b"Walk NULL\0"))));
            }
            return top_arg;
        }
        self.stack.push::<16>(Ptr::to(&mut WalkState::<i32>::new(re, top_arg)));
        let mut s = Ptr::<WalkState<i32>>::null();
        'outer: loop {
            let mut t: i32 = 0;
            s = self.stack.top_mut::<16>();
            re = s.re;
            let on = s.n;
            'switch: {
                if on == -1 {
                    self.m().max_visits = self.max_visits.wrapping_sub(1);
                    if self.max_visits < 0 {
                        self.m().stopped_early = true;
                        t = self.short_visit(re, s.parent_arg);
                        break 'switch;
                    }
                    let mut stop = false;
                    s.m().pre_arg = self.dyn_pre_visit(re, s.parent_arg, stop.p());
                    if stop {
                        t = s.pre_arg;
                        break 'switch;
                    }
                    s.m().n = 0;
                    s.m().child_args = Ptr::null();
                    if re.nsub == 1 {
                        s.m().child_args = s.child_arg.p();
                    } else if re.nsub > 1 {
                        s.m().child_args = rt::operator_new_array(rt::array_size::<i32>(re.nsub as usize, 0)).cast();
                    }
                }
                if re.nsub > 0 {
                    let sub = (*re).sub();
                    if s.n < re.nsub as i32 {
                        if use_copy && s.n > 0 && *sub.offset(s.n.wrapping_sub(1) as isize) == *sub.offset(s.n as isize)
                        {
                            *s.child_args.offset(s.n as isize).m() =
                                self.copy(*s.child_args.offset(s.n.wrapping_sub(1) as isize));
                            s.m().n = s.n.wrapping_add(1);
                        } else {
                            self.stack
                                .push::<16>(Ptr::to(&mut WalkState::<i32>::new(*sub.offset(s.n as isize), s.pre_arg)));
                        }
                        continue 'outer;
                    }
                }
                t = self.dyn_post_visit(re, s.parent_arg, s.pre_arg, s.child_args, s.n);
                if re.nsub > 1 {
                    if !s.child_args.is_null() {
                        rt::operator_delete_array(s.child_args.cast::<rt::c_void>());
                    }
                }
            }
            // We've finished stack.top().
            // Update next guy down.
            self.stack.pop::<16>();
            if self.stack.empty() {
                return t;
            }
            s = self.stack.top_mut::<16>();
            if !s.child_args.is_null() {
                *s.child_args.offset(s.n as isize).m() = t;
            } else {
                s.m().child_arg = t;
            }
            s.m().n = s.n.wrapping_add(1);
        }
    }
}

impl RegexpWalker<Ptr<PrefilterInfo>> {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_PREFILTER_INFO_VTABLE));
        self.m().stack = StackPrefilterInfo::new();
        self.m().stopped_early = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_WALKER_PREFILTER_INFO_VTABLE));
        self.reset::<10>();
        self.stack.destroy::<10, 10>();
    }

    pub unsafe fn walk_internal(
        &self,
        mut re: Ptr<Regexp>,
        top_arg: Ptr<PrefilterInfo>,
        use_copy: bool,
    ) -> Ptr<PrefilterInfo> {
        self.reset::<10>();
        if re.is_null() {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/walker-inl.h".as_ptr(),
                    165,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<10>(Ptr::new(rt::literal(b"Walk NULL\0"))));
            }
            return top_arg;
        }
        self.stack.push::<10>(Ptr::to(&mut WalkState::<Ptr<PrefilterInfo>>::new(re, top_arg)));
        let mut s = Ptr::<WalkState<Ptr<PrefilterInfo>>>::null();
        'outer: loop {
            let mut t = Ptr::<PrefilterInfo>::null();
            s = self.stack.top_mut::<10>();
            re = s.re;
            let on = s.n;
            'switch: {
                if on == -1 {
                    self.m().max_visits = self.max_visits.wrapping_sub(1);
                    if self.max_visits < 0 {
                        self.m().stopped_early = true;
                        t = self.p().cast::<InfoWalker>().short_visit(re, s.parent_arg);
                        break 'switch;
                    }
                    let mut stop = false;
                    s.m().pre_arg = self.pre_visit(re, s.parent_arg, stop.p());
                    if stop {
                        t = s.pre_arg;
                        break 'switch;
                    }
                    s.m().n = 0;
                    s.m().child_args = Ptr::null();
                    if re.nsub == 1 {
                        s.m().child_args = s.child_arg.p();
                    } else if re.nsub > 1 {
                        s.m().child_args =
                            rt::operator_new_array(rt::array_size::<Ptr<PrefilterInfo>>(re.nsub as usize, 0)).cast();
                    }
                }
                if re.nsub > 0 {
                    let sub = (*re).sub();
                    if s.n < re.nsub as i32 {
                        if use_copy && s.n > 0 && *sub.offset(s.n.wrapping_sub(1) as isize) == *sub.offset(s.n as isize)
                        {
                            *s.child_args.offset(s.n as isize).m() =
                                self.copy(*s.child_args.offset(s.n.wrapping_sub(1) as isize));
                            s.m().n = s.n.wrapping_add(1);
                        } else {
                            self.stack.push::<10>(Ptr::to(&mut WalkState::<Ptr<PrefilterInfo>>::new(
                                *sub.offset(s.n as isize),
                                s.pre_arg,
                            )));
                        }
                        continue 'outer;
                    }
                }
                t = self.dyn_post_visit_ptr(re, s.parent_arg, s.pre_arg, s.child_args, s.n);
                if re.nsub > 1 {
                    if !s.child_args.is_null() {
                        rt::operator_delete_array(s.child_args.cast::<rt::c_void>());
                    }
                }
            }
            // We've finished stack.top().
            // Update next guy down.
            self.stack.pop::<10>();
            if self.stack.empty() {
                return t;
            }
            s = self.stack.top_mut::<10>();
            if !s.child_args.is_null() {
                *s.child_args.offset(s.n as isize).m() = t;
            } else {
                s.m().child_arg = t;
            }
            s.m().n = s.n.wrapping_add(1);
        }
    }
}

rt::forward!(RegexpWalker<bool> as WalkInternal<bool>: walk_internal(&self, re: Ptr<Regexp>, top_arg: bool, use_copy: bool) -> bool = Self::walk_internal);
rt::forward!(RegexpWalker<i32> as WalkInternal<i32>: walk_internal(&self, re: Ptr<Regexp>, top_arg: i32, use_copy: bool) -> i32 = Self::walk_internal);
rt::forward!(RegexpWalker<Frag> as WalkInternal<Frag>: walk_internal(&self, re: Ptr<Regexp>, top_arg: Frag, use_copy: bool) -> Frag = Self::walk_internal);
rt::forward!(RegexpWalker<Ptr<PrefilterInfo>> as WalkInternal<Ptr<PrefilterInfo>>: walk_internal(&self, re: Ptr<Regexp>, top_arg: Ptr<PrefilterInfo>, use_copy: bool) -> Ptr<PrefilterInfo> = Self::walk_internal);
rt::forward!(RegexpWalker<Ptr<Regexp>> as WalkInternal<Ptr<Regexp>>: walk_internal(&self, re: Ptr<Regexp>, top_arg: Ptr<Regexp>, use_copy: bool) -> Ptr<Regexp> = Self::walk_internal);

pub trait WalkInternal<T>: Sized {
    unsafe fn walk_internal(&self, re: Ptr<Regexp>, top_arg: T, use_copy: bool) -> T;
}
