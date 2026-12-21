// Copyright 2021 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/reservation_offset_table.h

use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PoolOffsetLookup;
use rt::{Place as _, Ptr, Text as _};

/// The main purpose of the reservation offset table is to easily locate the
/// direct map reservation start address for any given address. There is one
/// entry in the table for each super page.
///
/// When PartitionAlloc reserves an address region it is always aligned to
/// super page boundary. However, in 32-bit mode, the size may not be aligned
/// super-page-aligned, so it may look like this:
///   |<--------- actual reservation size --------->|
///   +----------+----------+-----+-----------+-----+ - - - +
///   |SuperPage0|SuperPage1| ... |SuperPage K|SuperPage K+1|
///   +----------+----------+-----+-----------+-----+ - - -.+
///                                           |<-X->|<-Y*)->|
///
/// The table entries for reserved super pages say how many pages away from the
/// reservation the super page is:
///   +----------+----------+-----+-----------+-------------+
///   |Entry for |Entry for | ... |Entry for  |Entry for    |
///   |SuperPage0|SuperPage1|     |SuperPage K|SuperPage K+1|
///   +----------+----------+-----+-----------+-------------+
///   |     0    |    1     | ... |     K     |   K + 1     |
///   +----------+----------+-----+-----------+-------------+
///
/// For an address Z, the reservation start can be found using this formula:
///   ((Z >> kSuperPageShift) - (the entry for Z)) << kSuperPageShift
///
/// kOffsetTagNotAllocated is a special tag denoting that the super page isn't
/// allocated by PartitionAlloc and kOffsetTagNormalBuckets denotes that it is
/// used for a normal-bucket allocation, not for a direct-map allocation.
///
/// *) In 32-bit mode, Y is not used by PartitionAlloc, and cannot be used
///    until X is unreserved, because PartitionAlloc always uses kSuperPageSize
///    alignment when reserving address spaces. One can use check "is in pool?"
///    to further determine which part of the super page is used by
///    PartitionAlloc. This isn't a problem in 64-bit mode, where allocation
///    granularity is kSuperPageSize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReservationOffsetTable {
    pub table_begin: Ptr<u16>,
    pub offset_lookup: PoolOffsetLookup,
}
