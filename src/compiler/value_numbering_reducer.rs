// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/value-numbering-reducer.cc, src/compiler/value-numbering-reducer.h

use std::ptr;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer {
    pub base: Reducer,
    pub entries: *mut *mut Node,
    pub capacity: usize,
    pub size: usize,
    pub temp_zone: *mut Zone,
    pub graph_zone: *mut Zone,
}

pub type ValueNumberingReducerEnum = u32;
impl ValueNumberingReducer {
    pub const INITIAL_CAPACITY: ValueNumberingReducerEnum = 256;

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"ValueNumberingReducer".as_ptr() }

    #[inline]
    pub unsafe fn temp_zone(this: *const Self) -> *mut Zone { (*this).temp_zone }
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
    unsafe fn destroy(this: *mut ValueNumberingReducer) { ValueNumberingReducer::destroy(this) }
}

pub static VALUE_NUMBERING_REDUCER_VTABLE: rt::Const<(rt::VTable<ValueNumberingReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueNumberingReducerVtable {
            destroy: ValueNumberingReducer::destroy,
            delete: |p0| unsafe {
                ValueNumberingReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: ValueNumberingReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: ValueNumberingReducer::reduce,
        },
    },));

impl ValueNumberingReducer {
    pub unsafe fn construct(this: *mut Self, temp_zone: *mut Zone, graph_zone: *mut Zone) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = rt::table!(VALUE_NUMBERING_REDUCER_VTABLE);
        (*this).entries = ptr::null_mut();
        (*this).capacity = 0;
        (*this).size = 0;
        (*this).temp_zone = temp_zone;
        (*this).graph_zone = graph_zone;
    }

    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !Operator::has_property(Node::op(node), OperatorProperty::Idempotent) {
            return Reducer::no_change();
        }
        let hash = NodeProperties::hash_code(node);
        if (*this).entries.is_null() {
            rt::dcheck!(0 == (*this).size);
            rt::dcheck!(0 == (*this).capacity);
            // Allocate the initial entries and insert the first entry.
            (*this).capacity = Self::INITIAL_CAPACITY as usize;
            (*this).entries = Zone::allocate_array::<*mut Node>(Self::temp_zone(this), Self::INITIAL_CAPACITY as usize);
            rt::memset_inline(
                (*this).entries as *mut rt::c_void,
                0i32,
                size_of::<*mut Node>() * Self::INITIAL_CAPACITY as usize,
            );
            *(*this).entries.add(hash & (Self::INITIAL_CAPACITY as i32 - 1) as usize) = node;
            (*this).size = 1;
            return Reducer::no_change();
        }
        rt::dcheck!((*this).size < (*this).capacity);
        rt::dcheck!((*this).size.wrapping_add((*this).size / 4) < (*this).capacity);
        let mask = (*this).capacity.wrapping_sub(1);
        let mut dead = (*this).capacity;
        let mut i = hash & mask;
        loop {
            'next: {
                let entry = *(*this).entries.add(i);
                if entry.is_null() {
                    if dead != (*this).capacity {
                        // Reuse dead entry that we discovered on the way.
                        *(*this).entries.add(dead) = node;
                    } else {
                        // Have to insert a new entry.
                        *(*this).entries.add(i) = node;
                        (*this).size = (*this).size.wrapping_add(1);
                        // Resize to keep load factor below 80%
                        if (*this).size.wrapping_add((*this).size / 4) >= (*this).capacity {
                            Self::grow(this);
                        }
                    }
                    rt::dcheck!((*this).size.wrapping_add((*this).size / 4) < (*this).capacity);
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
                            let other_entry = *(*this).entries.add(j);
                            if other_entry.is_null() {
                                // No collision, {node} is fine.
                                return Reducer::no_change();
                            }
                            if Node::is_dead(other_entry) {
                                break 'next2;
                            }
                            if other_entry == node {
                                // Collision with ourselves, doesn't count as a real collision.
                                // Opportunistically clean-up the duplicate entry if we're at the end
                                // of a bucket.
                                if (*(*this).entries.add(j.wrapping_add(1) & mask)).is_null() {
                                    *(*this).entries.add(j) = ptr::null_mut();
                                    (*this).size = (*this).size.wrapping_sub(1);
                                    return Reducer::no_change();
                                }
                                // Otherwise, keep searching for another collision.
                                break 'next2;
                            }
                            if NodeProperties::equals(other_entry, node) {
                                let reduction = Self::replace_if_types_match(this, node, other_entry);
                                if reduction.changed() {
                                    // Overwrite the colliding entry with the actual entry.
                                    *(*this).entries.add(i) = other_entry;
                                    // Opportunistically clean-up the duplicate entry if we're at the
                                    // end of a bucket.
                                    if (*(*this).entries.add(j.wrapping_add(1) & mask)).is_null() {
                                        *(*this).entries.add(j) = ptr::null_mut();
                                        (*this).size = (*this).size.wrapping_sub(1);
                                    }
                                }
                                return reduction;
                            }
                        }
                        j = j.wrapping_add(1) & mask;
                    }
                }
                // Skip dead entries, but remember their indices so we can reuse them.
                if Node::is_dead(entry) {
                    dead = i;
                    break 'next;
                }
                if NodeProperties::equals(entry, node) {
                    return Self::replace_if_types_match(this, node, entry);
                }
            }
            i = i.wrapping_add(1) & mask;
        }
    }

    pub unsafe fn replace_if_types_match(this: *mut Self, node: *mut Node, replacement: *mut Node) -> Reduction {
        // Make sure the replacement has at least as good type as the original node.
        if NodeProperties::is_typed(replacement) && NodeProperties::is_typed(node) {
            let replacement_type = NodeProperties::get_type(replacement);
            let node_type = NodeProperties::get_type(node);
            if !Type::is(&raw const replacement_type, node_type) {
                // Ideally, we would set an intersection of {replacement_type} and
                // {node_type} here. However, typing of NumberConstants assigns different
                // types to constants with the same value (it creates a fresh heap
                // number), which would make the intersection empty. To be safe, we use
                // the smaller type if the types are comparable.
                if Type::is(&raw const node_type, replacement_type) {
                    NodeProperties::set_type(replacement, node_type);
                } else {
                    // Types are not comparable => do not replace.
                    return Reducer::no_change();
                }
            }
        }
        Reducer::replace(replacement)
    }

    pub unsafe fn grow(this: *mut Self) {
        // Allocate a new block of entries double the previous capacity.
        let old_entries = (*this).entries;
        let old_capacity = (*this).capacity;
        (*this).capacity = (*this).capacity.wrapping_mul(2);
        (*this).entries = Zone::allocate_array::<*mut Node>(Self::temp_zone(this), (*this).capacity);
        rt::memset((*this).entries as *mut rt::c_void, 0i32, size_of::<*mut Node>().wrapping_mul((*this).capacity));
        (*this).size = 0;
        let mask = (*this).capacity.wrapping_sub(1);
        // Insert the old entries into the new block (skipping dead nodes).
        for i in 0..old_capacity {
            let old_entry = *old_entries.add(i);
            if old_entry.is_null() || Node::is_dead(old_entry) {
                continue;
            }
            let mut j = NodeProperties::hash_code(old_entry) & mask;
            loop {
                let entry = *(*this).entries.add(j);
                if entry == old_entry {
                    // Skip duplicate of the old entry.
                    break;
                }
                if entry.is_null() {
                    *(*this).entries.add(j) = old_entry;
                    (*this).size = (*this).size.wrapping_add(1);
                    break;
                }
                j = j.wrapping_add(1) & mask;
            }
        }
    }
}
