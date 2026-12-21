// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::lib::initializer_list::initializer_list;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilderRecGroup;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetU32, ZoneVector};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetU32ZoneAllocator;
use rt::{Place as _, Ptr, Text as _};

impl ZoneVector<CopyAssignable> {
    /// Constructs a new vector and fills it with {size} elements, each
    /// having the value {def}.
    #[inline]
    pub unsafe fn with_size_and_def_copy_assignable(size: usize, def: Ptr<CopyAssignable>, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<CopyAssignable>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at_copy_assignable(p, def);
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with the contents of the given
    /// initializer list.
    #[inline]
    pub unsafe fn with_list_copy_assignable(list: initializer_list<CopyAssignable>, zone: Ptr<Zone>) -> Self {
        let mut this = Self { zone, data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null() };
        let size = list.size();
        if size > 0 {
            this.data = zone.allocate_array::<CopyAssignable>(size);
            this.copy_to_new_storage_src_copy_assignable(this.data, list.begin(), list.end());
        } else {
            this.data = Ptr::null();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    #[inline]
    pub unsafe fn construct_move_copy_assignable(&self, other: Ptr<Self>) {
        self.m().zone = Ptr::null();
        self.m().data = Ptr::null();
        self.m().end = Ptr::null();
        self.m().capacity = Ptr::null();
        self.assign_move_copy_assignable(other);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn assign_other_copy_assignable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let mut dst = self.data;
            while dst < self.end && src < other.end {
                *dst.m() = *src;
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < other.end {
                self.emplace_at_copy_assignable(dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            let old_end = self.end;
            self.m().end = dst;
            let mut p = self.end;
            while p < old_end {
                p.destroy();
                p = p.add(1);
            }
        } else {
            let mut p = self.data;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<CopyAssignable>(new_cap);
                self.copy_to_new_storage_src_copy_assignable(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_copy_assignable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // DCHECK_NE(this, &other);
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if self.zone.is_null() {
            self.m().zone = other.zone;
            // DCHECK_EQ(zone, other.zone);
        }
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
        self.m().data = other.data;
        self.m().end = other.end;
        self.m().capacity = other.capacity;
        // {other.zone} may stay.
        other.m().capacity = Ptr::null();
        other.m().end = Ptr::null();
        other.m().data = other.end;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_copy_assignable(&self, new_size: usize, value: Ptr<CopyAssignable>) {
        if self.capacity() >= new_size {
            let new_end = self.data.add(new_size);
            let assignable = self.data.add(self.size().min(new_size));
            let mut p = self.data;
            while p < assignable {
                self.copying_overwrite(p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                self.copy_to_new_storage_copy_assignable(p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            self.m().end = new_end;
        } else {
            self.clear_copy_assignable();
            self.ensure_capacity(new_size);
            let new_end = self.data.add(new_size);
            let mut p = self.data;
            while p < new_end {
                self.emplace_at_copy_assignable(p, value);
                p = p.add(1);
            }
            self.m().end = new_end;
        }
    }

    #[inline]
    pub unsafe fn clear_copy_assignable(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        self.m().end = self.data;
    }

    #[inline]
    pub unsafe fn insert_copy_assignable(
        &self,
        pos: Ptr<CopyAssignable>,
        first: Ptr<CopyAssignable>,
        last: Ptr<CopyAssignable>,
    ) -> Ptr<CopyAssignable> {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion(pos, count, assignable.p());
        self.copying_overwrite_with_src_end(position, first, first.add(assignable));
        self.copy_to_new_storage_src_copy_assignable(position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn insert_ptr_copy_assignable(
        &self,
        pos: Ptr<CopyAssignable>,
        count: usize,
        value: Ptr<CopyAssignable>,
    ) -> Ptr<CopyAssignable> {
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion(pos, count, assignable.p());
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            self.copying_overwrite(dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            self.emplace_at_copy_assignable(dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_copy_assignable(&self, dst: Ptr<CopyAssignable>, src: Ptr<CopyAssignable>) {
        self.emplace_at_copy_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_copy_assignable(&self, dst: Ptr<CopyAssignable>, src: Ptr<CopyAssignable>) {
        self.copy_to_new_storage_copy_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_copy_assignable(
        &self,
        mut dst: Ptr<CopyAssignable>,
        mut src: Ptr<CopyAssignable>,
        src_end: Ptr<CopyAssignable>,
    ) {
        while src < src_end {
            self.copy_to_new_storage_copy_assignable(dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_copy_assignable(
        &self,
        mut dst: Ptr<CopyAssignable>,
        mut src: Ptr<CopyAssignable>,
        src_end: Ptr<CopyAssignable>,
    ) {
        while src < src_end {
            self.move_to_new_storage_copy_assignable(dst, src);
            src.destroy();
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn erase_with_count_copy_assignable(
        &self,
        first: Ptr<CopyAssignable>,
        count: usize,
    ) -> Ptr<CopyAssignable> {
        // DCHECK(data <= first && first <= end());
        // DCHECK_LE(count, end() - first);
        let position = first;
        self.moving_overwrite_with_src_end(position, position.add(count), self.end_mut());
        let old_end = self.end_mut();
        self.m().end = self.end.offset((count as isize).wrapping_neg());
        let mut p = self.end;
        while p < old_end {
            p.destroy();
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn emplace_at_copy_assignable(&self, target: Ptr<CopyAssignable>, other: Ptr<CopyAssignable>) {
        target.construct_copy(other);
    }
}

impl ZoneVector<MoveAssignable> {
    #[inline]
    pub unsafe fn with_size_and_def_move_assignable(size: usize, def: Ptr<MoveAssignable>, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<MoveAssignable>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at_move_assignable(p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_list_move_assignable(list: initializer_list<MoveAssignable>, zone: Ptr<Zone>) -> Self {
        let mut this = Self { zone, data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null() };
        let size = list.size();
        if size > 0 {
            this.data = zone.allocate_array::<MoveAssignable>(size);
            this.copy_to_new_storage_src_move_assignable(this.data, list.begin(), list.end());
        } else {
            this.data = Ptr::null();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    #[inline]
    pub unsafe fn construct_move_move_assignable(&self, other: Ptr<Self>) {
        self.m().zone = Ptr::null();
        self.m().data = Ptr::null();
        self.m().end = Ptr::null();
        self.m().capacity = Ptr::null();
        self.assign_move_move_assignable(other);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }

    #[inline]
    pub unsafe fn assign_other_move_assignable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let mut dst = self.data;
            let mut p = self.data;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            while src < other.end {
                self.emplace_at_move_assignable(dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            self.m().end = dst;
        } else {
            let mut p = self.data;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<MoveAssignable>(new_cap);
                self.copy_to_new_storage_src_move_assignable(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_move_assignable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // DCHECK_NE(this, &other);
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if self.zone.is_null() {
            self.m().zone = other.zone;
            // DCHECK_EQ(zone, other.zone);
        }
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
        self.m().data = other.data;
        self.m().end = other.end;
        self.m().capacity = other.capacity;
        // {other.zone} may stay.
        other.m().capacity = Ptr::null();
        other.m().end = Ptr::null();
        other.m().data = other.end;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_assignable(&self, new_size: usize, value: Ptr<MoveAssignable>) {
        if self.capacity() >= new_size {
            let new_end = self.data.add(new_size);
            let assignable = self.data.add(self.size().min(new_size));
            let mut p = self.data;
            while p < assignable {
                self.copying_overwrite_move_assignable(p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                self.copy_to_new_storage_move_assignable(p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            self.m().end = new_end;
        } else {
            self.clear_move_assignable();
            self.ensure_capacity(new_size);
            let new_end = self.data.add(new_size);
            let mut p = self.data;
            while p < new_end {
                self.emplace_at_move_assignable(p, value);
                p = p.add(1);
            }
            self.m().end = new_end;
        }
    }

    #[inline]
    pub unsafe fn clear_move_assignable(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        self.m().end = self.data;
    }

    #[inline]
    pub unsafe fn insert_move_assignable(
        &self,
        pos: Ptr<MoveAssignable>,
        first: Ptr<MoveAssignable>,
        last: Ptr<MoveAssignable>,
    ) -> Ptr<MoveAssignable> {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion(pos, count, assignable.p());
        self.copying_overwrite_with_src_end(position, first, first.add(assignable));
        self.copy_to_new_storage_src_move_assignable(position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn insert_ptr_move_assignable(
        &self,
        pos: Ptr<MoveAssignable>,
        count: usize,
        value: Ptr<MoveAssignable>,
    ) -> Ptr<MoveAssignable> {
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion(pos, count, assignable.p());
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            self.copying_overwrite_move_assignable(dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            self.emplace_at_move_assignable(dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_move_assignable(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>) {
        self.emplace_at_move_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn copying_overwrite_move_assignable(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>) {
        dst.destroy();
        self.copy_to_new_storage_move_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn moving_overwrite_move_assignable(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>) {
        dst.assign_move(src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_move_assignable(
        &self,
        mut dst: Ptr<MoveAssignable>,
        mut src: Ptr<MoveAssignable>,
        src_end: Ptr<MoveAssignable>,
    ) {
        while src < src_end {
            self.copy_to_new_storage_move_assignable(dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_move_assignable(
        &self,
        mut dst: Ptr<MoveAssignable>,
        mut src: Ptr<MoveAssignable>,
        src_end: Ptr<MoveAssignable>,
    ) {
        while src < src_end {
            self.move_to_new_storage(dst, src);
            src.destroy();
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn erase_with_count_move_assignable(
        &self,
        first: Ptr<MoveAssignable>,
        count: usize,
    ) -> Ptr<MoveAssignable> {
        // DCHECK(data <= first && first <= end());
        // DCHECK_LE(count, end() - first);
        let position = first;
        self.moving_overwrite_with_src_end(position, position.add(count), self.end_mut());
        let old_end = self.end_mut();
        self.m().end = self.end.offset((count as isize).wrapping_neg());
        let mut p = self.end;
        while p < old_end {
            p.destroy();
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn emplace_at_move_assignable(&self, target: Ptr<MoveAssignable>, other: Ptr<MoveAssignable>) {
        target.construct_copy(other);
    }

    #[inline]
    pub unsafe fn emplace_at_move_assignable_move(&self, target: Ptr<MoveAssignable>, other: Ptr<MoveAssignable>) {
        target.construct_move(other);
    }
}

impl ZoneVector<NotAssignable> {
    #[inline]
    pub unsafe fn with_size_and_def_not_assignable(size: usize, def: Ptr<NotAssignable>, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<NotAssignable>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at_not_assignable(p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_list_not_assignable(list: initializer_list<NotAssignable>, zone: Ptr<Zone>) -> Self {
        let mut this = Self { zone, data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null() };
        let size = list.size();
        if size > 0 {
            this.data = zone.allocate_array::<NotAssignable>(size);
            this.copy_to_new_storage_src_not_assignable(this.data, list.begin(), list.end());
        } else {
            this.data = Ptr::null();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    #[inline]
    pub unsafe fn construct_move_not_assignable(&self, other: Ptr<Self>) {
        self.m().zone = Ptr::null();
        self.m().data = Ptr::null();
        self.m().end = Ptr::null();
        self.m().capacity = Ptr::null();
        self.assign_move_not_assignable(other);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }

    #[inline]
    pub unsafe fn assign_other_not_assignable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let mut dst = self.data;
            let mut p = self.data;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            while src < other.end {
                self.emplace_at_not_assignable(dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            self.m().end = dst;
        } else {
            let mut p = self.data;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<NotAssignable>(new_cap);
                self.copy_to_new_storage_src_not_assignable(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_not_assignable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // DCHECK_NE(this, &other);
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if self.zone.is_null() {
            self.m().zone = other.zone;
            // DCHECK_EQ(zone, other.zone);
        }
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
        self.m().data = other.data;
        self.m().end = other.end;
        self.m().capacity = other.capacity;
        // {other.zone} may stay.
        other.m().capacity = Ptr::null();
        other.m().end = Ptr::null();
        other.m().data = other.end;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_not_assignable(&self, new_size: usize, value: Ptr<NotAssignable>) {
        if self.capacity() >= new_size {
            let new_end = self.data.add(new_size);
            let assignable = self.data.add(self.size().min(new_size));
            let mut p = self.data;
            while p < assignable {
                self.copying_overwrite_not_assignable(p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                self.copy_to_new_storage_not_assignable(p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < self.end {
                p.destroy();
                p = p.add(1);
            }
            self.m().end = new_end;
        } else {
            self.clear_not_assignable();
            self.ensure_capacity(new_size);
            let new_end = self.data.add(new_size);
            let mut p = self.data;
            while p < new_end {
                self.emplace_at_not_assignable(p, value);
                p = p.add(1);
            }
            self.m().end = new_end;
        }
    }

    #[inline]
    pub unsafe fn clear_not_assignable(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        self.m().end = self.data;
    }

    #[inline]
    pub unsafe fn insert_not_assignable(
        &self,
        pos: Ptr<NotAssignable>,
        first: Ptr<NotAssignable>,
        last: Ptr<NotAssignable>,
    ) -> Ptr<NotAssignable> {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion(pos, count, assignable.p());
        self.copying_overwrite_with_src_end(position, first, first.add(assignable));
        self.copy_to_new_storage_src_not_assignable(position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn insert_ptr_not_assignable(
        &self,
        pos: Ptr<NotAssignable>,
        count: usize,
        value: Ptr<NotAssignable>,
    ) -> Ptr<NotAssignable> {
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion(pos, count, assignable.p());
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            self.copying_overwrite_not_assignable(dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            self.emplace_at_not_assignable(dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_not_assignable(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>) {
        self.emplace_at_not_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_not_assignable(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>) {
        self.copy_to_new_storage_not_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn copying_overwrite_not_assignable(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>) {
        dst.destroy();
        self.copy_to_new_storage_not_assignable(dst, src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_not_assignable(
        &self,
        mut dst: Ptr<NotAssignable>,
        mut src: Ptr<NotAssignable>,
        src_end: Ptr<NotAssignable>,
    ) {
        while src < src_end {
            self.copy_to_new_storage_not_assignable(dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_not_assignable(
        &self,
        mut dst: Ptr<NotAssignable>,
        mut src: Ptr<NotAssignable>,
        src_end: Ptr<NotAssignable>,
    ) {
        while src < src_end {
            self.move_to_new_storage_not_assignable(dst, src);
            src.destroy();
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn erase_with_count_not_assignable(
        &self,
        first: Ptr<NotAssignable>,
        count: usize,
    ) -> Ptr<NotAssignable> {
        // DCHECK(data <= first && first <= end());
        // DCHECK_LE(count, end() - first);
        let position = first;
        self.moving_overwrite_with_src_end(position, position.add(count), self.end_mut());
        let old_end = self.end_mut();
        self.m().end = self.end.offset((count as isize).wrapping_neg());
        let mut p = self.end;
        while p < old_end {
            p.destroy();
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn emplace_at_not_assignable(&self, target: Ptr<NotAssignable>, other: Ptr<NotAssignable>) {
        target.construct_copy(other);
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn resize_usize_usize(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, 0);
            p = p.add(1);
        }
        self.m().end = new_end;
    }
}

impl ZoneVector<WasmModuleBuilderRecGroup> {
    #[inline]
    pub unsafe fn emplace_back_rec_group_i32(
        &self,
        args: Ptr<i32>,
        args_2: Ptr<u32>,
    ) -> Ptr<WasmModuleBuilderRecGroup> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(WasmModuleBuilderRecGroup);
            v.start_index = *args as u32;
            v.size = *args_2;
            v
        });
        ptr
    }
}

/// A drop-in replacement for std::vector that uses a Zone for its allocations,
/// and (contrary to a std::vector subclass with custom allocator) gives us
/// precise control over its implementation and performance characteristics.
///
/// When working on this code, keep the following rules of thumb in mind:
/// - Everything between {data} and {end} (exclusive) is a live instance of T.
///   When writing to these slots, use the {CopyingOverwrite} or
///   {MovingOverwrite} helpers.
/// - Everything between {end} (inclusive) and {capacity} (exclusive) is
///   considered uninitialized memory. When writing to these slots, use the
///   {copy_to_new_storage} or {MoveToNewStorage} helpers. Obviously, also use
///   these helpers to initialize slots in newly allocated backing stores.
/// - When shrinking, call ~T on all slots between the new and the old position
///   of {end} to maintain the above invariant. Also call ~T on all slots in
///   discarded backing stores.
/// - The interface offered by {ZoneVector} should be a subset of
///   {std::vector}'s API, so that calling code doesn't need to be aware of
///   ZoneVector's implementation details and can assume standard C++ behavior.
///   (It's okay if we don't support everything that std::vector supports; we
///   can fill such gaps when use cases arise.)
impl rt::Destroy for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<CopyAssignable>) { ZoneVector::<CopyAssignable>::destroy(&*this) }
}

impl rt::Destroy for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<MoveAssignable>) { ZoneVector::<MoveAssignable>::destroy(&*this) }
}

impl rt::Destroy for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<NotAssignable>) { ZoneVector::<NotAssignable>::destroy(&*this) }
}

impl ZoneAbslFlatHashSetU32 {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        FlatHashSetU32ZoneAllocator::construct_copy(self, other.cast());
    }
}
