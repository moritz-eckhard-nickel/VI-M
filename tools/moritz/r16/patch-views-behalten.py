"""Patch (lokal, 2026-12-02): Puffer-Views von Titelspeicher ueber Aufnahmen (Listen) hinweg behalten.
Aendert E:/gta6/r25/crates/victory-gpu/src/descriptor/host.rs und descriptor.rs. Aufruf: python patch-views-behalten.py
"""
base = "E:/gta6/r25/crates/victory-gpu/src/"


def patch(path, pairs):
    s = open(base + path, encoding="utf-8", newline="").read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:70])
        s = s.replace(old, new)
    open(base + path, "w", encoding="utf-8", newline="").write(s)


HOST = [
    # view_home: sagt, wenn die View eine Kopie ihrer eigenen Bytes bekommt
    (
        """    if !off_elements(offset, stride, raw, element) {
        return shadow;
    }
    crate::shadow::exact(start, len).unwrap_or(shadow)
}""",
        """    if !off_elements(offset, stride, raw, element) {
        return shadow;
    }
    match crate::shadow::exact(start, len) {
        Some(own) => {
            // (Such a copy is recycled on its own terms: a view on it is not kept past its
            // recording, [`ListViews::carry_over`].)
            VIEW_OWN_BYTES.set(true);
            own
        }
        None => shadow,
    }
}

thread_local! {
    /// [`view_home`] gave a view a copy of its own bytes on this thread, since this was last
    /// put back.
    static VIEW_OWN_BYTES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}""",
    ),
    (
        """    stride_word: u32,
    kept: Kept,
    listed: Listed,
}
""",
        """    stride_word: u32,
    kept: Kept,
    listed: Listed,
    /// For a view the thread keeps past its recording ([`ListViews::carry_over`]): what its
    /// host copy was found by when it was made (`crate::shadow::buffers_stamp` of the address
    /// it was looked up at, `crate::shadow::windows_stamp`, that address).
    keep: Option<(u64, u64, u64)>,
}
""",
    ),
    (
        """    /// Descriptors copied out of `made` for the recording ([`LIST_VIEW_STATS`]).
    copied: std::cell::Cell<u64>,
}

/// For the frame line, since the last one: views made for a recording, descriptors copied
/// from those, recordings that made any. Added to when a thread goes on to its next recording.
pub(crate) static LIST_VIEW_STATS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
""",
        """    /// Descriptors copied out of `made` for the recording ([`LIST_VIEW_STATS`]).
    copied: std::cell::Cell<u64>,
    /// Views made in the recording, and those it took over from the one before.
    made_new: u64,
    carried: u64,
    /// The first slot never given out, and slots given back by views that went.
    next: u32,
    free: Vec<u32>,
}

/// For the frame line, since the last one: views made for a recording, descriptors copied
/// from a recording's views, recordings that had any, views a recording took over from the one
/// before. Added to when a thread goes on to its next recording.
pub(crate) static LIST_VIEW_STATS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Whether a view of a title buffer by address (a placed buffer view read by shaders) that a
/// thread made for one recording is kept for its next ones, while the copy it was made on is
/// still the one an ask finds (`VICTORY_LIST_VIEWS_KEEP=0`: every recording makes all its
/// views anew, as before).
///
/// A recording made 330 views on average and a frame has some 90 recordings that make any:
/// 30,000 views a frame (open world, 2026-12-02), most of them the same placed buffers found
/// and made again (`make_twinned`: 16 % of the translating threads' time, `buffer_srv` 12 %).
fn list_views_keep() -> bool {
    crate::toggled!("VICTORY_LIST_VIEWS_KEEP")
}
""",
    ),
    (
        """            Some(ListViews { recording: 0, heap, step, start, made: Default::default(), copied: Default::default() })""",
        """            Some(ListViews {
                recording: 0,
                heap,
                step,
                start,
                made: Default::default(),
                copied: Default::default(),
                made_new: 0,
                carried: 0,
                next: 0,
                free: Vec::new(),
            })""",
    ),
    (
        """        D3D12_CPU_DESCRIPTOR_HANDLE { ptr: self.start + i as usize * self.step }
    }
}

thread_local! {
    static LIST_VIEWS:""",
        """        D3D12_CPU_DESCRIPTOR_HANDLE { ptr: self.start + i as usize * self.step }
    }

    /// The views kept past a recording at most: more, and the next recording begins with none.
    const KEPT_MOST: usize = 3072;

    /// A pair of slots (a view's and its raw twin's) nothing uses; none when all are taken.
    fn take_slot(&mut self) -> Option<u32> {
        self.free.pop().or_else(|| {
            let at = self.next;
            (at + 1 < Self::SLOTS).then(|| {
                self.next += 2;
                at
            })
        })
    }

    /// The thread goes on to another recording: of the views made so far those stay that are
    /// kept past a recording ([`ListView::keep`]) and whose host copy an ask would still find
    /// as it did; what the last recording knew of them (brought up to date, told as a
    /// table's) is forgotten, so the new one goes through them once as through a view it
    /// makes. The others go, and their slots are given back.
    fn carry_over(&mut self) {
        if !list_views_keep() || self.made.len() > Self::KEPT_MOST {
            self.made.clear();
            self.free.clear();
            self.next = 0;
            self.carried = 0;
            return;
        }
        let windows = crate::shadow::windows_stamp();
        let free = &mut self.free;
        self.made.retain(|_, made| {
            let stays = made
                .keep
                .is_some_and(|(buffers, then, address)| then == windows && crate::shadow::buffers_stamp(address) == buffers);
            if stays {
                made.listed.ready = (0, 0, false);
                made.listed.tabled = None;
            } else {
                free.push(made.at);
            }
            stays
        });
        self.carried = self.made.len() as u64;
        if self.made.is_empty() {
            self.free.clear();
            self.next = 0;
        }
    }
}

thread_local! {
    static LIST_VIEWS:""",
    ),
    (
        """                if !views.made.is_empty() {
                    use std::sync::atomic::Ordering::Relaxed;
                    LIST_VIEW_STATS[0].fetch_add(views.made.len() as u64, Relaxed);
                    LIST_VIEW_STATS[1].fetch_add(views.copied.take(), Relaxed);
                    LIST_VIEW_STATS[2].fetch_add(1, Relaxed);
                }
                views.recording = recording;
                views.made.clear();
            }""",
        """                if views.copied.get() > 0 {
                    use std::sync::atomic::Ordering::Relaxed;
                    LIST_VIEW_STATS[0].fetch_add(std::mem::take(&mut views.made_new), Relaxed);
                    LIST_VIEW_STATS[1].fetch_add(views.copied.take(), Relaxed);
                    LIST_VIEW_STATS[2].fetch_add(1, Relaxed);
                    LIST_VIEW_STATS[3].fetch_add(views.carried, Relaxed);
                }
                views.recording = recording;
                views.carry_over();
            }""",
    ),
    (
        """            let view = super::view_at(words[1], words[2])?;
            let at = 2 * views.made.len() as u32;
            // (A constant buffer's bytes are copied for each draw; the host
            // structure of a ray-tracing structure's view may change with a
            // build in the same list.)
            if at >= ListViews::SLOTS
                || matches!(view, View::Constant(..))
                || tlas_view_va(&view).is_some()
            {
                return None;
            }
            // List views can be reused across heaps. Only make a twin when
            // the shader translator can address the host's twin region.
            let twin_slot = (victory_shader::emit::raw_views() != 0).then(|| views.slot(at + 1));
            let twin = twin_slot.is_some() && twinned(&view);
            let kept = make_twinned(&view, views.slot(at), twin_slot)?;
            let stride_word = view_stride_word(&view);""",
        """            let view = super::view_at(words[1], words[2])?;
            // (A constant buffer's bytes are copied for each draw; the host
            // structure of a ray-tracing structure's view may change with a
            // build in the same list.)
            if matches!(view, View::Constant(..)) || tlas_view_va(&view).is_some() {
                return None;
            }
            let at = views.take_slot()?;
            // Kept past this recording: a buffer view of title memory by address that shaders
            // read. What its copy is found by is read before the copy is looked for: a change
            // meanwhile leaves a stamp of before, and the view goes with its recording.
            let keep = (list_views_keep() && matches!(&view, View::Placed(false, resource, _) if resource[0] == 1))
                .then(|| buffer_extent(&view))
                .flatten()
                .map(|(address, _)| (crate::shadow::buffers_stamp(address), crate::shadow::windows_stamp(), address));
            // List views can be reused across heaps. Only make a twin when
            // the shader translator can address the host's twin region.
            let twin_slot = (victory_shader::emit::raw_views() != 0).then(|| views.slot(at + 1));
            let twin = twin_slot.is_some() && twinned(&view);
            VIEW_OWN_BYTES.set(false);
            let Some(kept) = make_twinned(&view, views.slot(at), twin_slot) else {
                views.free.push(at);
                return None;
            };
            // (Not one on a copy of its own bytes, which is recycled on its own terms.)
            let keep = keep.filter(|_| !VIEW_OWN_BYTES.replace(false));
            views.made_new += 1;
            let stride_word = view_stride_word(&view);""",
    ),
    (
        """            let entry = ListView { view, at, twin, stride_word, kept, listed };""",
        """            let entry = ListView { view, at, twin, stride_word, kept, listed, keep };""",
    ),
]

DESC = [
    (
        """    let [made, copied, recordings] = [0, 1, 2].map(|i| host::LIST_VIEW_STATS[i].swap(0, std::sync::atomic::Ordering::Relaxed));
    if recordings > 0 {
        tracing::info!(
            "views made once for a recording (VICTORY_LIST_VIEWS) per frame: {:.0} made in {:.0} recordings, {:.0} descriptors copied from them",
            made as f64 / frames,
            recordings as f64 / frames,
            copied as f64 / frames
        );
    }""",
        """    let [made, copied, recordings, carried] = [0, 1, 2, 3].map(|i| host::LIST_VIEW_STATS[i].swap(0, std::sync::atomic::Ordering::Relaxed));
    if recordings > 0 {
        tracing::info!(
            "views made once for a recording (VICTORY_LIST_VIEWS) per frame: {:.0} made in {:.0} recordings, {:.0} descriptors copied from them; \\
             {:.0} taken over from the recording before (VICTORY_LIST_VIEWS_KEEP)",
            made as f64 / frames,
            recordings as f64 / frames,
            copied as f64 / frames,
            carried as f64 / frames
        );
    }""",
    ),
]

patch("descriptor/host.rs", HOST)
patch("descriptor.rs", DESC)
print("ok")
