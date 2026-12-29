<?php

/*
 * Records what IniFileProvider does with single sign-on (SSO) profiles:
 *
 *   docker compose -f oracle/compose.yaml run --rm php \
 *     oracle/recorders/sso_credentials.php > crates/core/tests/data/sso_credentials.json
 *
 * The HTTP client is a mock. `{home}` stands for the home directory, and
 * `{+N}` for the date in N seconds.
 */

declare(strict_types=1);

use AsyncAws\Core\Configuration;
use AsyncAws\Core\Credentials\IniFileProvider;
use Psr\Log\AbstractLogger;
use Symfony\Component\HttpClient\MockHttpClient;
use Symfony\Component\HttpClient\Response\MockResponse;

require __DIR__ . '/autoload.php';

const HOME = '/tmp/home';
const CACHE = HOME . '/.aws/sso/cache/';

function dated(string $text): string
{
    $date = static fn (array $match): string => gmdate(\DATE_ATOM, time() + (int) $match[1]);

    return preg_replace_callback('/\{([+-]\d+)\}/', $date, $text);
}

/** The inverse, for the dates that the provider makes. */
function undated(string $text): string
{
    return preg_replace_callback('/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\+00:00/', static function (array $match): string {
        $seconds = strtotime($match[0]) - time();

        return abs($seconds) > 100000 ? $match[0] : sprintf('{%+d}', round($seconds / 10) * 10);
    }, $text);
}

function record(string $name, string $ini, array $files, array $answers, string $profile = 'work'): array
{
    exec('rm -rf ' . HOME);
    mkdir(CACHE, 0o777, true);
    file_put_contents(HOME . '/config', $ini);
    foreach ($files as $key => $content) {
        file_put_contents(CACHE . sha1((string) $key) . '.json', dated($content));
    }
    $_ENV['HOME'] = $_SERVER['HOME'] = HOME;
    putenv('HOME=' . HOME);
    $logger = new class extends AbstractLogger {
        public array $logs = [];

        public function log($level, $message, array $context = []): void
        {
            $exception = $context['exception'] ?? null;
            if ($exception instanceof Throwable) {
                $context['exception'] = [
                    'class' => $exception::class,
                    'message' => $exception->getMessage(),
                ];
            }
            $this->logs[] = [$level, $message, $context];
        }
    };
    $requests = [];
    $queue = $answers;
    $client = new MockHttpClient(static function (string $method, string $url, array $options) use (&$requests, &$queue) {
        $headers = [];
        foreach ($options['headers'] as $header) {
            [$key, $value] = explode(': ', $header, 2) + [1 => ''];
            if (!in_array(strtolower($key), ['user-agent', 'accept-encoding', 'content-length'], true)) {
                $headers[strtolower($key)] = $value;
            }
        }
        ksort($headers);
        $body = $options['body'] ?? '';
        if ($body instanceof Closure) {
            $read = $body;
            $body = '';
            while ('' !== $part = $read(16372)) {
                $body .= $part;
            }
        }
        $requests[] = [$method, $url, $headers, $body];
        [$status, $content] = array_shift($queue);

        return new MockResponse($content, ['http_code' => $status]);
    });
    $configuration = Configuration::create([
        'profile' => $profile,
        'sharedConfigFile' => HOME . '/config',
        'sharedCredentialsFile' => '/does/not/exist',
    ]);
    try {
        $credentials = (new IniFileProvider($logger, null, $client))->getCredentials($configuration);
        $result = $credentials ? ['credentials' => [
            $credentials->getAccessKeyId(),
            $credentials->getSecretKey(),
            $credentials->getSessionToken(),
            $credentials->getExpireDate()?->getTimestamp(),
        ]] : ['credentials' => null];
    } catch (Throwable $e) {
        $result = ['throws' => ['class' => $e::class, 'message' => explode(', called in', $e->getMessage())[0]]];
    }
    $after = [];
    foreach (array_keys($files) as $key) {
        $after[$key] = undated(file_get_contents(CACHE . sha1((string) $key) . '.json'));
    }
    $case = compact('name', 'ini', 'files', 'answers', 'profile') + $result
        + ['logs' => $logger->logs, 'requests' => $requests, 'after' => $after];
    foreach (['files', 'after'] as $map) {
        $case[$map] = (object) $case[$map];
    }

    return $case;
}

$session = <<<'INI'
    [profile work]
    sso_session = corp
    sso_account_id = 123456789011
    sso_role_name = Read Only
    [sso-session corp]
    sso_region = eu-west-1
    sso_start_url = https://corp.awsapps.com/start
    sso_registration_scopes = sso:account:access

    INI;
$legacy = <<<'INI'
    [profile work]
    sso_start_url = https://corp.awsapps.com/start
    sso_region = cn-north-1
    sso_account_id = 123456789011
    sso_role_name = ReadOnly

    INI;
$start = 'https://corp.awsapps.com/start';
$keys = '{"roleCredentials":{"accessKeyId":"AK","secretAccessKey":"SK","sessionToken":"ST","expiration":1893456000}}';
$token = static fn (string $expires, string $more = ''): string => '{"accessToken":"to/ken","expiresAt":"' . $expires . '"' . $more . '}';
$refresh = ',"clientId":"id","clientSecret":"secret","refreshToken":"r1","region":"eu-west-1","empty":"","list":["é",12345678901234567890]';
$new = '{"accessToken":"new","refreshToken":"r2","expiresIn":28800,"tokenType":"Bearer"}';
$without = static fn (string $ini, string $key): string => preg_replace('/^' . $key . ' = .*\n/m', '', $ini);

$cases = [
    record('session', $session, ['corp' => $token('{+3600}')], [[200, $keys]]),
    record('session, a date of the AWS tools', $session, ['corp' => $token('2099-01-02T03:04:05Z')], [[200, $keys]]),
    record('session without its section', "[profile work]\nsso_session = other\n", [], []),
    record('session without a region', $without($session, 'sso_region'), [], []),
    record('session without a start URL', $without($session, 'sso_start_url'), [], []),
    record('session without an account', $without($session, 'sso_account_id'), ['corp' => $token('{+3600}')], [[200, $keys]]),
    record('session without a role', $without($session, 'sso_role_name'), ['corp' => $token('{+3600}')], [[200, $keys]]),
    record('session without a token file', $session, [], []),
    record('session with invalid JSON', $session, ['corp' => '{"accessToken'], []),
    record('session with an empty file', $session, ['corp' => ''], []),
    record('session with null', $session, ['corp' => 'null'], []),
    record('session with an empty object', $session, ['corp' => '{}'], []),
    record('session without a date', $session, ['corp' => '{"accessToken":"token"}'], [[200, $keys]]),
    record('session without a token', $session, ['corp' => '{"expiresAt":"{+3600}"}'], []),
    record('session with a token that is no string', $session, ['corp' => '{"accessToken":5,"expiresAt":"{+3600}"}'], []),
    record('session with an invalid date', $session, ['corp' => $token('soon enough')], []),
    record('session, expired, without a refresh token', $session, ['corp' => $token('{-60}')], [[200, $keys]]),
    record('session, refreshed', $session, ['corp' => $token('{-60}', $refresh)], [[200, $new], [200, $keys]]),
    record('session, refreshed in the last minutes', $session, ['corp' => $token('{+200}', $refresh)], [[200, $new], [200, $keys]]),
    record('session, refreshed without a time', $session, ['corp' => $token('{-60}', $refresh)], [[200, '{"accessToken":"new"}'], [200, $keys]]),
    record('session, refreshed without a token', $session, ['corp' => $token('{-60}', $refresh)], [[200, '{"expiresIn":60}']]),
    record('session, refreshed with a negative time', $session, ['corp' => $token('{-60}', $refresh)], [[200, '{"accessToken":"new","expiresIn":-5}']]),
    record('session, refused', $session, ['corp' => $token('{-60}', $refresh)], [[400, '{"error":"invalid_grant","error_description":"No."}']]),
    record('session, refresh with a failure of the server', $session, ['corp' => $token('{-60}', $refresh)], [[500, '{"error":"server_error"}']]),
    record('legacy', $legacy, [$start => $token('{+3600}')], [[200, $keys]]),
    record('legacy, in the last minutes', $legacy, [$start => $token('{+100}')], [[200, $keys]]),
    record('legacy without a role', $without($legacy, 'sso_role_name'), [$start => $token('{+3600}')], []),
    record('legacy without a region', $without($legacy, 'sso_region'), [$start => $token('{+3600}')], []),
    record('legacy without a token file', $legacy, [], []),
    record('legacy with invalid JSON', $legacy, [$start => '{'], []),
    record('legacy with a text', $legacy, [$start => '"accessToken"'], []),
    record('legacy without a date', $legacy, [$start => '{"accessToken":"token"}'], []),
    record('legacy with an invalid date', $legacy, [$start => $token('soon enough')], []),
    record('legacy with a date that is no string', $legacy, [$start => '{"accessToken":"token","expiresAt":4102444800}'], []),
    record('legacy with a token that is no string', $legacy, [$start => '{"accessToken":true,"expiresAt":"{+3600}"}'], []),
    record('legacy, expired', $legacy, [$start => $token('{-60}', $refresh)], []),
    record('no credentials', $legacy, [$start => $token('{+3600}')], [[200, '{}']]),
    record('no key', $legacy, [$start => $token('{+3600}')], [[200, '{"roleCredentials":{"expiration":1}}']]),
    record('no secret', $legacy, [$start => $token('{+3600}')], [[200, '{"roleCredentials":{"accessKeyId":"AK"}}']]),
    record('no session token', $legacy, [$start => $token('{+3600}')], [[200, '{"roleCredentials":{"accessKeyId":"AK","secretAccessKey":"SK"}}']]),
    record('no expiration', $legacy, [$start => $token('{+3600}')], [[200, '{"roleCredentials":{"accessKeyId":"AK","secretAccessKey":"SK","sessionToken":"ST"}}']]),
    record('not authorized', $legacy, [$start => $token('{+3600}')], [[401, '{"message":"Session token not found or invalid"}']]),
    record('source profile', $legacy . "[profile role]\nrole_arn = arn:aws:iam::1:role/x\nrole_session_name = s\nsource_profile = work\n", [], [], 'role'),
];
$lines = array_map(static fn (array $case): string => str_replace(
    HOME,
    '{home}',
    json_encode($case, \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE),
), $cases);
echo "[\n", implode(",\n", $lines), "\n]\n";
