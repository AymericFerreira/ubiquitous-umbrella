use super::Solid;

impl Solid {
    /// Returns the volume of the boxes that are fully inside, and the volume
    /// of all the boxes. The volume of the solid is between the two.
    pub(crate) fn size_bounds(&self) -> [f64; 2] {
        let mut full = 0.0;
        let mut all = 0.0;
        for slab in &self.slabs {
            let volume = slab.size[0] * slab.size[1] * slab.size[2];
            all += volume;
            if slab.first == slab.last && slab.starts_inside {
                full += volume;
            }
        }
        [full, all]
    }
}
