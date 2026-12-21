// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/value-numbering-reducer.cc, src/compiler/value-numbering-reducer.h

use std::ptr;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer {
    pub base: Reducer,
    pub entries: Ptr<Ptr<Node>>,
    pub capacity: usize,
    pub size: usize,
    pub temp_zone: Ptr<Zone>,
    pub graph_zone: Ptr<Zone>,
}

rt::derives!(ValueNumberingReducer, base: Reducer);

pub type ValueNumberingReducerEnum = u32;
impl ValueNumberingReducer {
    pub const INITIAL_CAPACITY: ValueNumberingReducerEnum = 256;

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"ValueNumberingReducer".p() }

    #[inline]
    pub unsafe fn temp_zone(&self) -> Ptr<Zone> { self.temp_zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducer),
    pub delete: unsafe fn(*mut ValueNumberingReducer),
    pub reducer_name: unsafe fn(*const ValueNumberingReducer) -> *const i8,
    pub finalize: unsafe fn(*mut ValueNumberingReducer),
    pub reduce: unsafe fn(*mut ValueNumberingReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for ValueNumberingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueNumberingReducer) { ValueNumberingReducer::destroy(&*this) }
}

pub static VALUE_NUMBERING_REDUCER_VTABLE: rt::Const<(rt::VTable<ValueNumberingReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueNumberingReducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl ValueNumberingReducer {
    pub unsafe fn construct(&self, temp_zone: Ptr<Zone>, graph_zone: Ptr<Zone>) {
        *self.p().cast::<Reducer>().m() = Reducer::new();
        self.m().vptr = Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_VTABLE));
        self.m().entries = Ptr::null();
        self.m().capacity = 0;
        self.m().size = 0;
        self.m().temp_zone = temp_zone;
        self.m().graph_zone = graph_zone;
    }

    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if !node.op().has_property(OperatorProperty::Idempotent) {
            return Reducer::no_change();
        }
        let hash = NodeProperties::hash_code(node);
        if self.entries.is_null() {
            rt::dcheck!(0 == self.size);
            rt::dcheck!(0 == self.capacity);
            // Allocate the initial entries and insert the first entry.
            self.m().capacity = Self::INITIAL_CAPACITY as usize;
            self.m().entries = self.temp_zone().allocate_array::<Ptr<Node>>(Self::INITIAL_CAPACITY as usize);
            rt::memset_inline(
                self.entries.cast::<rt::c_void>(),
                0i32,
                size_of::<Ptr<Node>>() * Self::INITIAL_CAPACITY as usize,
            );
            *self.entries.add(hash & (Self::INITIAL_CAPACITY as i32 - 1) as usize).m() = node;
            self.m().size = 1;
            return Reducer::no_change();
        }
        rt::dcheck!(self.size < self.capacity);
        rt::dcheck!(self.size.wrapping_add(self.size / 4) < self.capacity);
        let mask = self.capacity.wrapping_sub(1);
        let mut dead = self.capacity;
        let mut i = hash & mask;
        loop {
            'next: {
                let entry = *self.entries.add(i);
                if entry.is_null() {
                    if dead != self.capacity {
                        // Reuse dead entry that we discovered on the way.
                        *self.entries.add(dead).m() = node;
                    } else {
                        // Have to insert a new entry.
                        *self.entries.add(i).m() = node;
                        self.m().size = self.size.wrapping_add(1);
                        // Resize to keep load factor below 80%
                        if self.size.wrapping_add(self.size / 4) >= self.capacity {
                            self.grow();
                        }
                    }
                    rt::dcheck!(self.size.wrapping_add(self.size / 4) < self.capacity);
                    return Reducer::no_change();
                }
                if entry == node {
                    // We need to check for a certain class of collisions here. Imagine the
                    // following scenario:
                    //
                    //  1. We insert node1 with op1 and certain inputs at index i.
                    //  2. We insert node2 with op2 and certain inputs at index i+1.
                    //  3. Some other reducer changes node1 to op2 and the inputs from node2.
                    //
                    // Now we are called again to reduce node1, and we would return no_change
                    // in this case because we find node1 first, but what we should actually
                    // do is return replace(node2) instead.
                    let mut j = i.wrapping_add(1) & mask;
                    loop {
                        'next2: {
                            let other_entry = *self.entries.add(j);
                            if other_entry.is_null() {
                                // No collision, {node} is fine.
                                return Reducer::no_change();
                            }
                            if other_entry.is_dead() {
                                break 'next2;
                            }
                            if other_entry == node {
                                // Collision with ourselves, doesn't count as a real collision.
                                // Opportunistically clean-up the duplicate entry if we're at the end
                                // of a bucket.
                                if (*self.entries.add(j.wrapping_add(1) & mask)).is_null() {
                                    *self.entries.add(j).m() = Ptr::null();
                                    self.m().size = self.size.wrapping_sub(1);
                                    return Reducer::no_change();
                                }
                                // Otherwise, keep searching for another collision.
                                break 'next2;
                            }
                            if NodeProperties::equals(other_entry, node) {
                                let reduction = self.replace_if_types_match(node, other_entry);
                                if reduction.changed() {
                                    // Overwrite the colliding entry with the actual entry.
                                    *self.entries.add(i).m() = other_entry;
                                    // Opportunistically clean-up the duplicate entry if we're at the
                                    // end of a bucket.
                                    if (*self.entries.add(j.wrapping_add(1) & mask)).is_null() {
                                        *self.entries.add(j).m() = Ptr::null();
                                        self.m().size = self.size.wrapping_sub(1);
                                    }
                                }
                                return reduction;
                            }
                        }
                        j = j.wrapping_add(1) & mask;
                    }
                }
                // Skip dead entries, but remember their indices so we can reuse them.
                if entry.is_dead() {
                    dead = i;
                    break 'next;
                }
                if NodeProperties::equals(entry, node) {
                    return self.replace_if_types_match(node, entry);
                }
            }
            i = i.wrapping_add(1) & mask;
        }
    }

    pub unsafe fn replace_if_types_match(&self, node: Ptr<Node>, replacement: Ptr<Node>) -> Reduction {
        // Make sure the replacement has at least as good type as the original node.
        if NodeProperties::is_typed(replacement) && NodeProperties::is_typed(node) {
            let replacement_type = NodeProperties::get_type(replacement);
            let node_type = NodeProperties::get_type(node);
            if !replacement_type.is(node_type) {
                // Ideally, we would set an intersection of {replacement_type} and
                // {node_type} here. However, typing of NumberConstants assigns different
                // types to constants with the same value (it creates a fresh heap
                // number), which would make the intersection empty. To be safe, we use
                // the smaller type if the types are comparable.
                if node_type.is(replacement_type) {
                    NodeProperties::set_type(replacement, node_type);
                } else {
                    // Types are not comparable => do not replace.
                    return Reducer::no_change();
                }
            }
        }
        Reducer::replace(replacement)
    }

    pub unsafe fn grow(&self) {
        // Allocate a new block of entries double the previous capacity.
        let old_entries = self.entries;
        let old_capacity = self.capacity;
        self.m().capacity = self.capacity.wrapping_mul(2);
        self.m().entries = self.temp_zone().allocate_array::<Ptr<Node>>(self.capacity);
        rt::memset(self.entries.cast::<rt::c_void>(), 0i32, size_of::<Ptr<Node>>().wrapping_mul(self.capacity));
        self.m().size = 0;
        let mask = self.capacity.wrapping_sub(1);
        // Insert the old entries into the new block (skipping dead nodes).
        for i in 0..old_capacity {
            let old_entry = *old_entries.add(i);
            if old_entry.is_null() || old_entry.is_dead() {
                continue;
            }
            let mut j = NodeProperties::hash_code(old_entry) & mask;
            loop {
                let entry = *self.entries.add(j);
                if entry == old_entry {
                    // Skip duplicate of the old entry.
                    break;
                }
                if entry.is_null() {
                    *self.entries.add(j).m() = old_entry;
                    self.m().size = self.size.wrapping_add(1);
                    break;
                }
                j = j.wrapping_add(1) & mask;
            }
        }
    }
}
