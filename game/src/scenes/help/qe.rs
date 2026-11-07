use crate::scenes::help::HelpPage;
use crate::scenes::help::Row::Text;

pub static HELP_QE: &[HelpPage] = &[
    HelpPage {
        rows: &[
            Text(b"A series of WarioWare like minigames.\nMost use either the DPad or A and last less than 4s.")
        ]
    }
];
