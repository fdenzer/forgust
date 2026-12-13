-- OAuth refresh tokens by the access token they renew: an owner's token list
-- asks which tokens a client can still refresh, and deleting a token clears
-- the reference (ON DELETE SET NULL); without it both read the whole table.
CREATE INDEX oauth_refresh_tokens_access_token_idx ON oauth_refresh_tokens (access_token_id);
