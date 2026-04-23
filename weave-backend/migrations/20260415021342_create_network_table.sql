CREATE TABLE IF NOT EXISTS network(
    id UUID PRIMARY KEY,
    network_name TEXT NOT NULL,
    owner_id UUID NOT NULL
);