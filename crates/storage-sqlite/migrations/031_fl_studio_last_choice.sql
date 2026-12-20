ALTER TABLE app_settings
    ADD COLUMN last_fl_studio_install_id TEXT
    CHECK (
        last_fl_studio_install_id IS NULL OR (
            length(last_fl_studio_install_id) = 20
            AND substr(last_fl_studio_install_id, 1, 4) = 'fls-'
            AND substr(last_fl_studio_install_id, 5) NOT GLOB '*[^a-f0-9]*'
        )
    );
