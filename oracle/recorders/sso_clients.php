<?php

/*
 * Records the endpoints, the messages and the exceptions of the clients of
 * async-aws/sso (`Sso`) and async-aws/sso-oidc (`SsoOidc`):
 *
 *   docker compose -f oracle/compose.yaml run --rm php \
 *     oracle/recorders/sso_clients.php Sso > crates/sso/tests/data/client.json
 */

declare(strict_types=1);

use AsyncAws\Core\Credentials\Credentials;
use AsyncAws\Core\Exception\Http\HttpException;
use Symfony\Component\HttpClient\MockHttpClient;
use Symfony\Component\HttpClient\Response\MockResponse;

require __DIR__ . '/autoload.php';

$package = $argv[1];
$class = "AsyncAws\\{$package}\\{$package}Client";
$operations = [
    'Sso' => [
        'getRoleCredentials' => ['accessToken' => 't', 'roleName' => 'a b', 'accountId' => '1'],
        'listAccountRoles' => ['accessToken' => 't', 'accountId' => '1'],
        'listAccounts' => ['accessToken' => 't'],
    ],
    'SsoOidc' => [
        'createToken' => ['clientId' => 'i', 'clientSecret' => 's', 'grantType' => 'g'],
        'registerClient' => ['clientName' => 'n', 'clientType' => 'public'],
        'startDeviceAuthorization' => ['clientId' => 'i', 'clientSecret' => 's', 'startUrl' => 'u/é'],
    ],
][$package];
$codes = array_map(
    static fn (string $file): string => basename($file, '.php'),
    glob(dirname(__DIR__, 2) . '/upstream/async-aws/' . ('Sso' === $package ? 'sso' : 'sso-oidc') . '/src/Exception/*.php'),
);
$regions = [null, 'us-east-1', 'eu-west-1', 'cn-north-1', 'cn-northwest-1', 'eusc-de-east-1', 'us-gov-west-1'];

$endpoints = [];
foreach ($regions as $region) {
    foreach ($operations as $operation => $input) {
        $sent = null;
        $http = new MockHttpClient(static function (string $method, string $url, array $options) use (&$sent) {
            $body = $options['body'] ?? '';
            preg_match('~Credential=k/\d+/([^,]+)~', implode("\n", $options['headers']), $match);
            $sent = [$method, $url, $match[1], is_string($body) ? $body : $body(16372)];

            return new MockResponse('{}');
        });
        $client = new $class([], new Credentials('k', 's'), $http);
        $client->$operation($input + ['@region' => $region])->resolve();
        $endpoints[] = [$region, $operation, ...$sent];
    }
}

$messages = [];
foreach ($operations as $operation => $input) {
    foreach (array_keys($input) as $count => $name) {
        try {
            (new $class([], null, new MockHttpClient()))->$operation(array_slice($input, 0, $count));
        } catch (Exception $e) {
            $messages[] = [$operation, $count, $e::class, $e->getMessage()];
        }
    }
}

$errors = [];
$bodies = [
    '{"error":"e","error_description":"d","reason":"KMS_AccessDeniedException","message":"m"}',
    '{"error":5,"reason":"KMS_NotFoundException"}',
    '{"reason":"other"}',
    '{}',
];
foreach ($operations as $operation => $input) {
    foreach ([...$codes, 'OtherException'] as $code) {
        foreach (str_contains($code, 'Request') || str_contains($code, 'Denied') ? $bodies : [$bodies[0]] as $body) {
            $status = 'InternalServerException' === $code ? 500 : 400;
            $response = new MockResponse($body, [
                'http_code' => $status,
                'response_headers' => ['x-amzn-errortype' => $code],
            ]);
            try {
                (new $class([], new Credentials('k', 's'), new MockHttpClient($response)))->$operation($input)->resolve();
            } catch (HttpException $e) {
                $get = static fn (string $method): ?string => method_exists($e, $method) ? $e->$method() : null;
                $errors[] = [
                    $operation, $code, $status, $body, $e::class, $e->getAwsCode(), $e->getAwsMessage(),
                    $get('getError'), $get('getError_description'), $get('getReason'),
                ];
            }
        }
    }
}

$list = static fn (array $rows): string => "[\n" . implode(",\n", array_map(
    static fn (array $row): string => json_encode($row, \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE),
    $rows,
)) . "\n]";
echo '{"endpoints":', $list($endpoints), ',"messages":', $list($messages), ',"errors":', $list($errors), "}\n";
