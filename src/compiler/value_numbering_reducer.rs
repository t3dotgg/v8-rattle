// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/value-numbering-reducer.cc, src/compiler/value-numbering-reducer.h

use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;

impl ValueNumberingReducer {
    pub unsafe fn ctor(this: *mut Self, temp_zone: *mut Zone, graph_zone: *mut Zone) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const ValueNumberingReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).entries_ = std::ptr::null_mut::<*mut Node>();
        (*this).capacity_ = 0;
        (*this).size_ = 0;
        (*this).temp_zone_ = temp_zone;
        (*this).graph_zone_ = graph_zone;
    }

    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !Operator::HasProperty(Node::op(node), Operator::kIdempotent) {
            return Reducer::NoChange();
        }
        let hash = NodeProperties::HashCode(node);
        if (*this).entries_.is_null() {
            // Allocate the initial entries and insert the first entry.
            (*this).capacity_ = Self::kInitialCapacity as usize;
            (*this).entries_ = Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f(
                Self::temp_zone(this),
                Self::kInitialCapacity as usize,
            );
            rt::memset_inline(
                (*this).entries_ as *mut rt::c_void,
                0i32,
                size_of::<*mut Node>() * Self::kInitialCapacity as usize,
            );
            *(*this).entries_.add(hash & (Self::kInitialCapacity as i32 - 1) as usize) = node;
            (*this).size_ = 1;
            return Reducer::NoChange();
        }
        let mask: usize = (*this).capacity_.wrapping_sub(1);
        let mut dead = (*this).capacity_;
        let mut i: usize = hash & mask;
        loop {
            'next: {
                let entry = *(*this).entries_.add(i);
                if entry.is_null() {
                    if dead != (*this).capacity_ {
                        // Reuse dead entry that we discovered on the way.
                        *(*this).entries_.add(dead) = node;
                    } else {
                        // Have to insert a new entry.
                        *(*this).entries_.add(i) = node;
                        (*this).size_ = (*this).size_.wrapping_add(1);
                        // Resize to keep load factor below 80%
                        if (*this).size_.wrapping_add((*this).size_ / 4) >= (*this).capacity_ {
                            Self::Grow(this);
                        }
                    }
                    return Reducer::NoChange();
                }
                if entry == node {
                    // We need to check for a certain class of collisions here. Imagine the
                    // following scenario:
                    //
                    //  1. We insert node1 with op1 and certain inputs at index i.
                    //  2. We insert node2 with op2 and certain inputs at index i+1.
                    //  3. Some other reducer changes node1 to op2 and the inputs from node2.
                    //
                    // Now we are called again to reduce node1, and we would return NoChange
                    // in this case because we find node1 first, but what we should actually
                    // do is return Replace(node2) instead.
                    let mut j: usize = i.wrapping_add(1) & mask;
                    loop {
                        'next2: {
                            let other_entry = *(*this).entries_.add(j);
                            if other_entry.is_null() {
                                // No collision, {node} is fine.
                                return Reducer::NoChange();
                            }
                            if Node::IsDead(other_entry) {
                                break 'next2;
                            }
                            if other_entry == node {
                                // Collision with ourselves, doesn't count as a real collision.
                                // Opportunistically clean-up the duplicate entry if we're at the end
                                // of a bucket.
                                if (*(*this).entries_.add(j.wrapping_add(1) & mask)).is_null() {
                                    *(*this).entries_.add(j) = std::ptr::null_mut::<Node>();
                                    (*this).size_ = (*this).size_.wrapping_sub(1);
                                    return Reducer::NoChange();
                                }
                                // Otherwise, keep searching for another collision.
                                break 'next2;
                            }
                            if NodeProperties::Equals(other_entry, node) {
                                let reduction = Self::ReplaceIfTypesMatch(this, node, other_entry);
                                if reduction.Changed() {
                                    // Overwrite the colliding entry with the actual entry.
                                    *(*this).entries_.add(i) = other_entry;
                                    // Opportunistically clean-up the duplicate entry if we're at the
                                    // end of a bucket.
                                    if (*(*this).entries_.add(j.wrapping_add(1) & mask)).is_null() {
                                        *(*this).entries_.add(j) = std::ptr::null_mut::<Node>();
                                        (*this).size_ = (*this).size_.wrapping_sub(1);
                                    }
                                }
                                return reduction;
                            }
                        }
                        j = j.wrapping_add(1) & mask;
                    }
                }
                // Skip dead entries, but remember their indices so we can reuse them.
                if Node::IsDead(entry) {
                    dead = i;
                    break 'next;
                }
                if NodeProperties::Equals(entry, node) {
                    return Self::ReplaceIfTypesMatch(this, node, entry);
                }
            }
            i = i.wrapping_add(1) & mask;
        }
    }

    pub unsafe fn ReplaceIfTypesMatch(this: *mut Self, node: *mut Node, replacement: *mut Node) -> Reduction {
        // Make sure the replacement has at least as good type as the original node.
        if NodeProperties::IsTyped(replacement) && NodeProperties::IsTyped(node) {
            let replacement_type = NodeProperties::GetType(replacement);
            let node_type = NodeProperties::GetType(node);
            if !Type::Is(&raw const replacement_type, node_type) {
                // Ideally, we would set an intersection of {replacement_type} and
                // {node_type} here. However, typing of NumberConstants assigns different
                // types to constants with the same value (it creates a fresh heap
                // number), which would make the intersection empty. To be safe, we use
                // the smaller type if the types are comparable.
                if Type::Is(&raw const node_type, replacement_type) {
                    NodeProperties::SetType(replacement, node_type);
                } else {
                    // Types are not comparable => do not replace.
                    return Reducer::NoChange();
                }
            }
        }
        Reducer::Replace(replacement)
    }

    pub unsafe fn Grow(this: *mut Self) {
        // Allocate a new block of entries double the previous capacity.
        let old_entries = (*this).entries_;
        let old_capacity = (*this).capacity_;
        (*this).capacity_ = (*this).capacity_.wrapping_mul(2);
        (*this).entries_ = Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f(
            Self::temp_zone(this),
            (*this).capacity_,
        );
        rt::memset((*this).entries_ as *mut rt::c_void, 0i32, size_of::<*mut Node>().wrapping_mul((*this).capacity_));
        (*this).size_ = 0;
        let mask: usize = (*this).capacity_.wrapping_sub(1);
        // Insert the old entries into the new block (skipping dead nodes).
        for i in 0..old_capacity {
            let old_entry = *old_entries.add(i);
            if old_entry.is_null() || Node::IsDead(old_entry) {
                continue;
            }
            let mut j: usize = NodeProperties::HashCode(old_entry) & mask;
            loop {
                let entry = *(*this).entries_.add(j);
                if entry == old_entry {
                    // Skip duplicate of the old entry.
                    break;
                }
                if entry.is_null() {
                    *(*this).entries_.add(j) = old_entry;
                    (*this).size_ = (*this).size_.wrapping_add(1);
                    break;
                }
                j = j.wrapping_add(1) & mask;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer {
    pub base: Reducer,
    pub entries_: *mut *mut Node,
    pub capacity_: usize,
    pub size_: usize,
    pub temp_zone_: *mut Zone,
    pub graph_zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducer),
    pub delete: unsafe fn(*mut ValueNumberingReducer),
    pub reducer_name: unsafe fn(*const ValueNumberingReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut ValueNumberingReducer),
    pub Reduce: unsafe fn(*mut ValueNumberingReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for ValueNumberingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueNumberingReducer) { ValueNumberingReducer::dtor(this) }
}

pub static ValueNumberingReducer_VTABLE: rt::Const<(rt::VTable<ValueNumberingReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueNumberingReducer_vtable {
            destroy: ValueNumberingReducer::dtor,
            delete: |p0| unsafe {
                ValueNumberingReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: ValueNumberingReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: ValueNumberingReducer::Reduce,
        },
    },));

impl ValueNumberingReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"ValueNumberingReducer".as_ptr() }
}

pub type ValueNumberingReducer_Enum = u32;
impl ValueNumberingReducer {
    pub const kInitialCapacity: ValueNumberingReducer_Enum = 256;

    #[inline]
    pub unsafe fn temp_zone(this: *const Self) -> *mut Zone { (*this).temp_zone_ }
}
