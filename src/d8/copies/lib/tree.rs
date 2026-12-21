// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::tree::{__tree_iterator, __tree_node};
use crate::lib::utility::{PairIsolateConstFunction, PairStringPairConstCachedData};
use crate::opaque::{ValueTypeCachedData, ValueTypeFunction};
use rt::{Place as _, Ptr, Text as _};

rt::leads!(__tree_iterator<ValueTypeCachedData, Ptr<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>> => PairStringPairConstCachedData, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeFunction, Ptr<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>> => PairIsolateConstFunction, |this| this.arrow());
