// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::string::{ConsString, InternalizedString, String, StringShape, ThinString};
use crate::src::objects::tagged::Tagged;

impl String {
    // Flattens the string.  Checks first inline to see if it is
    // necessary. The given `string` is in-place flattened, i.e. both
    //
    //   `t = String::flatten(s); s->is_flat()` and
    //   `t = String::flatten(s); t->is_flat()`
    //
    // hold. `t` may be an unwrapped but semantically equivalent component of `s`.
    //
    // Non-flat ConsStrings are physically flattened by allocating a sequential
    // string with the same data as the given string. The input `string` is
    // mutated to a degenerate form, where the first component is the new
    // sequential string and the second component is the empty string.  This form
    // is considered flat, i.e. the string is in-place flattened.
    //
    // Degenerate cons strings are handled specially by the garbage
    // collector (see is_shortcut_candidate).

    /// Note that regexp_exec_internal currently relies on this to in-place flatten
    /// the input `string`.
    /// static
    #[inline(always)]
    pub unsafe fn flatten_isolate_cons_string_direct_handle(
        isolate: *mut Isolate,
        string: DirectHandle<ConsString>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let mut s = <Tagged<Self>>::from_tagged::<ConsString>(string.deref());
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return DirectHandle::<Self>::from_direct_handle_cons_string(string);
        }
        if shape.is_cons() {
            let cons = cast::<Tagged<Self>, Tagged<ConsString>, ConsString, Self>(s);
            if !ConsString::is_flat(cons.arrow()) {
                let result = Self::slow_flatten_direct_handle(
                    isolate,
                    cast::<DirectHandle<ConsString>, DirectHandle<ConsString>, ConsString, ConsString>(string),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.arrow());
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            <Tagged<Self>>::assign::<Tagged<InternalizedString>, InternalizedString>(
                &raw mut s,
                ThinString::actual(cast::<Tagged<Self>, Tagged<ThinString>, ThinString, Self>(s).arrow()),
            );
        }
        DirectHandle::with_object(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn flatten_isolate_cons_string_handle(
        isolate: *mut Isolate,
        string: Handle<ConsString>,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let mut s = <Tagged<Self>>::from_tagged::<ConsString>(string.deref());
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return Handle::from_handle::<ConsString>(string);
        }
        if shape.is_cons() {
            let cons = cast::<Tagged<Self>, Tagged<ConsString>, ConsString, Self>(s);
            if !ConsString::is_flat(cons.arrow()) {
                let result = Self::slow_flatten_handle(
                    isolate,
                    cast::<Handle<ConsString>, Handle<ConsString>, ConsString, ConsString>(string),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.arrow());
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            <Tagged<Self>>::assign::<Tagged<InternalizedString>, InternalizedString>(
                &raw mut s,
                ThinString::actual(cast::<Tagged<Self>, Tagged<ThinString>, ThinString, Self>(s).arrow()),
            );
        }
        Handle::with_object(s, isolate)
    }
}
