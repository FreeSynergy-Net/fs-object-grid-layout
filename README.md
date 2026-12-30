# fs-object-grid-layout

The layout a person sets for one grid, as a value kind of the object contract (`fs-core-objects`): which columns are hidden, in what order the others stand and how much room each takes. The crate brings the kind `GridLayoutKind`, its value `GridLayout` (entries by the stable id of a column), the room value `ColumnWidth`, the text form (`to_text`, `parse`: one line per column) and the key `GridKey` of the layout of one grid (`kind id as written / frontend / grid`).

It is the one home of the stored shape: the settings module that stores a layout and the compositor that applies it both depend on it, and it depends on neither. Applying a layout to a grid and the person's actions on a grid belong to the component crate (they need the grid).

The kind declares: open marking, sight `Owner`, AI ceiling `Read`. The crate depends on `fs-core-objects` only.

Parts of this project are written with the help of an AI (Claude); see the FreeSynergy organization for the rules.
