import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

let sdk;
try {
    sdk = await import('../dist/index.js');
} catch {
    sdk = undefined;
}

test('native failure keeps its structured code through SDK and CLI', { skip: sdk === undefined }, async (t) => {
    const { OpenCAE, isOpenCAEError } = sdk;
    try {
        await new OpenCAE().capabilities();
    } catch (error) {
        if (isOpenCAEError(error) && error.code === 'capability/not-implemented') {
            t.skip('native addon is not installed');
            return;
        }
        throw error;
    }

    const directory = await mkdtemp(join(tmpdir(), 'open-cae-error-'));
    try {
        const session = new OpenCAE();
        const path = join(directory, 'probe.ocae');
        const document = await session.create(path);
        await assert.rejects(async () => document.removeNode('missing'), (error) => {
            assert.ok(isOpenCAEError(error));
            assert.equal(error.code, 'node/unknown-id');
            assert.equal(error.message, 'unknown node `missing`');
            assert.equal(JSON.stringify(error).includes('cause'), false);
            return true;
        });
        await session.dispose();

        const cli = spawnSync(process.execPath, ['dist/cli.js', 'node', 'remove', path, '--id', 'missing'], {
            cwd: fileURLToPath(new URL('..', import.meta.url)),
            encoding: 'utf8',
        });
        assert.equal(cli.status, 1, cli.stderr);
        const envelope = JSON.parse(cli.stderr);
        assert.equal(envelope.code, 'node/unknown-id');
        assert.equal(envelope.message, 'unknown node `missing`');
        assert.equal('cause' in envelope, false);
    } finally {
        await rm(directory, { recursive: true, force: true });
    }
});
